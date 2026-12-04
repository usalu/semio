import concurrent.futures
import hashlib
import json
import os
import sys
import time
from pathlib import Path

store, rounds = sys.argv[1:]
origins = Path(store) / "v1" / "origins"
paths = []
for origin in sorted(origins.iterdir()):
    if origin.is_symlink() or not origin.is_dir():
        continue
    tails = sorted((origin / "segments").glob("????????????.jsonl"))[-1:]
    for path in tails:
        if path.is_file() and not path.is_symlink():
            size = min(path.stat().st_size, 4194304)
            if size > 0:
                paths.append((path, size))
assert len(paths) <= 64

def observe(entry, aperture):
    path, size = entry
    fd = os.open(path, os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0))
    remaining, calls = size, 0
    digest = hashlib.sha256()
    try:
        while remaining:
            data = os.read(fd, min(aperture, remaining))
            calls += 1
            if not data:
                break
            remaining -= len(data)
            digest.update(data)
    finally:
        os.close(fd)
    return size-remaining, calls, digest.digest()

print(json.dumps({"tails": len(paths), "bytes": sum(size for _, size in paths)}), flush=True)
with concurrent.futures.ThreadPoolExecutor(4) as pool:
    for round_number in range(int(rounds)):
        observations = []
        apertures = (8192, 65536, 131072)
        for aperture in (apertures if round_number % 2 == 0 else apertures[::-1]):
            start = time.monotonic()
            rows = list(pool.map(lambda row: observe(row, aperture), paths))
            duration = round((time.monotonic()-start)*1000, 1)
            digest = hashlib.sha256(b"".join(row[2] for row in rows)).hexdigest()
            observations.append(digest)
            print(json.dumps({"aperture": aperture, "ms": duration, "bytes": sum(row[0] for row in rows), "readCalls": sum(row[1] for row in rows), "digest": digest}), flush=True)
        print(json.dumps({"round": round_number, "sameBytes": len(set(observations)) == 1}), flush=True)
