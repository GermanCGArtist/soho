use anyhow::{Context, Result, bail, ensure};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs::{self, File},
    io::{BufWriter, Read, Write},
    path::{Path, PathBuf},
    time::Instant,
};
use zip::ZipArchive;
type H = [u8; 32];
fn hash(b: &[u8]) -> H {
    *blake3::hash(b).as_bytes()
}
fn hex(h: H) -> String {
    blake3::Hash::from(h).to_hex().to_string()
}
#[derive(Serialize, Deserialize, Clone)]
struct Entry {
    name: String,
    digest: H,
    size: u64,
    raw: Option<H>,
    crc: u32,
    parts: Vec<H>,
}
#[derive(Serialize, Deserialize, Clone, Copy)]
struct Loc {
    shard: u8,
    off: u64,
    len: u32,
    orig: u32,
}
#[derive(Serialize, Deserialize, Default)]
struct Snap {
    id: String,
    files: Vec<Entry>,
    new: Vec<(H, Loc)>,
    checks: Vec<(u64, H)>,
}
#[derive(Default)]
struct Store {
    mapped: Option<MappedIndex>,
    index: HashMap<H, (usize, Loc)>,
    paths: Vec<PathBuf>,
    snaps: Vec<Snap>,
}
const BLOCK: usize = 1048576;
fn meta(dir: &Path) -> Result<(Snap, Vec<u8>)> {
    for n in ["manifest", "mirror"] {
        if let Ok(b) = fs::read(dir.join(n))
            && dir.ends_with(hex(hash(&b)))
        {
            return Ok((bincode::deserialize(&zstd::decode_all(&b[..])?)?, b));
        }
    }
    bail!("lost both manifests: {}", dir.display())
}
fn open(root: &Path) -> Result<Store> {
    let mut st = Store::default();
    for item in fs::read_dir(root)? {
        let dir = item?.path();
        if !dir.is_dir() || dir.file_name().unwrap() == "pending" {
            continue;
        }
        let (mut s, _) = meta(&dir)?;
        for (h, l) in std::mem::take(&mut s.new) {
            st.index.insert(h, (st.paths.len(), l));
        }
        st.paths.push(dir);
        st.snaps.push(s);
    }
    Ok(st)
}
fn space(root: &Path, n: u64) -> Result<()> {
    ensure!(
        fs2::available_space(root)? > n + 2_000_000_000,
        "insufficient disk space"
    );
    Ok(())
}
fn usage(root: &Path) -> Result<u64> {
    let mut n = 0;
    for f in walkdir::WalkDir::new(root) {
        let f = f?;
        if f.file_type().is_file() {
            n += f.metadata()?.len()
        }
    }
    Ok(n)
}
fn check(p: &Path) -> Result<(u64, H)> {
    let mut f = File::open(p)?;
    let mut h = blake3::Hasher::new();
    h.update_reader(&mut f)?;
    Ok((f.metadata()?.len(), *h.finalize().as_bytes()))
}
fn shard(dir: &Path, i: usize) -> PathBuf {
    dir.join(format!("{i}.pack"))
}
fn xor(dir: &Path, lens: &[u64], target: usize, out: &Path) -> Result<()> {
    let mut inputs = vec![];
    for (i, &n) in lens.iter().enumerate() {
        if i != target {
            inputs.push((File::open(shard(dir, i))?, n))
        }
    }
    let mut f = File::create_new(out)?;
    let mut buf = vec![0; BLOCK];
    let mut tmp = buf.clone();
    for off in (0..lens[target]).step_by(BLOCK) {
        buf.fill(0);
        let n = (lens[target] - off).min(BLOCK as u64) as usize;
        for (r, len) in &mut inputs {
            let k = n.min(len.saturating_sub(off) as usize);
            r.read_exact(&mut tmp[..k])?;
            for (a, b) in buf[..k].iter_mut().zip(&tmp[..k]) {
                *a ^= *b
            }
        }
        f.write_all(&buf[..n])?;
    }
    f.sync_all()?;
    Ok(())
}
fn verify(dir: &Path, repair: bool) -> Result<()> {
    let (s, b) = meta(dir)?;
    for name in ["manifest", "mirror"] {
        let p = dir.join(name);
        if fs::read(&p).ok().as_ref() != Some(&b) {
            ensure!(repair, "bad {name}");
            fs::write(p, &b)?;
        }
    }
    let bad: Vec<_> = (0..9usize)
        .into_par_iter()
        .filter(|&i| check(&shard(dir, i)).ok() != Some(s.checks[i]))
        .collect();
    if !bad.is_empty() {
        ensure!(repair && bad.len() == 1, "{} damaged packs {:?}", s.id, bad);
        let i = bad[0];
        let tmp = dir.join("recovery");
        xor(
            dir,
            &s.checks.iter().map(|x| x.0).collect::<Vec<_>>(),
            i,
            &tmp,
        )?;
        ensure!(check(&tmp)? == s.checks[i], "repair mismatch");
        fs::rename(tmp, shard(dir, i))?;
    }
    Ok(())
}
fn safe(n: &str) -> Result<()> {
    ensure!(
        !n.is_empty()
            && !n.contains(['\\', ':', '\0'])
            && n.trim_end_matches('/')
                .split('/')
                .all(|c| !c.is_empty() && c != "." && c != ".." && !c.ends_with(['.', ' '])),
        "unsafe path: {n}"
    );
    Ok(())
}
include!("restore.rs");
include!("index.rs");
include!("mapped.rs");
include!("replay.rs");
include!("trial.rs");
include!("audit.rs");
include!("follow.rs");
include!("backup.rs");
include!("api.rs");
fn archives(src: &Path) -> Result<Vec<PathBuf>> {
    let mut paths = vec![];
    for d in fs::read_dir(src)? {
        let d = d?;
        if d.file_type()?.is_dir() {
            for p in fs::read_dir(d.path())? {
                let p = p?.path();
                let n = p.file_name().unwrap().to_string_lossy();
                if n.starts_with("archive-") && n.ends_with(".zip") {
                    paths.push(p)
                }
            }
        }
    }
    paths.sort();
    Ok(paths)
}
/// Command line entry point of the `soho` program.
pub fn cli() -> Result<()> {
    let a = std::env::args().skip(1).collect::<Vec<_>>();
    if a.is_empty() || matches!(a[0].as_str(), "help" | "-h" | "--help") {
        println!(
            "Soho {}\n  soho init REPO\n  soho backup REPO INPUT ID [zstd|whole|chunk]\n  soho restore REPO ID NEW_FOLDER_OR_ZIP\n  soho replay REPO ID REGION_DIR [--cache-mib N]\n  soho index|list|stats|audit|verify|repair REPO\n  soho benchmark|measure REPO DAYS_DIRECTORY\n  soho trial OLD.zip NEW.zip\n  soho follow REPO DAYS_DIRECTORY SCRATCH_PREFIX",
            env!("CARGO_PKG_VERSION")
        );
        return Ok(());
    }
    ensure!(
        a.len() >= 2,
        "soho init|backup|benchmark|list|stats|restore|measure|verify|repair REPO [args]"
    );
    let root = Path::new(&a[1]);
    if a[0] == "init" {
        fs::create_dir_all(root)?;
        ensure!(root.read_dir()?.next().is_none(), "nonempty");
        fs::write(root.join("SOHO"), b"1")?;
        return Ok(());
    }
    if a[0] == "trial" && a.len() == 3 {
        return trial(root, Path::new(&a[2]));
    }
    if a[0] == "follow" && a.len() == 4 {
        return follow(root, Path::new(&a[2]), Path::new(&a[3]));
    }
    let marker = root.join("SOHO");
    if a[0] == "repair" && fs::read(&marker).ok().as_deref() != Some(b"1") {
        let valid = root
            .read_dir()?
            .filter_map(Result::ok)
            .any(|p| p.path().is_dir() && meta(&p.path()).is_ok());
        ensure!(valid, "no valid Soho generation found");
        fs::write(&marker, b"1")?;
    }
    let mut lock = File::options()
        .read(true)
        .write(true)
        .open(root.join("SOHO"))?;
    fs2::FileExt::try_lock_exclusive(&lock)?;
    // On Windows a second handle cannot read a locked range, even in this process.
    let mut version = Vec::new();
    lock.read_to_end(&mut version)?;
    ensure!(version == b"1", "unknown version");
    if matches!(a[0].as_str(), "verify" | "repair") {
        for p in root.read_dir()? {
            let p = p?.path();
            if p.is_dir() && !p.ends_with("pending") {
                verify(&p, a[0] == "repair")?
            }
        }
        return Ok(());
    }
    let start = Instant::now();
    if a[0] == "index" {
        return build_index(root);
    }
    let mut st = if matches!(a[0].as_str(), "restore" | "replay") {
        open_restore(root, a.get(2).context("missing ID")?)?
    } else {
        open(root)?
    };
    st.snaps.sort_by(|a, b| a.id.cmp(&b.id));
    let arg = |i: usize| a.get(i).context("missing argument");
    match a[0].as_str() {
        "restore" => {
            let opened = start.elapsed();
            let id = arg(2)?;
            let dst = arg(3)?;
            restore(
                &st,
                st.snaps
                    .iter()
                    .find(|s| &s.id == id)
                    .context("unknown snapshot")?,
                Path::new(dst),
                dst.ends_with(".zip"),
            )?;
            if std::env::var_os("SOHO_TIMING").is_some() {
                eprintln!("open={opened:?} restore={:?}", start.elapsed() - opened);
            }
        }
        "replay" => replay(&st, st.snaps.first().context("unknown snapshot")?, &a)?,
        "audit" => audit(&st)?,
        "measure" => run(&st, root, Path::new(arg(2)?))?,
        "benchmark" => {
            for p in archives(Path::new(arg(2)?))? {
                let id = p
                    .parent()
                    .unwrap()
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .to_string();
                if !st.snaps.iter().any(|s| s.id == id) {
                    backup(root, &p, id, "zstd", &mut st)?
                }
            }
        }
        "backup" => backup(
            root,
            Path::new(arg(2)?),
            arg(3)?.clone(),
            a.get(4).map_or("zstd", String::as_str),
            &mut st,
        )?,
        "list" | "stats" => {
            for s in &st.snaps {
                println!("{} {}", s.id, s.files.len())
            }
            println!("{} bytes", usage(root)?)
        }
        _ => bail!("unknown command"),
    }
    Ok(())
}
#[cfg(test)]
mod tests;
