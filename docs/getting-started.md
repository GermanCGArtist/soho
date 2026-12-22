# Getting started

This page takes you from a fresh clone to a restored copy of your world.

## Before you start

- Build Soho and make the `soho` name available, as in [Install](../README.md#install).
- Stop the Minecraft server, or close the single-player world.
- Have at least 2 GB of free space on the drive of the repository, plus room for the backup.
- Choose a repository folder outside the world folder, preferably on another drive.

## 1. Create a repository

A repository is the folder where Soho keeps all snapshots.

```sh
soho init backups
```

Success prints nothing. The folder must be new or empty.

## 2. Back up the world

`world` is the world folder. `first` is the ID you give this snapshot.

```sh
soho backup backups world first
```

Soho prints one line of JSON. This one comes from a small generated test world:

```text
{"id":"first","input":4096,"metadata":30694,"new_bytes":140446,"objects":341,"parity":92663,"reused_files":0,"scanned_chunks":300,"seconds":0.0363588,"total":263804,"world":1245734}
```

`world` is the size of the files in bytes and `total` is the size of the whole repository. The
[command reference](reference/commands.md#backup) explains the other fields.

## 3. List and verify

```sh
soho list backups
soho verify backups
```

`list` prints each snapshot with its number of entries (files and folders), then the repository size:

```text
first 13
263804 bytes
```

The size in your output depends on your world and on how many snapshots you have. `verify` prints nothing when it finds
no damage.

## 4. Test a restore

```sh
soho restore backups first restored
```

`restored` must not exist. Compare it with the original:

```sh
diff -r world restored
```

```powershell
function Get-Tree($dir) {
    $root = (Resolve-Path $dir).Path
    Get-ChildItem $root -Recurse -File | ForEach-Object {
        $_.FullName.Substring($root.Length) + ' ' + (Get-FileHash -LiteralPath $_.FullName).Hash
    }
}
Compare-Object (Get-Tree world) (Get-Tree restored)
```

No output means that the contents match. Delete `restored` yourself when you are done.

## Next

- [Back up a world](guides/back-up-a-world.md), including a script that does the backup and the check for you.
- [Verify and repair](guides/verify-and-repair.md).
