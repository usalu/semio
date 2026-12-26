#!/usr/bin/env python3
"""⚖️ Lists where live differs from live-next, read only: python3 live-against-next.py > list.tsv. With the pure copy of live from 24 December 07:46 (.cache/live-tree/base) every file falls into one group:
ours (only live-next changed), live (only live changed since), both, gone from live, new in live; columns: group, time in live, path. Time and size decide first, content where they differ."""
import collections, concurrent.futures as cf, hashlib, os, sys, time
os.chdir('/Users/ueli/Documents/semio'); NEXT, BASE = '.cache/native-mcp/live-next', '.cache/live-tree/base'; SKIP = {'node_modules', 'target', '.cache', '.git', '.DS_Store', '🗑️generated'}
TOPS = ('✏️s', '🌎️hub', '🧰️framework', '.cargo'); FILES = ('Cargo.toml', 'Cargo.lock', 'package.json', '📋️build-owners.json')
def walk(root):
    out, folders = {}, [f'{root}/{t}' for t in TOPS]
    while folders:
        for e in os.scandir(folders.pop()):
            if e.name in SKIP or e.is_symlink(): continue
            if e.is_dir(): folders.append(e.path)
            else: s = e.stat(); out[e.path[len(root) + 1:]] = (s.st_size, s.st_mtime_ns)
    for f in FILES:
        if os.path.exists(f'{root}/{f}'): s = os.stat(f'{root}/{f}'); out[f] = (s.st_size, s.st_mtime_ns)
    return out
live, nxt, base = walk('.'), walk(NEXT), walk(BASE); digest = lambda p: hashlib.sha256(open(p, 'rb').read()).hexdigest() if os.path.isfile(p) else None
def judge(p):
    l, n, b = live.get(p), nxt.get(p), base.get(p)
    if l and l == b and (not n or n == b): return None
    if l and l == b and n and n[0] == b[0] and digest(f'{NEXT}/{p}') == digest(p): return None
    dl, dn, db = digest(p), digest(f'{NEXT}/{p}'), digest(f'{BASE}/{p}')
    if dl == dn: return None
    group = 'gone from live' if dl is None else 'new in live' if dn is None and db is None else 'ours' if dl == db else 'live' if dn == db else 'both'
    return group, time.strftime('%d %H:%M', time.localtime(l[1] / 1e9)) if l else '-', p, dl or '-', dn or '-', db or '-'
with cf.ThreadPoolExecutor(6) as pool: rows = [r for r in pool.map(judge, sorted(live.keys() | nxt.keys() | base.keys())) if r]
for r in rows: print(*r, sep='\t')
print(dict(collections.Counter(r[0] for r in rows)), file=sys.stderr)
