# Troubleshooting

Headings are the messages Soho prints. The text after `os error` comes from your operating system; the ones shown here
are from Windows and differ on Linux and macOS.

## Error: Cannot create a file when that file already exists. (os error 183)

On `backup`. An earlier backup failed or was interrupted and left `REPO/pending`. This happens when Soho stops after it
started writing, for example at an unreadable or oversized file, a full disk or Ctrl+C.

On `restore` to a folder, the same message means that the destination exists. Choose a new one.

1. Make sure no Soho process is running.
2. Move `REPO/pending` to a place **outside** the repository. It was never published.
3. Fix the cause of the failure and run the backup again.

## Error: The process cannot access the file because another process has locked a portion of the file. (os error 33)

Either another Soho command (such as a running `replay`) uses the repository, or another program has locked a file of
the world. Stop it and try again. In the second case, move `REPO/pending` away first.

## Error: lost both manifests: PATH

A folder inside the repository has no usable `manifest` or `mirror`. Look at the path in the message.

- It is **not** a 64-character name (for example `rebuild.tmp`, a restore you made there, or a folder you created):
  move it out of the repository. `rebuild.tmp` is left over from a failed `measure`.
- It is a snapshot folder: that snapshot is lost, and `list`, `backup`, `verify` and `repair` fail for the whole
  repository. **Do not delete it.** Copy the repository, start a new one for new backups, and try to restore the other
  snapshots. If you had run `soho index` before the damage, restores of other snapshots can still work; without the
  lookup tables they fail with the same message.

## Error: nonempty

`init` needs an empty or new folder.

## Error: duplicate snapshot

The ID is already used. Choose another.

## Error: unknown snapshot

No snapshot has this ID. Run `soho list REPO`.

## Error: bad snapshot id

The ID contains `/`.

## Error: unsafe path: NAME

The ID, or a file or ZIP entry name, contains `\`, `:`, a `.` or `..` part, or ends in a dot or space. Rename it. If the
name came from a file or ZIP entry, move `REPO/pending` out of the repository before the next backup.

`Compress-Archive` in Windows PowerShell 5.1 writes entry names with `\`, which Soho rejects. Back up the folder itself,
or create the ZIP with another tool.

## Error: unknown mode

The mode is `zstd`, `whole` or `chunk`.

## Error: repo inside input

The repository is inside the world folder you are backing up. Put it elsewhere.

## Error: symlink

The world folder contains a symbolic link or Windows junction. Replace it with the real files.

## Error: file too large

A file in the world folder is 1 GiB or larger. Soho cannot store it. Move it out of the input. `entry too large` is the
same for ZIP input. Then move `REPO/pending` out of the repository.

## Error: encrypted, linked, malformed directory or non UTF-8 entry

A ZIP entry is encrypted, is a link, has a name that is not UTF-8, or is a folder entry that declares data. Extract the
ZIP and back up the folder instead, after checking what is in it. Move `REPO/pending` out of the repository first.

## Error: unsupported ZIP codec

The ZIP uses a compression other than stored or deflate. Extract it and back up the folder, or create it again. Move
`REPO/pending` out of the repository first.

## Error: invalid Zip archive: Could not find EOCD

`INPUT` is a file that is not a ZIP, or a download that was cut off. Other texts starting with `invalid Zip archive` are
the same kind of problem.

## Error: invalid ZIP entry NAME

The size or checksum of an entry does not match. The ZIP is damaged; get it again. Move `REPO/pending` out of the
repository first.

## Error: insufficient disk space

Less than 2 GB would remain on the drive. Free space, then move `pending` away.

## Error: storage budget

The repository would pass its [size limit](reference/environment-and-limits.md#limits). `Error: budget` is the same at
the last step. Start a new repository and keep the old one.

## Error: ID damaged packs [N]

From `verify` or `repair`, for example `Error: first damaged packs [0]`. With one number, run `soho repair`. With more
than one, see [when repair cannot fix it](guides/verify-and-repair.md#when-repair-cannot-fix-it).

## Error: bad manifest

One of the two manifest copies differs. Run `soho repair`. `bad mirror` is the same.

## Error: The file exists. (os error 80)

- On `restore`: the ZIP destination exists. A folder destination that exists gives os error 183. Choose a new name.
- On `repair`: a `recovery` file from an interrupted repair is in a snapshot folder. Move it out of the repository.

## Error: missing object

On `restore` or `replay`: data the snapshot needs is gone, for example because an earlier snapshot folder was deleted
or damaged. `verify` can report nothing in this case. Restore the missing folder from a copy of the repository.
Otherwise [stop using the repository for new backups](guides/verify-and-repair.md#when-to-stop-using-a-repository).

## Error: mapping pack: ...

A pack file needed for a restore cannot be opened. Run `soho verify` and `soho repair`.

## Error: failed hash NAME

The restored content of this file does not match. The data is damaged. Run `soho verify`, then
[repair](guides/verify-and-repair.md). The destination holds a partial restore; delete it.

## Data corruption detected, Unknown frame descriptor, Dictionary mismatch

From `restore`, `replay` or `audit`, after `Error: `. Related texts are `Dictionary is corrupted`,
`Src size is incorrect`, `Unsupported frame parameter` and, from `audit`, `failed to fill whole buffer`. A pack is
damaged. Run `soho verify`, then [repair](guides/verify-and-repair.md), and delete any partial output.

## audit panics with `no entry found for key`

`soho audit` does not print an `Error:` line when data is gone, for example after a lost snapshot folder. It stops
with a panic message and exit code 101. See [missing object](#error-missing-object).

## `[Soho] RECORDING STOPPED. History incomplete: ...`

In the server log. See [if recording stops](guides/record-a-server.md#if-recording-stops).

## Error: unknown version

The `SOHO` marker does not contain `1`. If this is a Soho repository of format v1, `soho repair REPO` rewrites the
marker.

## Error: The system cannot find the file specified. (os error 2)

A file does not exist. For `list`, `verify` and other commands, `REPO` is not a Soho repository or its `SOHO` marker is
missing; `soho repair` recreates the marker of a real repository. For `backup`, check `INPUT`. If the folder of `REPO`
or of a destination does not exist, the message is `The system cannot find the path specified. (os error 3)`.

## Error: no valid Soho generation found

`repair` found no `SOHO` marker and no snapshot folder with a readable manifest. Check the path.

## Error: unsupported Minecraft compression N at X,Z

`replay` reads gzip, zlib and uncompressed chunks only. Restore the snapshot instead.

## Error: no region files under PATH

`REGION_DIR` does not match a folder with `r.X.Z.mca` files in the snapshot. Use the path inside the snapshot with `/`,
or `.`.

## Error: expected --cache-mib N

The only option of `replay` is `--cache-mib` followed by a number.

## Error: read ahead must be 0..16

Fix `SOHO_READ_AHEAD`. A value that is not a number gives `invalid digit found in string`.

## Error: waiting for ID

`follow` waited 15 minutes and the snapshot did not appear in the repository.

## Error: The filename, directory name, or volume label syntax is incorrect. (os error 123)

On `follow`: the scratch prefix has no folder part. Write `./scratch`.

## Error: scratch exists

`measure` found `REPO/rebuild.tmp` from an earlier run. Move or delete that folder.

## Error: soho init|backup|benchmark|list|stats|restore|measure|verify|repair REPO [args]

The command needs more arguments. `Error: missing argument`, `Error: missing ID` and `Error: unknown command` mean
similar things. Run `soho --help`.

## Other messages

| Message | Command | Meaning and fix |
|---|---|---|
| `duplicate name` | `backup` | two inputs have the same name. Move `REPO/pending` out. A ZIP with a repeated entry does not give this message: only one of the entries is stored, without a warning |
| `non UTF-8` | `backup` | a file name is not valid UTF-8. Rename it |
| `pack mismatch`, `manifest mismatch` | `backup` | the data read back differs from what was written. Check the drive, move `pending` away |
| `repair mismatch` | `repair` | the other packs passed their check, but the rebuilt one does not match. Suspect the drive, the memory or a change during the repair. Move the `recovery` file that stays in the snapshot folder out before you retry |
| `short pack` | `restore`, `replay` | a pack is shorter than expected. Run `soho repair` |
| `invalid chunk length`, `invalid region header`, `missing chunk offset` | `replay` | a region or chunk record is not what its header says. Run `soho verify`; if that passes, the region was already like this when it was backed up |
| `cache size overflow` | `replay` | `--cache-mib` is too large. Use a smaller value |
| `header hash`, `unknown layout`, `incomplete region` | `audit` | stored region data does not fit. Run `soho verify` |
| `missing external chunk` | `replay` | a `.mcc` file that belongs to a chunk is not in the snapshot |
| `bad replay object` | `replay` | stored data is damaged. Run `soho verify` |
| `expected region directory` | `replay` | add the `REGION_DIR` argument |
| `missing archive` | `measure` | a snapshot folder in the days folder has no `archive-*.zip` |
| `restored file count`, `archive size`, `zip order`, `zip mismatch` | `measure`, `follow` | the restored files differ from the comparison source |
| `choose unused scratch outside repo` | `follow` | pick a prefix that does not exist and is outside the repository |
