# Benchmark a set of backups

Goal: import a series of dated world ZIPs, time restores, and write a report.

This is for measuring Soho itself. You do not need it to make backups.

## Before you start

Put one folder per snapshot into a days folder. The folder name becomes the snapshot ID, so use names that sort by
time.

```text
days/
  2026-01-01/
    archive-2026-01-01.zip
    archive-2026-01-01/       optional: the same ZIP extracted
  2026-01-02/
    archive-2026-01-02.zip
```

- The ZIP name must start with `archive-`. Keep exactly one per folder.
- **No other dot in the ZIP name.** `archive-2026.01.01.zip` can make `measure` fail and leave a folder behind that
  blocks the repository.
- If the extracted folder exists, restored files are compared with it. Otherwise, or when they differ, with the ZIP.
- Use a new repository. `measure` creates and deletes `rebuild.tmp` inside it.
- Python 3 is needed for the report.

## Steps

Run these in an empty working folder. The scripts write `import.log`, `timing.log`, `audit.log` and `trial.log`, which
`report.py` reads by name.

In sh:

```sh
soho init bench
soho benchmark bench days > import.log
soho measure bench days > timing.log
soho audit bench > audit.log
soho trial days/2026-01-01/archive-2026-01-01.zip days/2026-01-02/archive-2026-01-02.zip > trial.log
```

In Windows PowerShell, plain `>` writes UTF-16, which `report.py` cannot read. Use this instead:

```powershell
soho init bench-ps
soho benchmark bench-ps days | Out-File -Encoding utf8 import.log
soho measure bench-ps days | Out-File -Encoding utf8 timing.log
soho audit bench-ps | Out-File -Encoding utf8 audit.log
soho trial days\2026-01-01\archive-2026-01-01.zip days\2026-01-02\archive-2026-01-02.zip | Out-File -Encoding utf8 trial.log
```

Then write the report, with the path to `report.py` in your clone:

```sh
python report.py
```

## What you should see

`report.py` creates `reports/` with `worlds.csv`, `results.json`, `summary.md`, `growth.svg` and `restore.svg`. It
prints the start of the summary. For three tiny generated worlds:

```text
# Soho benchmark

3 of 3 imports measured. 0.000 GB of ZIP input used 0.000 GB including redundancy (23.85% saved).
Median rebuild 0.01 s, range 0.01 to 0.01 s. Total ingest time 0.0 minutes.
```

The explanation in `summary.md` is fixed text. It says that restores went to a separate drive and that imports and
restores may overlap, whatever you did. Edit it to match your run. `measure` restores into the repository's drive.

## The commands

- `benchmark` imports each archive that is not in the repository yet, in mode `zstd`.
- `measure` restores every snapshot once, and the first, middle and last three times. It checks the output, then
  removes it.
- `audit` counts chunks per snapshot in ID order: how many are new and how many were seen before.
- `trial` compares ways to store changed chunks, on up to 48 changed region files. It counts only the added data of
  each file pair, without manifests or parity, and checks that every delta can be reversed. It only measures sizes; no
  Soho repository uses these methods.
- `follow` can replace `measure` while another process is still importing. It waits for each snapshot, up to 15
  minutes, and restores into temporary folders next to the prefix you give. The prefix must contain a folder part, such
  as `./scratch` or a path on another drive:

  ```sh
  soho follow bench days ./scratch > timing.log
  ```

  Do not run `repair` or any other command that changes the repository at the same time. `follow` takes no lock.

Times exclude opening the repository, the comparison and the cleanup. Buffered writes, the operating system cache and
other disk traffic affect them.

Related: [command reference](../reference/commands.md).
