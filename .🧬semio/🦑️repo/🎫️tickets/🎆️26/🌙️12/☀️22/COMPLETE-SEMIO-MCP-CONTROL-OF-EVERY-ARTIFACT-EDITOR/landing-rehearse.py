#!/usr/bin/env python3
"""🎭️ Builds the finished landing in .cache/live-tree/view, in place: python3 landing-rehearse.py [--check]. View becomes live of this moment, plus the publications of others that have not arrived here yet (10 minutes or older), plus our landing: written, merged, resolved by hand, one decision per group, plus files read from their origins (live-tree/rehearsal-extra.tsv: origin, path; for the folders of rehearsal-origins.tsv publications count at any age, and one newer than the reading wins). Only files whose bytes differ are written. Table live-tree/rehearsal.tsv: source, SHA-256, path, for every file that differs from live; the landing copies exactly these bytes. Lock files stay as live-next has them and are made again afterwards. A folder or file named in live-tree/rehearsal-fallback.tsv (prefix, reason) stands as live-next has it, because its authors have published only part of a change: those bytes are not for the landing. Never writes live or live-next."""
import pathlib, subprocess, sys
if "--check" not in sys.argv and subprocess.run([sys.executable, str(pathlib.Path(__file__).resolve().parents[0] / "view-may-write.py")]).returncode:
    sys.exit(1)
import collections, concurrent.futures as cf, ctypes, hashlib, os, pickle, sys, time
T = os.path.dirname(os.path.realpath(__file__)); G = T + '/🗑️generated/live-tree'; os.chdir('/Users/ueli/Documents/semio'); V = '.cache/live-tree/view'; N = '.cache/native-mcp/live-next'; check = '--check' in sys.argv; assert os.path.isdir(V)
SKIP = {'node_modules', 'target', '.cache', '.git', '.DS_Store', '🗑️generated'}; tsv = lambda f: [l.rstrip('\n').split('\t') for l in open(f, encoding='utf8') if l.strip()]; libc = ctypes.CDLL(None, use_errno=True)
def walk(root):
    out, folders = {}, [f'{root}/{t}' for t in ('✏️s', '🌎️hub', '🧰️framework', '.cargo')]
    while folders:
        for e in os.scandir(folders.pop()):
            if e.name in SKIP or e.is_symlink(): continue
            if e.is_dir(): folders.append(e.path)
            elif e.is_file(): s = e.stat(); out[e.path[len(root) + 1:]] = (s.st_size, s.st_mtime_ns)
    for e in os.scandir(root):
        if e.is_file(follow_symlinks=False) and e.stat().st_size < 50_000_000 and not e.name.startswith('.env') and e.name != '.DS_Store': s = e.stat(); out[e.name] = (s.st_size, s.st_mtime_ns)
    return out
with cf.ThreadPoolExecutor(2) as pool: live, view = pool.map(walk, ('.', V))
want = {p: ('live', p) for p in live}; E = pickle.load(open(G + '/journal.pickle', 'rb'))['entries']; ms = lambda h: int(h.split('-')[0]) / 1000; young, loose = [], []; planned = {r[4] for r in tsv(T + '/live-tree/landing-plan.tsv')}
origins = tuple(r[1] + '/' for r in tsv(T + '/live-tree/rehearsal-origins.tsv')) if os.path.exists(T + '/live-tree/rehearsal-origins.tsv') else ('\0',)
for r in tsv(G + '/stage-full.tsv'):
    p, d = r[7], r[4]; h = max((x[0] for x in E.get(p, []) if x[2] == d or r[0] == 'deleted'), default=None)
    if h and time.time() - ms(h) < 600 and not p.startswith(origins): young.append(p); continue
    if p not in planned and r[0] in ('merged', 'solved by hand'): want[p] = ('merged', f'{G}/stage/files/{p}'); continue
    if p not in planned and r[0] in ('CONFLICT', 'no base', 'UNPARSED', 'ours has it'): loose += r[0] != 'ours has it' and [p] or []; continue
    if r[0] == 'deleted': want.pop(p, None)
    elif os.path.isfile(f'/Volumes/semio-store/v1/blobs/{d[:2]}/{d}'): want[p] = ('others, not here yet', f'/Volumes/semio-store/v1/blobs/{d[:2]}/{d}')
for p, why in tsv(T + '/live-tree/landing-ours.tsv'): want[p] = ('ours: against a newer text', f'{N}/{p}')
groups = tsv(T + '/live-tree/landing-groups.tsv'); lost = []
for a, why, _, nxt, p in tsv(T + '/live-tree/landing-plan.tsv'):
    if p.startswith('🧰️framework/🛍️products/🦑️repo/'): continue
    ours = (f'ours: {a}', f'{N}/{p}')
    if a == 'write' or a == 'lock' and nxt != '-': want[p] = ours
    elif a == 'merge': want[p] = ('merged', f'{G}/stage/files/{p}')
    elif a == 'hand': want[p] = ('by hand', f'{G}/resolved/{p}')
    elif a == 'group' and next(g[1] for g in groups if g[0] in p) == 'ours': want[p] = ours
    if a in ('write', 'merge', 'hand', 'group') and not os.path.isfile(want[p][1]): lost.append(p)
if os.path.exists(T + '/live-tree/rehearsal-extra.tsv'):
    for o, p in tsv(T + '/live-tree/rehearsal-extra.tsv'):
        f = f'{G}/peer-read/{o}/{p}'; h = max(E.get(p, []), default=None)
        if h and ms(h[0]) > os.path.getmtime(f) and h[0].endswith('-' + o): print('published since it was read:', p); continue
        want[p] = (f'read from {o}', f)
spare = tsv(T + '/live-tree/rehearsal-fallback.tsv') if os.path.exists(T + '/live-tree/rehearsal-fallback.tsv') else []
if spare:
    heads = tuple(r[0] for r in spare); nxt = walk(N)
    for p in [p for p in want if p.startswith(heads)]: del want[p]
    for p in nxt:
        if p.startswith(heads): want[p] = ('EXCEPTION: live-next, change of others incomplete', f'{N}/{p}')
    lost = [p for p in lost if not p.startswith(heads)]
if lost: sys.exit(f'{len(lost)} files of the plan have no text, run landing-dry-run.sh and landing-resolve.py: {lost[:3]}')
data = lambda f: open(f, 'rb').read()
def differs(i):
    p, (kind, src) = i
    if p not in view: return p
    if kind == 'live' and view[p] == live[p]: return None
    if os.path.getsize(src) != view[p][0]: return p
    return p if data(src) != data(f'{V}/{p}') else None
with cf.ThreadPoolExecutor(6) as pool: change = [p for p in pool.map(differs, want.items()) if p]
gone = [p for p in view if p not in want]; print(len(want), 'files wanted,', len(change), 'to write,', len(gone), 'to remove,', len(young), 'publications left out as too young'); print('conflicts live-next still shares with live, live stays:', loose); print(collections.Counter(want[p][0] for p in want if want[p][0] != 'live'))
if check: sys.exit()
def put(p):
    src, dst = want[p][1], f'{V}/{p}'; os.makedirs(os.path.dirname(dst), exist_ok=True); new = dst + '.new'
    if os.path.exists(new): os.unlink(new)
    if src.startswith('/Volumes') or libc.clonefile(src.encode(), new.encode(), 0): open(new, 'wb').write(data(src))
    os.replace(new, dst)
with cf.ThreadPoolExecutor(6) as pool: list(pool.map(put, change))
for p in gone: os.unlink(f'{V}/{p}')
with open(T + '/live-tree/rehearsal.tsv', 'w', encoding='utf8') as o:
    for p, (kind, src) in sorted(want.items()):
        if kind != 'live': o.write(f'{kind}\t{hashlib.sha256(data(f"{V}/{p}")).hexdigest()}\t{p}\n')
print('view is up to date', time.strftime('%T'))
