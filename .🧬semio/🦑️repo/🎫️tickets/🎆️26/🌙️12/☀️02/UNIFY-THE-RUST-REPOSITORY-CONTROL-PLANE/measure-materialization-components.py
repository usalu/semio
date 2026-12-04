"""Measure independent lower-level costs on a retained source inventory."""
import base64, hashlib, json, os, sys, time
from pathlib import Path
inventory = json.loads(Path(sys.argv[1]).read_text())
root = Path(inventory['root'])
snapshot = Path(inventory['output'])
rows = inventory['files']
def measure(f):
    start = time.perf_counter(); result = f(); return round((time.perf_counter()-start)*1000, 1), result

def read():
    out = []
    for row in rows:
        path = root / row['path']
        fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW)
        try:
            before = os.fstat(fd)
            if before.st_nlink != 1: raise ValueError('link count')
            chunks = []
            while True:
                part = os.read(fd, 262144)
                if not part: break
                chunks.append(part)
            after = os.fstat(fd); named = os.lstat(path)
            if (before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns,before.st_ctime_ns) != (after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns,after.st_ctime_ns) or (before.st_dev,before.st_ino) != (named.st_dev,named.st_ino): raise ValueError('changed')
            out.append(b''.join(chunks))
        finally: os.close(fd)
    return out
read_ms, data = measure(read)
hash_ms, digests = measure(lambda: [hashlib.sha256(b).hexdigest() for b in data])
assert digests == [r['sha256'] for r in rows]
base64_ms, encoded = measure(lambda: [base64.b64encode(b) for b in data])
snapshot_read_ms, image = measure(snapshot.read_bytes)
snapshot_hash_ms, digest = measure(lambda: hashlib.sha256(image).hexdigest())
print(json.dumps({'files':len(rows),'sourceBytes':sum(map(len,data)),'snapshotBytes':len(image),'readAndIdentityMs':read_ms,'hashSourceMs':hash_ms,'base64Ms':base64_ms,'snapshotReadMs':snapshot_read_ms,'snapshotHashMs':snapshot_hash_ms,'snapshotSha256':digest}))
