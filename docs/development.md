# Development

## Build and test

You need stable Rust with edition 2024 support and a C compiler (on Windows the MSVC toolchain).

```sh
cargo build --locked --release
cargo test --locked --release
```

## Code layout

| Path | Content |
|---|---|
| `src/main.rs` | manifest structures, repository opening, verify and repair, argument handling. It pulls in the files below with `include!` |
| `src/backup.rs` | input reading, region splitting, packs, publishing |
| `src/restore.rs` | restore, comparison, `measure` |
| `src/index.rs`, `src/mapped.rs` | lookup tables |
| `src/replay.rs` | chunk cache and replay protocol |
| `src/follow.rs`, `src/audit.rs`, `src/trial.rs` | the measurement commands |
| `src/tests.rs`, `tests/cli.rs` | unit and command-line tests |
| `report.py`, `replay_bench.py` | report and replay timing scripts |
| `recorder/` | the Fabric server mod |

Restore decompresses straight into one memory buffer per output file, with one Zstandard context per thread, and checks
the file hash before it writes. Opening a repository reads all manifests and builds the index of pieces in memory.

## Recorder

The recorder is built with Java 25 and Gradle. The repository has no Gradle wrapper; release 0.1.0 was built with
Gradle 9.8.2 and Loom 1.19.7 (`build.gradle` asks for `1.19-SNAPSHOT`). In `recorder/`:

```text
gradle build smoke
```

`smoke` starts the Fabric loader with the packaged JAR and a probe mod, checks that both mixins apply and that the
writer finishes a session.

## Releases

The recorder is published as a GitHub pre-release with the tag `recorder-v<version>-mc<minecraft>`. The `soho`
command-line tool has no published binaries.
