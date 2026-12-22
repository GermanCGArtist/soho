# Environment variables and limits

## Environment variables

| Name | Default | Meaning |
|---|---|---|
| `SOHO_READ_AHEAD` | `2` | restore, measure, follow: batches of 32 files loaded in the background, 0 to 16. 0 disables. Not related to the replay cache |
| `SOHO_TIMING` | unset | when set to any value, `restore` prints `open=... restore=...` to standard error |
| `RAYON_NUM_THREADS` | number of CPU cores | number of worker threads |

```sh
RAYON_NUM_THREADS=4 SOHO_READ_AHEAD=0 soho restore backups first restored-slow
```

The recorder has one Java system property: `-Dsoho.noPlayers=true` turns off player logging.

The example scripts read `SOHO`, the path of the executable.

## Limits

Sizes with GB are decimal, GiB and MiB are binary.

| Limit | Value | Message |
|---|---|---|
| Size of one file, from folder input | below 1 GiB | `file too large` |
| Size of one ZIP entry, packed and unpacked | below 1 GiB | `entry too large` |
| ZIP compression | stored or deflate | `unsupported ZIP codec` |
| ZIP entries | not encrypted, no links, UTF-8 names | `encrypted, linked, malformed directory or non UTF-8 entry` |
| Links in a folder, including Windows junctions | none | `symlink` |
| Paths | no `\`, `:`, `.` or `..` parts, no trailing dot or space | `unsafe path: ...` |
| Size of a repository | about 375 GB of data and parity, 378 GB with metadata | `storage budget`, `budget` |
| Free space during backup and `index` | more than 2 GB beyond what is being written | `insufficient disk space` |
| `measure`: repository plus the restored world | below 396 GB, plus the free space rule | `budget` |
| `follow`: size of one snapshot | below 16 GB | `budget` |
| `follow`: repository plus snapshot | below 396 GB | `budget` |
| `follow`: free space on the scratch drive | more than 2 GB beyond the snapshot | `insufficient disk space` |
| `SOHO_READ_AHEAD` | 0 to 16 | `read ahead must be 0..16` |
| Coordinates per replay request | 4096 | `maximum 4096 coordinates` |
| Decompressed chunk in replay | 64 MiB | `invalid NBT size`, `large raw chunk` |

A ZIP folder entry that declares a size above 0 is rejected as a malformed directory.

Memory: a backup reads up to 32 files at once into memory. Opening a repository keeps an index of all stored pieces;
large histories can need several GB.

Keep extra free space for the filesystem and for restores.
