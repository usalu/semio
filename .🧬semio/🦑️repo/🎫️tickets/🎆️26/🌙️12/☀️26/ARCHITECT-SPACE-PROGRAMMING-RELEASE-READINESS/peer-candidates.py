"""Narrow a file list to those whose size or time differs from a peer's listing, before any content is read."""
import json, os, subprocess, sys, unicodedata
from concurrent.futures import ThreadPoolExecutor
ROOT = os.path.expanduser('~/Documents/semio'); nfc = lambda text: unicodedata.normalize('NFC', text)
paths = [line for line in open(sys.argv[1]).read().splitlines() if line]; origin = sys.argv[3]
dirs = sorted({os.path.dirname(path) for path in paths if os.path.dirname(path)}); rows = {}; skipped = 0
def listing(chunk):
    out = {}; rest = chunk
    while rest:
        run = subprocess.run(['repo', 'fleet', 'mesh', 'call', origin, 'listing', '--input=' + json.dumps({'dirs': rest}, ensure_ascii=False), '--json'], cwd=ROOT, capture_output=True, text=True, env={**os.environ, 'SEMIO_LANGUAGE': 'en'})
        if run.returncode: return out, len(rest), run.stdout[:300] + run.stderr[-200:]
        result = json.loads(run.stdout)['result']
        for row in result['rows']:
            for name, kind, size, mtime in row.get('entries') or []:
                if kind == 'f': out[nfc(row['dir'] + '/' + name)] = (size, mtime)
        following = result.get('rest') or []
        if len(following) >= len(rest): return out, len(following), 'no progress'
        rest = following
    return out, 0, ''
size = int(sys.argv[4]) if len(sys.argv) > 4 else 400
with ThreadPoolExecutor(4) as pool:
    for out, left, why in pool.map(listing, [dirs[i:i + size] for i in range(0, len(dirs), size)]):
        rows.update(out); skipped += left
        if why: print('!', left, 'directories not listed:', why, file=sys.stderr)
result = []
for path in paths:
    remote = rows.get(nfc(path)); full = os.path.join(ROOT, path)
    if remote is None: continue
    if not os.path.isfile(full) or os.stat(full).st_size != remote[0] or remote[1] - os.stat(full).st_mtime * 1000 > 2000: result.append(path)
open(sys.argv[2], 'w').write('\n'.join(result) + '\n')
print(len(rows), 'remote files,', len(result), 'candidates,', skipped, 'directories not listed')
