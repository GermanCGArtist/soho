# Commands

```text
soho init REPO
soho backup REPO INPUT ID [zstd|whole|chunk]
soho restore REPO ID NEW_FOLDER_OR_ZIP
soho replay REPO ID REGION_DIR [--cache-mib N]
soho index|list|stats|audit|verify|repair REPO
soho benchmark|measure REPO DAYS_DIRECTORY
soho trial OLD.zip NEW.zip
soho follow REPO DAYS_DIRECTORY SCRATCH_PREFIX
```

`soho`, `soho help`, `soho -h` and `soho --help` print this list with the version.

A command that succeeds exits with code 0. A failure prints `Error: ...` and exits with code 1. Except for `init`,
`trial` and `follow`, a command locks the repository while it runs, so only one can use it at a time. `audit` is an
exception to the exit codes: when data is missing it panics and exits with code 101.

| Command | Changes the repository | Output |
|---|---|---|
| [`init`](#init) | creates it | none |
| [`backup`](#backup) | adds a snapshot | one JSON line |
| [`restore`](#restore) | no | none |
| [`replay`](#replay) | no | binary stream and JSON lines |
| [`index`](#index) | writes lookup tables | two text lines |
| [`list`, `stats`](#list-and-stats) | no | text |
| [`audit`](#audit) | no | one JSON line per snapshot |
| [`verify`](#verify) | no | none, or an error |
| [`repair`](#repair) | yes | none, or an error |
| [`benchmark`](#benchmark) | adds snapshots | one JSON line per import |
| [`measure`](#measure) | temporary folder inside it | JSON lines |
| [`trial`](#trial) | no, does not use one | one JSON line |
| [`follow`](#follow) | no | JSON lines |

## init

```text
soho init REPO
```

Creates the folder `REPO` if needed and writes the marker file `SOHO`. The folder must be empty.

## backup

```text
soho backup REPO INPUT ID [zstd|whole|chunk]
```

| Argument | Default | Meaning |
|---|---|---|
| `INPUT` | required | a world folder, or a ZIP file (any file is read as ZIP) |
| `ID` | required | unused name, see [naming](../guides/back-up-a-world.md#name-snapshots) |
| mode | `zstd` | see [storage modes](../guides/back-up-a-world.md#storage-modes) |

The repository must not be inside an input folder.

| Output field | Meaning |
|---|---|
| `id` | snapshot ID |
| `input` | size of the ZIP file. For folder input, the size the system reports for the folder itself, not the world |
| `world` | total size of the files in the snapshot, in bytes |
| `new_bytes` | bytes added to the data packs |
| `parity` | bytes of the parity pack |
| `metadata` | bytes of both manifests |
| `total` | size of the repository after the backup |
| `objects` | new stored pieces (files, chunk records, gaps) |
| `reused_files` | entries that added no new data |
| `scanned_chunks` | chunks in region files that were split again |
| `seconds` | duration |

## restore

```text
soho restore REPO ID NEW_FOLDER_OR_ZIP
```

The destination must not exist. A name ending in `.zip` (lowercase) creates a ZIP with uncompressed entries, any other
name a folder. A failed restore leaves partial output. See [restore](../guides/restore.md).

## replay

```text
soho replay REPO ID REGION_DIR [--cache-mib N]
```

| Argument | Default | Meaning |
|---|---|---|
| `REGION_DIR` | required | folder of the `r.X.Z.mca` files inside the snapshot, `.` for the root |
| `--cache-mib N` | 512 | memory for cached chunks in MiB, 0 to disable |

The protocol is in [stream chunks](../guides/stream-chunks.md#protocol).

## index

```text
soho index REPO
```

Writes missing lookup tables and rebuilds the combined map.

```text
0 lookup tables written, 18143 total index bytes
21979 mapped index bytes
```

## list and stats

```text
soho list REPO
soho stats REPO
```

Both do the same: one line `ID ENTRIES` per snapshot, sorted by ID, then the repository size in bytes. Entries counts
files and folders.

```text
first 13
second 13
third 13
372932 bytes
```

## audit

```text
soho audit REPO
```

Counts allocated chunk records per snapshot, in ID order.

```text
{"chunks":300,"id":"second","new_chunks":22,"opaque":0,"regions":2,"reused_chunks":278}
```

`regions` are region files split into pieces. `opaque` are `.mca` files stored as one piece; their chunks are not
counted.

## verify

```text
soho verify REPO
```

Checks both manifests and all nine packs of every snapshot folder, and stops at the first problem. See
[what it does not check](../guides/verify-and-repair.md#what-verify-does-not-check).

## repair

```text
soho repair REPO
```

Rewrites a bad manifest from its twin, rebuilds one bad or missing pack per snapshot folder, and recreates a missing
or wrong `SOHO` marker. See [verify and repair](../guides/verify-and-repair.md).

## benchmark

```text
soho benchmark REPO DAYS_DIRECTORY
```

Backs up every `DAYS_DIRECTORY/<ID>/archive-*.zip` whose ID is not in the repository, in name order, in mode `zstd`.
See [benchmark](../guides/benchmark.md).

## measure

```text
soho measure REPO DAYS_DIRECTORY
```

Restores each snapshot to `REPO/rebuild.tmp`, compares it and removes it. Every snapshot in the repository needs a
folder in `DAYS_DIRECTORY`. Stops with `scratch exists` if `rebuild.tmp` is already there.

```text
{"differences":0,"files":13,"folder":true,"id":"2026-01-01","rep":0,"restore":0.0100588}
```

`restore` is the time in seconds, `rep` the repetition, `folder` whether an extracted folder exists, `differences` the
number of files that differ from that folder.

## trial

```text
soho trial OLD.zip NEW.zip
```

Takes two ZIP files, no repository. It picks `.mca` files under 64 MiB whose CRC differs, samples up to 48, and prints
byte totals for different ways to store the change.

```text
{"adaptive":10171,"binary":10171,"binary_cpu_ns":12522200,"candidates":22,"changed_regions":2,"chunk":17397,"chunk_zstd":10171,"exact":0,"nbt":10171,"nbt_cpu_ns":79720400,"sample":2,"seconds":0.0142935,"whole":1245184,"whole_zstd":139628,"wins":0}
```

| Field | Meaning |
|---|---|
| `changed_regions`, `sample` | changed region files, and how many were used |
| `whole`, `whole_zstd` | bytes of the new files, plain and compressed |
| `chunk`, `chunk_zstd` | bytes of pieces not in the old file, plain and compressed |
| `binary` | the same, using a delta against the old chunk where smaller |
| `nbt` | delta of the decompressed chunk, plus what is needed to rebuild the original bytes |
| `adaptive` | the smaller of the two per piece |
| `candidates`, `exact`, `wins` | pieces with an old chunk, recompressions that matched exactly, pieces where a delta helped |
| `binary_cpu_ns`, `nbt_cpu_ns`, `seconds` | summed task times in nanoseconds (not CPU time), and total time |

## follow

```text
soho follow REPO DAYS_DIRECTORY SCRATCH_PREFIX
```

Like `measure` while another process imports. It waits up to 15 minutes for each snapshot, then restores to
`SCRATCH_PREFIX-<number>-<rep>` and removes it. The prefix must not exist and must not start with the repository path
as you typed it (only the text is compared: with repository `fb`, `fb/s` is rejected but `./fb/s` is accepted, so check
yourself that it is outside). It must contain a folder part (`./scratch`, not `scratch`). A snapshot must be smaller than 16 GB.
