# Repository format v1

All digests are BLAKE3 (32 bytes).

## Layout

```text
REPO/
  SOHO                      marker, the ASCII character 1
  <hash>/                   one folder per snapshot, named by the hex digest of its manifest
    manifest                the manifest
    mirror                  identical copy
    0.pack ... 7.pack       data
    8.pack                  parity
  <hash>.soho-idx1          optional lookup table, written by `soho index`
  restore.soho-map1         optional combined table, written by `soho index`
  pending/                  a backup that has not finished
```

Interrupted work can leave `rebuild.tmp/` (from `measure`), `recovery` in a snapshot folder (from `repair`), and files
ending in `.tmp` or `.idx-tmp-<number>` (from `index`).

Every other folder in `REPO` is treated as a snapshot folder. Published snapshot folders are never changed by later
backups, and there is no pruning.

## Manifest

Zstandard-compressed [bincode 1](https://docs.rs/bincode/1) data with this structure (`src/main.rs`):

| Structure | Fields |
|---|---|
| `Snap` | `id` string, `files` list of `Entry`, `new` list of (digest, `Loc`), `checks` list of (length u64, digest) for the nine packs |
| `Entry` | `name` string, `digest`, `size` u64, `raw` optional digest, `crc` u32, `parts` list of digests |
| `Loc` | `shard` u8, `off` u64, `len` u32, `orig` u32 |

`name` uses `/`; a folder ends in `/`. `digest` is over the file content. `parts` lists the pieces whose
concatenation is the file. `raw` and `crc` describe the ZIP entry it came from. `new` holds only the pieces this
snapshot added; a part can be located in any snapshot folder.

A piece is stored as a Zstandard frame when `len` is smaller than `orig`, otherwise as plain bytes. Pieces of 32 bytes
or less, and everything in mode `chunk`, are plain.

## Pieces

A file whose name ends in `.mca` (in modes `zstd` and `chunk`) is split, if its layout is valid, into:

1. the 8192-byte header,
2. each chunk record (length field plus data),
3. every gap and sector padding between and after them,

in physical order, so that the file is reproduced exactly. A layout is valid when the size is a multiple of 4096 and
at least 8192, records lie after the header inside the file and their sectors, lengths are not zero, and records do not
overlap. Everything else is one piece.

The new pieces of one file go to the shortest of the eight data packs. New chunk records are written in Morton order of
their position, so that neighbours are close together on disk.

## Parity

`8.pack` is the byte-wise XOR of the eight data packs, each padded with zeros to the longest. Its size is about one
eighth of the data when the packs are balanced. Small or uneven snapshots cost more.

## Publishing

A backup writes into `pending`, syncs the files, reads the packs and manifests back to check them, and then renames
`pending` to its final name.

## Lookup tables

They can be deleted at any time and are never the source of file names or hashes: the requested snapshot always comes
from its checked manifest.

- `<hash>.soho-idx1`: bincode (snapshot ID, list of (digest, `Loc`)), followed by the digest of the folder name plus
  that data.
- `restore.soho-map1`: bincode (list of (folder name, ID), slot count), then the slots as little-endian u32, then rows
  of 53 bytes (digest, snapshot folder number u32, `shard`, `off`, `len`, `orig`, little-endian), then the digest of
  everything before it. A slot holds a row number starting at 1, 0 is empty. A piece starts at the slot given by the
  first four bytes of its digest modulo the slot count, and probes forward.
