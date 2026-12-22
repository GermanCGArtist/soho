# Record a server

Goal: log block changes and player positions on a Fabric server, as extra history between your backups.

Soho Recorder 0.1.0 is an **experimental pre-release** for a Fabric **dedicated** server on Minecraft 26.3. It is not a
backup. This release has no renderer, and Soho has no command that reads or plays its recordings.

## Before you start

- You need Java 25, Fabric Loader 0.20.1 or later, and Minecraft 26.3. Fabric API is not needed. Players install
  nothing.
- Stop the server and keep a copy of the world as your starting point. Keep making consistent backups.
- **Tell your players that the server is recorded.** By default, player UUID, position and view direction are logged.
  Chat and inventories are not captured, and nothing is uploaded. Keep the recordings private.
- To leave players out, start the server with `-Dsoho.noPlayers=true` before `-jar`.

## Steps

1. Download `soho-recorder-0.1.0+mc26.3.jar` from the
   [release page](https://github.com/GermanCGArtist/soho/releases/tag/recorder-v0.1.0-mc26.3).
2. Put only that JAR into the server's `mods` folder.
3. Start the server. Look for `[Soho] Recording to soho-recordings/...` in the log.
4. Check that a new folder appears under `soho-recordings` in the server's working directory.

To record without player positions:

```sh
java -Dsoho.noPlayers=true -jar server.jar nogui
```

## What a session folder holds

Every server start creates one folder.

| File | Content |
|---|---|
| `session.txt` | format name, Minecraft version and world folder name |
| `states.tsv` | block state ID and its text form |
| `00000000.soh.gz`, ... | the events, numbered from 0 |
| `00000000.soh.gz.sha256`, ... | SHA-256 of each segment |
| `*.part` | the segment being written |
| `CLOSED` | the writer shut down cleanly |
| `INCOMPLETE` | recording stopped after an error, with the reason |

A segment is finished after about 15 minutes, after 128 MiB of raw events, or at a clean shutdown.

## Collect recordings

1. Copy whole session folders. Ignore `.part` files until they are finished.
2. Check that the numbers start at 0 and have no gap.
3. Check each segment against its `.sha256` file, for example in the session folder:

   ```sh
   sha256sum -c *.sha256
   ```

4. Look into a stopped session without `CLOSED`, any `INCOMPLETE` file, errors in the server log and gaps.

## What you should see

A `[Soho] Recording to ...` line at server start, finished `.soh.gz` segments with `.sha256` files while the server
runs, and after a clean shutdown a `CLOSED` file in the session folder.

## If recording stops

The log shows `[Soho] RECORDING STOPPED. History incomplete: ...`, and Soho tries to write the reason to the file
`INCOMPLETE`. The server keeps running without recording. Recording starts again only with a server restart, in a new
session folder. Depending on where the error happened, that shutdown can hang; if it does not finish, end the server
process after you confirmed that the world was saved. Make a fresh backup, because the history has a gap.

## Limits and risks

- Only block changes that go through `LevelChunk.setBlockState` are captured. Missing are writes that bypass it, full
  chunk generation, lighting, block entity data, inventories, mobs, and who made a change. Player positions show where
  players were, not who edited.
- Nothing is deleted automatically. Watch the free disk space.
- If the disk cannot keep up, the queue fills and the server slows down.
- A crash can lose buffered events and the segment being written.
- If the recorder cannot start, the server runs on without it and logs `[Soho] RECORDING DISABLED`.

## Build it yourself

See [development](../development.md#recorder).

Related: [recorder binary format](../reference/recorder-format.md).
