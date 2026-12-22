# Back up a world

Goal: add a snapshot of your world to a repository that you can restore later.

## Before you start

- **Stop the server** and wait until it has exited, or back up an immutable copy of the world (for example a
  filesystem snapshot). Soho reads each file once and does not notice changes. A backup of a running world can report
  success and still hold a world in a half-saved state.
- On Windows, a file that another program has locked stops the backup with
  [os error 33](../troubleshooting.md#error-the-process-cannot-access-the-file-because-another-process-has-locked-a-portion-of-the-file-os-error-33).
- The input must be data you trust. Soho rejects links, names that are not UTF-8, and any file of 1 GiB or more. See
  [limits](../reference/environment-and-limits.md#limits).
- Create the repository once with `soho init backups`.

## Choose folder or ZIP input

| Input | Use it when | What to know |
|---|---|---|
| Folder | the world is on this machine | every file is read and hashed on every backup |
| ZIP file | you download backups from a host | entries must be stored or deflated, and not encrypted |

For ZIP input, all bytes of file data are read. A deflated entry can reuse the earlier result when its compressed
bytes, size and CRC are unchanged. Soho never skips a file because of its timestamp.

A restore reproduces the paths inside the input. If your ZIP has a top folder `world/`, the restored data has it too.

## Name snapshots

The ID is any name without `/`, `\`, `:` that is not `.` or `..` and does not end in a dot or a space. It must be
unused in the repository.

Use IDs that sort by time, such as `2026-03-01_04-00`. Soho treats the alphabetically last ID as the previous
snapshot when it looks for unchanged files. Other names still give correct backups.

## Steps

1. Stop the server.
2. Check the repository before you add to it. If this prints an error, see
   [verify and repair](verify-and-repair.md). `verify` does not notice a lost or deleted snapshot folder. If one is
   gone, or repair cannot fix a damaged one, [start a new repository](verify-and-repair.md#when-to-stop-using-a-repository):
   further backups can succeed, even pass `verify`, and still be impossible to restore.

   ```sh
   soho verify backups
   ```

3. Run the backup:

   ```sh
   soho backup backups world 2026-03-01_04-00
   ```

   For a ZIP file:

   ```sh
   soho backup backups world.zip 2026-03-02_04-00
   ```

4. Check the repository again:

   ```sh
   soho verify backups
   ```

5. Start the server again.
6. [Test a restore](restore.md) regularly. It is the only proof that a snapshot can be restored.

## Storage modes

Add one of these after the ID. `zstd` is the default.

| Mode | Splits region files into chunks | Compresses with Zstandard |
|---|---|---|
| `zstd` | yes | yes, where it makes the data smaller |
| `chunk` | yes | no |
| `whole` | no | yes, where it makes the data smaller |

```sh
soho backup backups world 2026-03-03_04-00 whole
```

To compare the modes, use a fresh repository for each one. Region files with a layout that Soho does not recognise are
always stored as whole files.

## A script for every backup

[backup.ps1](../examples/backup.ps1) and [backup.sh](../examples/backup.sh) create the repository when it is missing,
pick a sortable ID, verify, back up and verify again. They do not stop or start your server. Give a third argument
(`-TestRestore` in PowerShell) with a new folder to also restore the snapshot there; do this regularly.

```powershell
.\docs\examples\backup.ps1 -World world -Repo backups
```

```sh
sh docs/examples/backup.sh world backups
```

If `soho` is not on your `PATH`, set the `SOHO` environment variable to the executable. If PowerShell refuses to run
scripts on your machine, read `Get-Help about_Execution_Policies`.

## What you should see

One JSON line from `backup`, and nothing from `verify`:

```text
{"id":"second","input":145893,"metadata":25306,"new_bytes":10671,"objects":26,"parity":8771,"reused_files":8,"scanned_chunks":300,"seconds":0.0286297,"total":308552,"world":1245733}
```

Here only 10671 new bytes of data were stored for a world of 1245733 bytes.

## Keep in mind

- There is no way to delete old snapshots. **Never remove a folder inside the repository.** Later snapshots use data
  stored by earlier ones. When a repository gets too large, start a new one.
- A backup that fails after it started writing, or is interrupted, leaves a `pending` folder that blocks the next
  backup. See
  [troubleshooting](../troubleshooting.md#error-cannot-create-a-file-when-that-file-already-exists-os-error-183).

Related: [backup command](../reference/commands.md#backup).
