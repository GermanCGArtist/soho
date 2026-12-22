# Restore and test a restore

Goal: turn a snapshot back into a world, and confirm that it works.

## Before you start

- Pick a destination that does not exist. Its parent folder must exist.
- **Do not restore into the repository folder.** That stops most commands until you move the result out.

## Steps

1. Find the ID:

   ```sh
   soho list backups
   ```

2. Restore to a folder:

   ```sh
   soho restore backups first restored
   ```

   Or to a ZIP file. Only a name ending in lowercase `.zip` creates a ZIP, with uncompressed entries. `world.ZIP`
   creates a folder.

   ```sh
   soho restore backups first restored.zip
   ```

3. Check the result. Start a test server on a **copy** of the restored world, visit a few places and check player data.
4. Only then replace the live world. Keep the old one until you are sure.

## What you should see

Nothing on success. Soho checks the hash of every file before it writes it.

**A failed or interrupted restore leaves a partial folder or ZIP behind.** It can look like a world. A partial ZIP can
even open and pass an integrity test while files are missing. Never start a server on either. Delete it and restore
again to a fresh destination.

## Make restores faster

`soho index` builds lookup tables, so that restore and replay do not have to read every manifest. Run it once, and
again after you add snapshots. It is optional.

```sh
soho index backups
```

```text
3 lookup tables written, 18143 total index bytes
21979 mapped index bytes
```

The tables (`*.soho-idx1` and `restore.soho-map1`) take extra space and can be left out of a copy of the repository.
If the combined table is missing, out of date or corrupt, Soho uses the per-snapshot tables, or else the manifests.

To see how long opening and restoring take, set `SOHO_TIMING`:

```sh
SOHO_TIMING=1 soho restore backups first timed
```

```powershell
$env:SOHO_TIMING = "1"
soho restore backups first timed-powershell
Remove-Item Env:SOHO_TIMING
```

```text
open=2.3523ms restore=8.2984ms
```

`SOHO_READ_AHEAD` and `RAYON_NUM_THREADS` are in the
[environment variables](../reference/environment-and-limits.md#environment-variables).
