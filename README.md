# Soho

Soho is an experimental command-line tool that makes lossless, deduplicated backups of Minecraft Java worlds.

## Read this before you rely on it

- Keep your original world and an independent backup, on another drive. One drive cannot protect you from drive failure.
- Test restores. A successful `soho verify` does not prove that every snapshot can be restored
  ([what it checks](docs/guides/verify-and-repair.md#what-verify-does-not-check)).
- Stop the server before you back up a world folder. Soho does not notice files that change while it reads them.
- If a snapshot folder is lost or deleted, or `soho repair` cannot fix a damaged one, stop using that repository for
  new backups. They can succeed, even pass `verify`, and still be impossible to restore. Start a new repository
  ([details](docs/guides/verify-and-repair.md#when-to-stop-using-a-repository)).
- Put nothing of your own into the repository folder. Any extra folder in it stops most commands.
- Repositories are not encrypted.

## What it does

- Stores many snapshots of a world in one repository. Data that did not change is stored once, down to single chunks.
- Restores file contents byte for byte, including region headers, unused sectors, padding, external chunk files and
  mod data. ZIP compression, ZIP entry metadata, timestamps and filesystem permissions are not preserved.
- Takes a world folder or a ZIP file as input, and restores to a folder or a ZIP file.
- Detects damaged files and can rebuild one lost or damaged pack per snapshot from parity.
- Serves single chunks from a snapshot to another program without restoring files ([replay](docs/guides/stream-chunks.md)).
- Comes with an optional [server recorder mod](recorder/README.md) for block changes between backups.

## Install

You build Soho from source. You need stable Rust with edition 2024 support and a C compiler. On Windows, use the MSVC
toolchain.

```sh
git clone https://github.com/GermanCGArtist/soho.git
cd soho
cargo build --locked --release
```

The executable is `target/release/soho` (`soho.exe` on Windows). The examples call it `soho`. To use that name in the
current terminal, run one of these in the `soho` folder:

```sh
export PATH="$PWD/target/release:$PATH"
```

```powershell
$env:PATH = "$PWD\target\release;$env:PATH"
```

## Quick start

Stop the server first. `world` is your world folder, `backups` is a new or empty folder.

```sh
soho init backups
soho backup backups world first
soho verify backups
soho restore backups first restored
```

`restored` must not exist yet. Open it, or start a test server on a copy of it, to confirm that the backup is usable.
[Getting started](docs/getting-started.md) explains each step and shows the output.

## Documentation

- [All pages](docs/README.md)
- [Getting started](docs/getting-started.md)
- [Commands](docs/reference/commands.md)
- [Troubleshooting](docs/troubleshooting.md)
- [Development](docs/development.md)

## License

[MIT](LICENSE).
