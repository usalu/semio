"""Measure identical physical reads through two real repository executables."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import time

root = Path.cwd()
domain = next(root.glob('🧰*/*products/*repo/*modules/*library/*build'))
paths = []
for current, folders, files in os.walk(domain):
    folders[:] = sorted(f for f in folders if f not in ('target', 'node_modules') and not f.startswith('.'))
    for name in sorted(files):
        path = Path(current) / name
        if path.suffix not in ('.json', '.ts', '.rs', '.mjs') or path.is_symlink() or path.stat().st_size>65536: continue
        if len(str(path).encode('utf-16-le'))//2<=256: paths.append(path.relative_to(root).as_posix())
        if len(paths)>=1024: break
    if len(paths)>=1024: break
assert len(paths)==1024
expected=[hashlib.sha256((root/p).read_bytes()).hexdigest() for p in paths]
body=json.dumps({'version':1,'paths':paths},ensure_ascii=False).encode()
for selection in (0,1,1,0,0,1):
    start=time.monotonic()
    run=subprocess.run([sys.argv[1+selection],'--inventory-source-digests-v1'],input=body,capture_output=True,check=True)
    elapsed=1000*(time.monotonic()-start)
    digests=json.loads(run.stdout)['digests']
    assert digests==expected
    print(json.dumps({'candidate':selection,'paths':len(paths),'ms':round(elapsed,2)}),flush=True)
