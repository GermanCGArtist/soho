# Soho documentation

## For users

- [Getting started](getting-started.md): from nothing to a first backup and restore.
- [Back up a world](guides/back-up-a-world.md): stop the server, choose folder or ZIP, name snapshots.
- [Restore and test a restore](guides/restore.md): get a world back and make restores faster.
- [Verify and repair](guides/verify-and-repair.md): find damage and fix what parity can fix.
- [Stream chunks with replay](guides/stream-chunks.md): read chunks from a snapshot in your own program.
- [Record a server](guides/record-a-server.md): log block changes and player positions between backups.
- [Benchmark a set of backups](guides/benchmark.md): measure size and speed on your own data.
- [Troubleshooting](troubleshooting.md): error messages, causes and fixes.

## Examples

- [backup.ps1](examples/backup.ps1): back up and verify, PowerShell.
- [backup.sh](examples/backup.sh): back up and verify, sh.
- [replay_client.py](examples/replay_client.py): a small Python client for `soho replay`.

## Reference

- [Commands](reference/commands.md)
- [Environment variables and limits](reference/environment-and-limits.md)
- [Repository format v1](reference/repository-format.md)
- [Recorder binary format v1](reference/recorder-format.md)

## For developers

- [Development](development.md): build, test, code layout.
