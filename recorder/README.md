# Soho Recorder 0.1.0 — Fabric dedicated server, Minecraft 26.3

Use Java 25 and Fabric Loader 0.20.1. Place only the released recorder JAR in the server mods directory and restart. No client installation or Fabric API required. Built with Gradle 9.8.2 and Loom 1.19.7. Run gradle build smoke in this directory to test the packaged mixins and writer.

Before first startup, retain a stopped-server copy of the world as your baseline. Take periodic consistent backups too. Check for [Soho] Recording to ... and new soho-recordings folders in the server working directory. Announce recording to players. Player UUID, position, yaw and pitch are logged on change each tick unless you set -Dsoho.noPlayers=true before -jar. No chat or inventory capture. No upload. Keep recordings private.

Each launch starts a session. Download whole session folders including session.txt, states.tsv and SHA-256 files. Ignore .part files until sealed after about 15 minutes, 128 MiB of raw events, or clean shutdown. Check sequence numbers starting at zero. CLOSED indicates writer shutdown. Missing CLOSED on a stopped session, INCOMPLETE, log errors or gaps require investigation. There is no automatic deletion. Monitor free space. Queue saturation can slow the server. A crash can lose buffered events and the active segment.

Experimental capture of writes through LevelChunk.setBlockState, including old and new states. It cannot catch writes that bypass that method, full chunk generation, lighting, block entity data, inventories, mobs, or the actor responsible for an edit. Player samples are movements, not edit attribution. This is supplementary history, not a complete backup. No renderer or built-in Stage/Soho timeline importer in this release.

## Binary v1

Gzip streams begin with bytes 53 4f 48 01 (hex). All numbers are big endian. Each event starts with u8 type and i32 session tick (first tick 0). Preserve stream order across files. The session-wide state table maps integer ID to the block state's string representation.

1. Dimension declaration. i32 ID, i32 UTF-8 byte length, identifier bytes.
2. Block write. Six i32 values for dimension ID, x, y, z, old state ID, new state ID.
3. Player pose. UUID (16 bytes), i32 dimension, three f64 coordinates, f32 yaw and pitch.
4. Player disconnected. UUID (16 bytes).
5. End of tick. i64 Unix time in milliseconds.

