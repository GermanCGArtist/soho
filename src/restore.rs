fn restore(st: &Store, s: &Snap, dst: &Path, zipout: bool) -> Result<()> {
    let mut maps = HashMap::new();
    for h in s.files.iter().flat_map(|e| &e.parts) {
        let &(p, l) = st.index.get(h).context("missing object")?;
        if l.len > 0
            && let std::collections::hash_map::Entry::Vacant(slot) = maps.entry((p, l.shard))
        {
            let f = File::open(shard(&st.paths[p], l.shard as usize))?;
            // Published packs are immutable. Never run repair alongside follow.
            slot.insert(unsafe { memmap2::Mmap::map(&f)? });
        }
    }
    let mut zip = if zipout {
        Some(zip::ZipWriter::new(BufWriter::new(File::create_new(dst)?)))
    } else {
        fs::create_dir(dst)?;
        None
    };
    for batch in s.files.chunks(32) {
        let outputs = batch
            .par_iter()
            .map(|e| -> Result<Vec<u8>> {
                safe(&e.name)?;
                let mut b = Vec::with_capacity(e.size as usize);
                for h in &e.parts {
                    let (p, l) = st.index[h];
                    if l.len == 0 {
                        continue;
                    }
                    let data = maps[&(p, l.shard)]
                        .get(l.off as usize..l.off as usize + l.len as usize)
                        .context("short pack")?;
                    if l.orig == l.len {
                        b.extend_from_slice(data)
                    } else {
                        b.extend(zstd::bulk::decompress(data, l.orig as usize)?)
                    }
                }
                ensure!(
                    b.len() as u64 == e.size && hash(&b) == e.digest,
                    "failed hash {}",
                    e.name
                );
                if !zipout {
                    let out = dst.join(&e.name);
                    if e.name.ends_with('/') {
                        fs::create_dir_all(out)?
                    } else {
                        fs::create_dir_all(out.parent().unwrap())?;
                        File::create_new(&out)
                            .with_context(|| format!("creating {}", out.display()))?
                            .write_all(&b)?;
                    }
                    b = vec![]
                }
                Ok(b)
            })
            .collect::<Result<Vec<_>>>()?;
        if let Some(z) = zip.as_mut() {
            let opts = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored);
            for (e, b) in batch.iter().zip(outputs) {
                if e.name.ends_with('/') {
                    z.add_directory(&e.name, opts)?
                } else {
                    z.start_file(&e.name, opts)?;
                    z.write_all(&b)?
                }
            }
        }
    }
    if let Some(z) = zip {
        z.finish()?.flush()?
    }
    Ok(())
}
fn compare(s: &Snap, dst: &Path, base: &Path) -> Result<usize> {
    let expected = s.files.iter().filter(|e| !e.name.ends_with('/')).count();
    let count = |p: &Path| -> Result<usize> {
        let mut n = 0;
        for f in walkdir::WalkDir::new(p) {
            if f?.file_type().is_file() {
                n += 1
            }
        }
        Ok(n)
    };
    ensure!(count(dst)? == expected, "restored file count");
    let mut different = 0;
    if base.is_dir() {
        different = s
            .files
            .par_iter()
            .filter(|e| !e.name.ends_with('/'))
            .map(|e| -> Result<usize> {
                let b = fs::read(dst.join(&e.name))?;
                ensure!(hash(&b) == e.digest, "output changed");
                Ok(usize::from(
                    fs::read(base.join(&e.name)).ok().as_ref() != Some(&b),
                ))
            })
            .collect::<Result<Vec<_>>>()?
            .iter()
            .sum();
        different += count(base)?.saturating_sub(expected);
    }
    if !base.is_dir() || different > 0 {
        let mut z = ZipArchive::new(File::open(base.with_extension("zip"))?)?;
        ensure!(z.len() == s.files.len(), "archive size");
        for (i, e) in s.files.iter().enumerate() {
            let mut f = z.by_index(i)?;
            ensure!(e.name == f.name(), "zip order");
            if !f.is_dir() {
                let mut b = vec![];
                f.read_to_end(&mut b)?;
                ensure!(fs::read(dst.join(&e.name))? == b, "zip mismatch")
            }
        }
    }
    Ok(different)
}
fn run(st: &Store, root: &Path, src: &Path) -> Result<()> {
    let mut sorted: Vec<_> = st.snaps.iter().collect();
    sorted.sort_by_key(|s| &s.id);
    let scratch = root.join("rebuild.tmp");
    ensure!(!scratch.exists(), "scratch exists");
    for (i, s) in sorted.iter().enumerate() {
        let mut base = None;
        for item in src.join(&s.id).read_dir()? {
            let p = item?.path();
            if p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("archive-")
                && p.extension().is_some_and(|x| x == "zip")
            {
                base = Some(p.with_extension(""))
            }
        }
        let base = base.context("missing archive")?;
        let n = s.files.iter().map(|e| e.size).sum::<u64>();
        ensure!(usage(root)? + n < 396_000_000_000, "budget");
        space(root, n)?;
        for rep in 0..if i == 0 || i == sorted.len() / 2 || i + 1 == sorted.len() {
            3
        } else {
            1
        } {
            let t = Instant::now();
            restore(st, s, &scratch, false)?;
            let seconds = t.elapsed().as_secs_f64();
            let diff = if rep == 0 {
                compare(s, &scratch, &base)?
            } else {
                0
            };
            println!(
                "{}",
                serde_json::json!({"id":s.id,"restore":seconds,"rep":rep,"files":s.files.len(),"folder":base.is_dir(),"differences":diff})
            );
            fs::remove_dir_all(&scratch)?;
        }
    }
    Ok(())
}
