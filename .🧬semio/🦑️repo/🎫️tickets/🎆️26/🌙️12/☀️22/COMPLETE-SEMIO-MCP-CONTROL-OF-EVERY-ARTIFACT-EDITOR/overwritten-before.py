#!/usr/bin/env python3
"""🕰️ Finds our unpublished edits that a published version replaced before live-next was cloned: python3 overwritten-before.py. The frozen copy (.cache/native-mcp/src, compiled on 22 and 23 December) holds the text; a file counts when that text is in no publication, live-next holds another one, and lines we had added are gone.
Merges both over the publication nearest to ours, outside every tree: 🗑️generated/live-tree/overwritten/files or conflicts, table live-tree/overwritten.tsv: state, our added lines, of them lost, origin of the text in live-next, path."""
import collections, concurrent.futures as cf, hashlib, os, pickle, shutil, subprocess, tempfile
T = os.path.dirname(os.path.realpath(__file__)); G = T + '/🗑️generated/live-tree'; os.chdir('/Users/ueli/Documents/semio'); O, N = '.cache/native-mcp/src/', '.cache/native-mcp/live-next/'; OUT = G + '/overwritten'
E = pickle.load(open(G + '/journal.pickle', 'rb'))['entries']; sha = lambda d: hashlib.sha256(d).hexdigest(); lines = lambda t: collections.Counter(l.strip() for l in t.split(b'\n') if len(l.strip()) > 10)
def read(p):
    try: return open(p, 'rb').read()
    except OSError: return None
def judge(p):
    ours, nxt = read(O + p), read(N + p)
    if ours is None or nxt is None or ours == nxt: return None
    v = E.get(p, []); known = {s for _, _, s, _ in v} | {b for _, _, _, b in v if b}; o, n = sha(ours), sha(nxt)
    if o in known: return None
    bases = [d for d in (read(f'/Volumes/semio-store/v1/blobs/{k[:2]}/{k}') for k in known - {n}) if d is not None]; c = subprocess.run(['git', 'show', f'HEAD:{p}'], capture_output=True)
    if c.returncode == 0: bases.append(c.stdout)
    if not bases: return None
    base = min(bases, key=lambda b: sum(((lines(b) - lines(ours)) + (lines(ours) - lines(b))).values())); added = lines(ours) - lines(base); lost = added - lines(nxt)
    if not lost: return None
    who = next((h.split('-', 2)[2] for h, _, s, _ in sorted(v, reverse=True) if s == n), 'edited here')
    with tempfile.TemporaryDirectory() as t:
        for name, b in (('ours', ours), ('base', base), ('next', nxt)): open(f'{t}/{name}', 'wb').write(b)
        r = subprocess.run(['git', 'merge-file', '-p', '--diff3', '-L', 'frozen', '-L', 'base', '-L', 'live-next', f'{t}/ours', f'{t}/base', f'{t}/next'], capture_output=True)
    state = 'conflict' if r.returncode else 'merges'; f = f"{OUT}/{'conflicts' if r.returncode else 'files'}/{p}"; os.makedirs(os.path.dirname(f), exist_ok=True); open(f, 'wb').write(r.stdout)
    return state, sum(added.values()), sum(lost.values()), who, p
if os.path.isdir(OUT): shutil.rmtree(OUT)
paths = [p for p in E if p.startswith(('🧰️framework/', '✏️s/', '🌎️hub/')) and p.endswith(('.rs', '.toml', '.ts', '.tsx', '.json', '.sql', '.wit')) and '🦑️repo' not in p]
with cf.ThreadPoolExecutor(6) as pool: rows = sorted(filter(None, pool.map(judge, paths)), key=lambda r: -r[2])
open(T + '/live-tree/overwritten.tsv', 'w', encoding='utf8').writelines('\t'.join(map(str, r)) + '\n' for r in rows); print(len(paths), 'looked at', dict(collections.Counter((r[0], r[3]) for r in rows)))
