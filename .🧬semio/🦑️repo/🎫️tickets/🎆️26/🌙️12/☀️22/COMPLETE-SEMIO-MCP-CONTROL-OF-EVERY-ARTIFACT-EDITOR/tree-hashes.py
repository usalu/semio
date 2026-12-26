#!/usr/bin/env python3
"""#️⃣ Writes the SHA-256 of every source file of a tree, one line each: python3 tree-hashes.py <tree> > list.sha; two such lists tell two states apart. Links and build folders are left out."""
import concurrent.futures as cf, hashlib, os, sys
root = sys.argv[1].rstrip('/'); SKIP = {'node_modules', 'target', '.cache', '.git', '.DS_Store', '🗑️generated'}; found, folders = [], [f'{root}/{t}' for t in ('✏️s', '🌎️hub', '🧰️framework', '.cargo')]
while folders:
    for e in os.scandir(folders.pop()):
        if e.name in SKIP or e.is_symlink(): continue
        (folders if e.is_dir() else found).append(e.path)
found += [e.path for e in os.scandir(root) if e.is_file(follow_symlinks=False)]
with cf.ThreadPoolExecutor(6) as pool:
    for p, d in zip(sorted(found), pool.map(lambda p: hashlib.sha256(open(p, 'rb').read()).hexdigest(), sorted(found))): print(d, p[len(root) + 1:], sep='  ')
