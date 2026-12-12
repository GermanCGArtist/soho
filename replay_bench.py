"""Run a 33x33 chunk view, then 64 forward and 64 reverse entering strips."""
import json
from pathlib import Path
import statistics
import struct
import subprocess
import sys
import time
import hashlib

def request(proc, coords, prefetch=False):
    start=time.perf_counter()
    proc.stdin.write((json.dumps(dict(chunks=coords,prefetch=prefetch))+'\n').encode())
    proc.stdin.flush()
    payloads=[]
    if not prefetch:
        for _ in coords:
            size,=struct.unpack('<I',proc.stdout.read(4))
            payloads.append(proc.stdout.read(size))
    stats=json.loads(proc.stdout.readline())
    stats['ms']=1000*(time.perf_counter()-start)
    assert sum(map(len,payloads))==stats['bytes'] or prefetch
    return stats,payloads

def run(cmd,mib):
    proc=subprocess.Popen(cmd+['--cache-mib',str(mib)],stdin=subprocess.PIPE,stdout=subprocess.PIPE)
    square=[(x,z) for x in range(-16,17) for z in range(-16,17)]
    digest=hashlib.sha256()
    def read(coords):
        stats,blocks=request(proc,coords)
        assert stats['cached']<=mib*1048576
        for b in blocks:
            digest.update(len(b).to_bytes(4,'little'))
            digest.update(b)
        return stats
    try:
        initial=read(square)
        repeated=read(square)
        def strips(xs):
            rows=[read([(x,z) for z in range(-16,17)]) for x in xs]
            ms=sorted(r['ms'] for r in rows)
            return dict(median_ms=statistics.median(ms),p95_ms=ms[60],max_ms=max(ms),hits=sum(r['hits'] for r in rows),present=sum(r['present'] for r in rows))
        return dict(mib=mib,initial=initial,repeated=repeated,forward=strips(range(17,81)),reverse=strips(range(47,-17,-1)),sha256=digest.hexdigest())
    finally:
        proc.stdin.close()
        if proc.wait(): raise RuntimeError("replay failed")

if __name__=='__main__':
    exe,repo,snapshot,region=sys.argv[1:5]
    checks=set()
    for size in map(int,sys.argv[5:] or [0,32,256]):
        row=run([exe,'replay',repo,snapshot,region],size)
        print(json.dumps(row),flush=True)
        checks.add(row['sha256'])
    assert len(checks)==1
