# Stream chunks with replay

Goal: read chunks from a snapshot in your own program, without restoring files.

`soho replay` runs as a helper process. You send it chunk coordinates, and it sends back each chunk as uncompressed NBT
(the binary format of Minecraft data). It is meant as a backend for a future Stage viewer adapter. It does not read
recorder events and does not render anything.

## Before you start

- You need a repository with a snapshot. `soho index` makes startup faster.
- Know the folder of the region files **inside the snapshot**, with `/` as separator. For a Minecraft 26.3 world folder
  this is for example `dimensions/minecraft/overworld/region`. If your input was a ZIP with a top folder, add it:
  `world/dimensions/minecraft/overworld/region`. Older worlds use `region`. Use `.` if the snapshot is a bare region
  folder.
- One process serves one snapshot and one folder. It holds the repository lock until its standard input closes, so no
  other command can use the repository meanwhile.

## Run the example client

[replay_client.py](../examples/replay_client.py) asks for a square of chunks and prints their sizes. The arguments are
the Soho executable, repository, snapshot ID, region folder, and optionally center chunk and radius.

```sh
python docs/examples/replay_client.py soho backups first dimensions/minecraft/overworld/region 0 0 1
```

```text
serving dimensions/minecraft/overworld/region/ with 256 MiB RAM cache
-1 -1 absent
-1 0 absent
-1 1 absent
0 -1 absent
0 0 8845
0 1 8844
1 -1 absent
1 0 8866
1 1 8805
{'bytes': 35360, 'cached': 35360, 'hits': 0, 'present': 4, 'us': 2178}
```

The first line comes from Soho on standard error.

## What you should see

One line per requested chunk with its NBT size or `absent`, then the statistics line, and exit code 0.

## Protocol

1. Start the process:

   ```text
   soho replay REPO ID REGION_DIR --cache-mib 256
   ```

2. Write one JSON object per line to its standard input, in UTF-8. Coordinates are absolute **chunk** coordinates and
   can be negative. One request holds up to 4096 of them.

   ```text
   {"chunks":[[0,0],[1,0]],"prefetch":true}
   {"chunks":[[0,0],[1,0]]}
   ```

3. Read the reply from standard output. For each coordinate, in request order: a little-endian u32 byte count, then
   that many bytes of NBT. A count of 0 means that the chunk is absent. With `"prefetch":true` these records are
   left out and the chunks are only loaded into the cache.
4. Every request ends with one JSON line:

   | Field | Meaning |
   |---|---|
   | `hits` | chunks answered from the cache |
   | `present` | chunks that exist |
   | `bytes` | NBT bytes of the present chunks |
   | `cached` | bytes in the cache now |
   | `us` | time for the request in microseconds |

5. Close standard input to end the process.

Read replies in order on a worker thread, ahead of the camera. If the stream ends early or the process exits with an
error, discard the partial reply. Messages arrive on standard error. Any error, including a malformed request, ends the
process.

## Cache and performance

- The cache holds decompressed NBT in memory, and drops the least recently used chunk first. The default is 512 MiB,
  `--cache-mib 0` keeps nothing. Absent chunks are not cached.
- The budget does not include work in progress, lookup tables, mapped pack pages, the operating system cache or your
  program's memory.
- A miss can still read from disk. A region file that Soho stored as a whole file (mode `whole`, or an unrecognised
  layout) is read completely for every miss.
- Chunk compression gzip, zlib and none is supported, including external `.mcc` files. Other types, such as LZ4, end
  the process with `unsupported Minecraft compression`.

`replay_bench.py` in the repository root measures a 33×33 chunk view and 64 steps forward and back. The arguments after
the region folder are cache sizes in MiB (default `0 32 256`). Times include the pipe and exclude rendering.

```sh
python replay_bench.py target/release/soho backups first dimensions/minecraft/overworld/region 0 32 256 512
```

It prints one JSON line per cache size and fails if the returned data differs between sizes.

Related: [replay command](../reference/commands.md#replay).
