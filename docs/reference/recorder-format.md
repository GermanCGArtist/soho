# Recorder binary format v1

Written by [Soho Recorder](../guides/record-a-server.md). Each segment `NNNNNNNN.soh.gz` is a gzip stream that starts
with the bytes `53 4f 48 01` (hex). All numbers are big-endian.

Each event starts with a u8 type and an i32 session tick (the first tick is 0).

| Type | Event | Data after the tick |
|---|---|---|
| 1 | dimension declaration | i32 ID, i32 UTF-8 byte length, identifier bytes |
| 2 | block write | six i32: dimension ID, x, y, z, old state ID, new state ID |
| 3 | player position | UUID (16 bytes), i32 dimension ID, three f64 coordinates, f32 yaw, f32 pitch |
| 4 | player disconnected | UUID (16 bytes) |
| 5 | end of tick | i64 Unix time in milliseconds |

- Read the segments of a session in number order. A dimension is declared once per session, so a later segment can use
  an ID declared in an earlier one.
- A player position is written only when it changed since the last tick.
- A block write is written when the new state differs from the old one.

## Session files

`states.tsv` has one line per block state: the numeric ID, a tab, and the state as text. It applies to the whole
session.

`session.txt`:

```text
soho-v1
minecraft=26.3
world=world
```

`NNNNNNNN.soh.gz.sha256` holds the SHA-256 of the compressed file, two spaces and the file name.
