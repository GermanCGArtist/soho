"""Read a square of chunks from a snapshot through `soho replay`.

Usage: python replay_client.py SOHO REPO ID REGION_DIR [CHUNK_X CHUNK_Z RADIUS]

Prints the size of the uncompressed NBT of each chunk. Standard library only.
"""
import json
import struct
import subprocess
import sys


def read_exact(stream, size):
    data = stream.read(size)
    if len(data) != size:
        raise RuntimeError("soho replay ended early, discard this reply")
    return data


def request(process, chunks):
    """Ask for chunks. Return (payloads, statistics). An empty payload means absent."""
    line = json.dumps({"chunks": chunks}) + "\n"
    process.stdin.write(line.encode("utf-8"))
    process.stdin.flush()
    payloads = []
    for _ in chunks:
        (size,) = struct.unpack("<I", read_exact(process.stdout, 4))
        payloads.append(read_exact(process.stdout, size))
    statistics = process.stdout.readline()
    if not statistics:
        raise RuntimeError("soho replay ended early, discard this reply")
    return payloads, json.loads(statistics)


def main():
    if len(sys.argv) not in (5, 8):
        sys.exit(__doc__)
    soho, repo, snapshot, region_dir = sys.argv[1:5]
    cx, cz, radius = map(int, sys.argv[5:] or (0, 0, 1))
    chunks = [
        (x, z)
        for x in range(cx - radius, cx + radius + 1)
        for z in range(cz - radius, cz + radius + 1)
    ]
    if len(chunks) > 4096:
        sys.exit("one request holds at most 4096 chunks, use a smaller radius")

    process = subprocess.Popen(
        [soho, "replay", repo, snapshot, region_dir, "--cache-mib", "256"],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
    )
    try:
        payloads, statistics = request(process, chunks)
        for (x, z), nbt in zip(chunks, payloads):
            print(x, z, len(nbt) if nbt else "absent")
        print(statistics)
    finally:
        process.stdin.close()
        if process.wait() != 0:
            sys.exit("soho replay failed, see its message above")


if __name__ == "__main__":
    main()
