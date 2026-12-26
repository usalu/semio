#!/usr/bin/env python3
"""🔍️ Compares two trees made by live-snapshot.py by content: python3 next-diff.py <old> <new> > list.tsv (state, both times, path)."""
import concurrent.futures as cf, filecmp, os, sys
A, B = (s.rstrip('/') for s in sys.argv[1:3]); SKIP = {'node_modules', 'target', '.cache', '.git', '.DS_Store', '🗑️generated'}
def walk(root):
    found, folders = {}, [root]
    while folders:
        for e in os.scandir(folders.pop()):
            if e.name in SKIP or e.is_symlink(): continue
            if e.is_dir(): folders.append(e.path)
            else: s = e.stat(); found[e.path[len(root) + 1:]] = (s.st_size, s.st_mtime_ns)
    return found
a, b = walk(A), walk(B)
def state(p):
    if p not in a: return 'only-new'
    if p not in b: return 'only-old'
    if a[p] == b[p] or a[p][0] == b[p][0] and filecmp.cmp(f'{A}/{p}', f'{B}/{p}', shallow=False): return None
    return 'differs'
paths = sorted(a.keys() | b.keys())
with cf.ThreadPoolExecutor(6) as pool:
    for p, s in zip(paths, pool.map(state, paths)):
        if s: print(s, *(round(t[p][1] / 1e9) if p in t else 0 for t in (a, b)), p, sep='\t')
