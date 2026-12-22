# Verify and repair

Goal: find damage in a repository and fix what can be fixed.

Each snapshot folder holds two copies of its list of files (the manifest), eight data packs and one parity pack. So
Soho can rebuild one bad manifest from its twin, or one bad pack from the other eight.

## Before you start

- No other Soho command may use the repository.
- **Copy the damaged repository before you repair it**, if you have the space.

## Steps

1. Check:

   ```sh
   soho verify backups
   ```

   No output means that the manifests and packs of every snapshot folder are intact. A problem prints one line, for
   example:

   ```text
   Error: first damaged packs [0]
   ```

   or `Error: bad manifest`. `verify` stops at the first problem.

2. Repair:

   ```sh
   soho repair backups
   ```

3. Verify again. There must be no output.
4. [Test a restore](restore.md).

`repair` also recreates a missing `SOHO` marker file when at least one snapshot folder has a readable manifest.

## What verify does not check

`verify` checks each snapshot folder on its own. It does not check that all data a snapshot needs is still there.
Snapshots share data with earlier ones. If a whole snapshot folder is lost, `verify` still reports nothing, and a later
snapshot fails on restore with `Error: missing object`.

A test restore is the only check that a snapshot can be restored.

## When repair cannot fix it

Parity covers **one** pack per snapshot folder. With two or more damaged packs, `verify` and `repair` report for example
`Error: first damaged packs [0, 1]`, and `repair` stops there without looking at the remaining snapshots.

In that case:

1. Do not add further backups to this repository. Soho does not check that data it already has is still readable. In a
   test with two lost packs, the next backup of the same world stored nothing new, reported success, and could not be
   restored.
2. Keep the damaged repository. Do not delete folders in it.
3. Create a new repository and back up your world into it.
4. Restore what you still need from the old one, each snapshot to a fresh folder. Discard any restore that fails.

If both manifests of one snapshot folder are lost, most commands fail for the whole repository. See
[lost both manifests](../troubleshooting.md#error-lost-both-manifests-path).

An interrupted repair can leave a file `recovery` in a snapshot folder. The next repair of that folder then fails with
`The file exists. (os error 80)`. Move the `recovery` file out of the repository and repair again.

Soho gives no guarantee against deliberate changes to the files, lost folders, loss of both manifests, or several lost
packs in one snapshot folder. Do not edit or replace files in a repository while Soho runs.

Related: [repository format](../reference/repository-format.md).
