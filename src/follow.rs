// Read only completed, immutable generations during an append-only import.
fn follow(root: &Path, src: &Path, scratch: &Path) -> Result<()> {
    ensure!(
        !scratch.exists() && !scratch.starts_with(root),
        "choose unused scratch outside repo"
    );
    let mut st = Store::default();
    let all = archives(src)?;
    for (i, p) in all.iter().enumerate() {
        let id = p
            .parent()
            .unwrap()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string();
        let start = Instant::now();
        loop {
            let mut dirs = vec![];
            for item in root.read_dir()? {
                let path = item?.path();
                if !path.is_dir() || path.ends_with("pending") || st.paths.contains(&path) {
                    continue;
                }
                dirs.push((path.metadata()?.modified()?, path))
            }
            dirs.sort();
            for (_, dir) in dirs {
                let (mut s, _) = meta(&dir)?;
                for (h, l) in std::mem::take(&mut s.new) {
                    st.index.insert(h, (st.paths.len(), l));
                }
                st.paths.push(dir);
                st.snaps.push(s);
                if st.snaps.last().unwrap().id == id {
                    break;
                }
            }
            if st.snaps.iter().any(|s| s.id == id) {
                break;
            }
            ensure!(start.elapsed().as_secs() < 900, "waiting for {}", id);
            std::thread::sleep(std::time::Duration::from_secs(3))
        }
        let j = st.snaps.iter().position(|s| s.id == id).unwrap();
        let s = &st.snaps[j];
        let n = s.files.iter().map(|e| e.size).sum::<u64>();
        ensure!(
            n < 16_000_000_000 && usage(root).unwrap_or(396_000_000_000) + n < 396_000_000_000,
            "budget"
        );
        space(scratch.parent().unwrap(), n)?;
        let base = p.with_extension("");
        for rep in 0..if i == 0 || i == all.len() / 2 || i + 1 == all.len() {
            3
        } else {
            1
        } {
            let unique = scratch.with_file_name(format!(
                "{}-{i}-{rep}",
                scratch.file_name().unwrap().to_string_lossy()
            ));
            let scratch = &unique;
            let t = Instant::now();
            restore(&st, s, scratch, false)?;
            let seconds = t.elapsed().as_secs_f64();
            let diff = if rep == 0 {
                compare(s, scratch, &base)?
            } else {
                0
            };
            println!(
                "{}",
                serde_json::json!({"id":s.id,"restore":seconds,"rep":rep,"files":s.files.len(),"folder":base.is_dir(),"differences":diff})
            );
            std::io::stdout().flush()?;
            fs::remove_dir_all(scratch)?;
        }
        st.snaps[j].files = vec![];
    }
    Ok(())
}
