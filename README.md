# Soho

Experimental multithreaded, unencrypted backups for Minecraft Java worlds. Soho preserves file contents byte for byte, including region headers, unused sectors, padding, external chunks and mod data. ZIP compression, entry metadata, timestamps and filesystem permissions are outside the fidelity guarantee.

Keep your originals and an independent backup. Test restores before relying on any backup. One drive cannot provide protection from drive failure.

## Build and use

Install stable Rust with edition 2024 support and a C compiler. On Windows use the MSVC toolchain. Build with `cargo build --locked --release` and test with `cargo test --locked --release`. Run the resulting `target/release/soho` executable.

```sh
soho init backups
soho backup backups world.zip first
soho backup backups world-directory second
soho list backups
soho stats backups
soho verify backups
soho restore backups first restored
soho restore backups second second.zip
soho repair backups
soho audit backups
```

Choose a new destination. A lowercase .zip suffix selects ZIP output with stored entries. A failed restore can leave partial files. Use a fresh directory on retry. Stop the server or use an immutable snapshot before backing up a folder. Inputs must be trusted, with UTF-8 paths, no links and individual files below 1 GiB. ZIP inputs support stored or deflated entries. Use a fresh repository for each comparison of storage modes. Append `whole`, `chunk` or `zstd` after the backup ID to select whole-file compression, raw chunk deduplication or chunk deduplication with selective Zstandard (default). Use RAYON_NUM_THREADS to control parallelism.

All ZIP bytes containing file data are read. Deflated entries can reuse a previous recipe on matching compressed BLAKE3, uncompressed length and CRC. Stored entries are hashed directly. No timestamp-only shortcuts. Unknown region layouts are treated as whole files.

## Recovery and format v1

The SOHO marker contains ASCII 1. Each published directory is named by the BLAKE3 of its compressed manifest. Inside are two identical manifests and nine packs. Manifest format is bincode 1 with Zstandard compression, defined by Snap, Entry and Loc in src/main.rs. Paths and file digests accompany ordered object hashes. Each generation records locations of newly added objects. Reopening scans manifests and reconstructs the index in memory. Loading large histories can require several GB. There is no pruning. Never remove a snapshot directory, since later snapshots can reference its objects.

Each valid region becomes its original header, chunk records, gaps and padding in physical order. Other files are single objects. The shortest of eight data packs receives each new object, stored raw or compressed if smaller. Pack 8 is the bytewise XOR of data packs padded with zeros. Manifests carry lengths and BLAKE3 checksums. The parity overhead approaches 12.5% for balanced packs. Small or uneven groups cost more.

Backup writes to pending, syncs and checks packs and publishes by directory rename. If interrupted, stop all Soho processes and move only the unpublished pending directory outside the repository before resuming. Verify reads both manifests and hashes every pack. Repair rebuilds a bad manifest from its twin or a single missing or damaged pack per generation from the other eight. It can recreate a missing SOHO marker from a valid generation. A repair interrupted during reconstruction may leave a recovery file to move aside before retrying. Do not edit or replace mapped packs while Soho runs. No guarantees against malicious edits, lost directories, simultaneous loss of both manifests or multiple lost packs per group.

## Benchmarking

For a directory containing one archive-*.zip per snapshot subdirectory, use lexically sortable IDs. An extracted copy next to the ZIP with the same stem serves as the comparison source. Exclude unrelated archives. Example in a shell with UTF-8 redirection:

```sh
soho init bench
soho benchmark bench days > import.log
soho measure bench days > timing.log
soho audit bench > audit.log
soho trial earlier.zip later.zip > trial.log
python report.py
```

Reports appear in reports/ as CSV, JSON, Markdown and SVG. Audit counts distinct allocated chunk records in snapshot ID order. Measure writes one real folder at a time, checks output against source files and removes the generated folder. ZIP comparison is the fallback for missing or different extracted folders. First, middle and last snapshots get two extra timed repeats. For an append-only import, `soho follow bench days /other/drive/unused-prefix` can replace measure, using unique temporary directories. Do not run repair or other mutations alongside follow. Restore times exclude opening the repository, verification against external copies, and cleanup. Buffered writes, OS caching and concurrent I/O affect the results.

Trial samples up to 48 changed .mca pairs using CRC differences only for sample selection. It compares incremental payloads with region-local deduplication, before manifests and parity. One-level dictionary deltas are round-tripped against the previous chunk in the same slot. NBT trials inflate zlib payloads and count the correction required to reproduce the original stream after recompression. Adaptive takes the smallest verified candidate. These are size experiments, not production codecs. The reported nanosecond counters sum per-task elapsed intervals including round-trip checks, not process CPU time.

This build limits backup data plus parity to under 375 decimal GB, with a second 378 GB guard including metadata. Benchmark restores check remaining space. Keep additional headroom for build files, filesystem overhead and scratch output.

MIT licensed.
