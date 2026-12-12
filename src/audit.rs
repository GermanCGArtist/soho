// Track exact chunk reuse by reading allocated sector offsets from each region header.
fn audit(st: &Store) -> Result<()> {
    let mut known = HashSet::new();
    let mut files = HashMap::new();
    for s in &st.snaps {
        let (mut chunks, mut fresh, mut regions, mut opaque) = (0u64, 0u64, 0u64, 0u64);
        for e in &s.files {
            if !e.name.ends_with(".mca") {
                continue;
            }
            if e.parts.len() < 2 {
                opaque += 1;
                continue;
            }
            regions += 1;
            let (p, l) = st.index[&e.parts[0]];
            ensure!(l.orig == 8192, "unknown layout");
            let f = if let std::collections::hash_map::Entry::Vacant(slot) =
                files.entry((p, l.shard))
            {
                slot.insert(File::open(shard(&st.paths[p], l.shard as usize))?)
            } else {
                files.get_mut(&(p, l.shard)).unwrap()
            };
            use std::io::{Seek, SeekFrom};
            f.seek(SeekFrom::Start(l.off))?;
            let mut data = vec![0; l.len as usize];
            f.read_exact(&mut data)?;
            if l.len != l.orig {
                data = zstd::bulk::decompress(&data, 8192)?
            }
            ensure!(hash(&data) == e.parts[0], "header hash");
            let mut offsets = HashSet::new();
            for slot in data[..4096].as_chunks::<4>().0 {
                let pos = u32::from_be_bytes(*slot) >> 8;
                if pos != 0 {
                    offsets.insert(pos as u64 * 4096);
                }
            }
            let mut pos = 8192;
            for h in &e.parts[1..] {
                if offsets.remove(&pos) {
                    chunks += 1;
                    if known.insert(*h) {
                        fresh += 1
                    }
                }
                pos += st.index[h].1.orig as u64;
            }
            ensure!(offsets.is_empty() && pos == e.size, "incomplete region");
        }
        println!(
            "{}",
            serde_json::json!({"id":s.id,"regions":regions,"opaque":opaque,"chunks":chunks,"new_chunks":fresh,"reused_chunks":chunks-fresh})
        );
    }
    Ok(())
}
