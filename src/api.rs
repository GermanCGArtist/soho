// Read-only library API: snapshots, their files and the chunk records of region files.
// Chunk records are identified by their content, so callers can skip what they have seen.

/// BLAKE3 of some content.
pub type Hash = [u8; 32];

/// An opened repository. Holds the repository lock until dropped.
pub struct Repo {
    st: Store,
    /// Snapshot id -> generation (position in `st.paths`).
    ids: Vec<(String, usize)>,
    _lock: File,
}

/// One chunk of a region file.
pub struct ChunkRef {
    /// Header slot: `local_x + 32 * local_z`.
    pub slot: u16,
    /// Identifies the chunk's stored bytes, including the external `.mcc` file if there is one.
    pub key: Hash,
    source: Source,
}

enum Source {
    Object(Hash),
    Inline(Vec<u8>),
}

/// One snapshot of the repository.
pub struct Snapshot<'a> {
    reader: Reader<'a>,
    snap: Snap,
    files: HashMap<String, usize>,
}

/// A file or directory of a snapshot (directory names end in `/`).
pub struct FileInfo<'a> {
    pub name: &'a str,
    pub size: u64,
    /// BLAKE3 of the whole file.
    pub digest: Hash,
}

impl Repo {
    /// Open a repository for reading. Builds or refreshes the optional lookup index
    /// (`soho index`) if it is missing or older than the newest snapshot.
    pub fn open(root: &Path) -> Result<Self> {
        let mut lock = File::options()
            .read(true)
            .write(true)
            .open(root.join("SOHO"))
            .with_context(|| format!("not a Soho repository: {}", root.display()))?;
        fs2::FileExt::try_lock_exclusive(&lock).context("repository is in use")?;
        let mut version = Vec::new();
        lock.read_to_end(&mut version)?;
        ensure!(version == b"1", "unknown version");
        let (st, names) = match map_load(root) {
            Ok(x) => x,
            Err(_) => {
                build_index(root)?;
                map_load(root)?
            }
        };
        let ids = names
            .into_iter()
            .enumerate()
            .map(|(p, (_, id))| (id, p))
            .collect();
        Ok(Self {
            st,
            ids,
            _lock: lock,
        })
    }

    /// Ids of all snapshots, in no particular order.
    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.ids.iter().map(|(id, _)| id.as_str())
    }

    pub fn snapshot(&self, id: &str) -> Result<Snapshot<'_>> {
        let (_, p) = self
            .ids
            .iter()
            .find(|(i, _)| i == id)
            .context("unknown snapshot")?;
        let (mut snap, _) = meta(&self.st.paths[*p])?;
        ensure!(snap.id == id, "wrong snapshot");
        snap.new = vec![];
        let files = snap
            .files
            .iter()
            .enumerate()
            .map(|(i, e)| (e.name.clone(), i))
            .collect();
        Ok(Snapshot {
            reader: Reader::new(&self.st),
            snap,
            files,
        })
    }
}

impl Snapshot<'_> {
    pub fn files(&self) -> impl Iterator<Item = FileInfo<'_>> {
        self.snap.files.iter().map(|e| FileInfo {
            name: &e.name,
            size: e.size,
            digest: e.digest,
        })
    }

    fn entry(&self, name: &str) -> Result<&Entry> {
        let i = self.files.get(name).context("no such file")?;
        Ok(&self.snap.files[*i])
    }

    /// Content of a whole file.
    pub fn read_file(&self, name: &str) -> Result<Vec<u8>> {
        let e = self.entry(name)?;
        let parts = e
            .parts
            .iter()
            .map(|h| self.reader.part(h))
            .collect::<Result<Vec<_>>>()?;
        assemble(e, &parts)
    }

    /// The `.mcc` file next to region file `region` for the chunk in `slot`.
    fn external(&self, region: &str, slot: u16) -> Result<&Entry> {
        let (dir, file) = region.rsplit_once('/').unwrap_or(("", region));
        let mut it = file.split('.').skip(1);
        let rx: i32 = it.next().context("region file name")?.parse()?;
        let rz: i32 = it.next().context("region file name")?.parse()?;
        let x = rx * 32 + i32::from(slot % 32);
        let z = rz * 32 + i32::from(slot / 32);
        let sep = if dir.is_empty() { "" } else { "/" };
        self.entry(&format!("{dir}{sep}c.{x}.{z}.mcc"))
    }

    /// The chunks of region file `region`, without decompressing them.
    pub fn region_chunks(&self, region: &str) -> Result<Vec<ChunkRef>> {
        let e = self.entry(region)?;
        let mut out = vec![];
        if e.size == 0 {
            return Ok(out);
        }
        if e.parts.len() == 1 {
            // Unknown layout, stored as one object: cut the records out here.
            let b = read_object(&self.reader, &e.parts[0])?;
            for slot in 0..1024u16 {
                let Some(r) = record(&b, usize::from(slot) * 4) else {
                    continue;
                };
                let mut key = hash(r);
                if r.len() >= 5 && r[4] & 128 != 0 {
                    key = hash(&[key, self.external(region, slot)?.digest].concat());
                }
                out.push(ChunkRef {
                    slot,
                    key,
                    source: Source::Inline(r.to_vec()),
                });
            }
            return Ok(out);
        }
        let slots = region_slots(&self.reader, &e.parts)?;
        for (slot, &i) in slots.iter().enumerate() {
            if i == 0 {
                continue;
            }
            let h = e.parts[usize::from(i)];
            let slot = slot as u16;
            let mut key = h;
            // A record that only points to an external file is five bytes, and equal for
            // every such chunk.
            if self.reader.st.locate(&h)?.1.orig == 5 {
                key = hash(&[h, self.external(region, slot)?.digest].concat());
            }
            out.push(ChunkRef {
                slot,
                key,
                source: Source::Object(h),
            });
        }
        Ok(out)
    }

    /// Uncompressed NBT of a chunk returned by [`Snapshot::region_chunks`].
    pub fn chunk_nbt(&self, region: &str, chunk: &ChunkRef) -> Result<Vec<u8>> {
        let owned;
        let r = match &chunk.source {
            Source::Inline(r) => r,
            Source::Object(h) => {
                owned = read_object(&self.reader, h)?;
                &owned
            }
        };
        let mcc = if r.len() >= 5 && r[4] & 128 != 0 {
            let e = self.external(region, chunk.slot)?;
            Some(read_object(&self.reader, &e.parts[0])?)
        } else {
            None
        };
        record_nbt(r, mcc.as_deref())
    }
}
