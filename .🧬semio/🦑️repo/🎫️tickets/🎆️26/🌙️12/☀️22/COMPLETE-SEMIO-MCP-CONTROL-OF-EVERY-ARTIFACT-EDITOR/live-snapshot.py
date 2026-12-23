#!/usr/bin/env python3
"""📸️ Keeps .cache/live-tree/src as a link-free clone of what a Cargo build needs from live (APFS clones, only changed files are touched): python3 live-snapshot.py [other tree, folder for its clone below the repository]. The carried-source route refuses links, and one check must not see files change under it."""
import concurrent.futures as cf, ctypes, os, sys, time
ROOT = '/Users/ueli/Documents/semio'; os.chdir(sys.argv[1] if len(sys.argv) > 1 else ROOT); OUT = os.path.join(ROOT, sys.argv[2]) if len(sys.argv) > 2 else '.cache/live-tree/src'; began = time.time()
FOLDERS = ['✏️s', '🌎️hub', '🧰️framework', '.cargo']
FILES = [e.name for e in os.scandir('.') if e.is_file(follow_symlinks=False) and e.stat().st_size < 50_000_000 and not e.name.startswith('.env') and e.name != '.DS_Store']
SKIP = {'node_modules', 'target', '.cache', '.git', '.DS_Store', '🗑️generated'}
libc = ctypes.CDLL(None, use_errno=True)
def walk(root):
    """🌲️ Every regular file below a folder with its size and time; links and build folders are left out."""
    found, folders = {}, [root]
    while folders:
        folder = folders.pop()
        try: entries = list(os.scandir(folder))
        except FileNotFoundError: continue
        for e in entries:
            if e.name in SKIP or e.is_symlink(): continue
            if e.is_dir(): folders.append(e.path)
            elif e.is_file():
                try: s = e.stat()
                except FileNotFoundError: continue
                found[e.path] = (s.st_size, s.st_mtime_ns)
    return found
live, held = {}, {}
with cf.ThreadPoolExecutor(6) as pool:
    for part in pool.map(walk, FOLDERS): live.update(part)
    for f in FILES:
        if os.path.isfile(f) and not os.path.islink(f): s = os.stat(f); live[f] = (s.st_size, s.st_mtime_ns)
    if os.path.isdir(OUT): held = {p[len(OUT) + 1:]: v for p, v in walk(OUT).items()}
    changed = [p for p, v in live.items() if held.get(p) != v]; gone = [p for p in held if p not in live]
    for d in {os.path.dirname(f'{OUT}/{p}') for p in changed}: os.makedirs(d, exist_ok=True)
    def clone(p):
        target = f'{OUT}/{p}'; fresh = target + '.new'
        if libc.clonefile(p.encode(), fresh.encode(), 0): return p, os.strerror(ctypes.get_errno())
        os.replace(fresh, target)
    failed = [r for r in pool.map(clone, changed) if r]
for p in gone: os.unlink(f'{OUT}/{p}')
print(len(live), 'files,', len(changed), 'cloned,', len(gone), 'removed,', len(failed), 'failed', failed[:3], f'{time.time() - began:.0f}s')
sys.exit(bool(failed))
