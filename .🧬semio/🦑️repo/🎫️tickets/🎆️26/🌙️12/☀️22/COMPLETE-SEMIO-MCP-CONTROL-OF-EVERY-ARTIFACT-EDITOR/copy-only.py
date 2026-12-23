#!/usr/bin/env python3
"""🪞️ Classifies every file that differs between the build copy and the live tree by the journal: python3 copy-only.py; writes 🗑️generated/live-tree/copy-diff.tsv (class, time of the copy, time of live, path)."""
import collections, concurrent.futures as cf, hashlib, os, pickle, time
os.chdir('/Users/ueli/Documents/semio'); COPY = '.cache/native-mcp/src'
G = os.path.dirname(os.path.abspath(__file__)) + '/🗑️generated/live-tree'
entries = pickle.load(open(f'{G}/journal.pickle', 'rb'))['entries']
SKIP = {'node_modules', 'target', '.cache', '.git', '🤖️generated', '🗑️generated'}
def compare(root):
    out = []
    for folder, names, files in os.walk(f'{COPY}/{root}'):
        names[:] = [n for n in names if n not in SKIP]
        for f in files:
            c = f'{folder}/{f}'; p = c[len(COPY) + 1:]
            if os.path.islink(c) or f in ('Cargo.lock', '.DS_Store'): continue
            try: mine = open(c, 'rb').read()
            except OSError: continue
            live = open(p, 'rb').read() if os.path.isfile(p) else None
            if live == mine: continue
            known = {s for _, _, s, b in entries.get(p, ()) for s in (s, b)}; a = hashlib.sha256(mine).hexdigest(); b = hashlib.sha256(live).hexdigest() if live is not None else None
            head = max(entries.get(p, [('', '', None, None)]))
            state = ('live-absent' if live is None else 'live-head' if b == head[2] else 'live-older' if b in known else 'live-own') + '/' + ('copy-published' if a in known else 'copy-only')
            out.append((state, os.path.getmtime(c), os.path.getmtime(p) if live is not None else 0, p))
    return out
roots = [f'🧰️framework/{d}' for d in os.listdir(f'{COPY}/🧰️framework') if d != '🛍️products'] + [f'🧰️framework/🛍️products/💻️os/🔨️modules/{d}' for d in os.listdir(f'{COPY}/🧰️framework/🛍️products/💻️os/🔨️modules')] + ['🌎️hub'] + [f'✏️s/🔌️plugins/{d}' for d in os.listdir(f'{COPY}/✏️s/🔌️plugins')]
with cf.ThreadPoolExecutor(8) as pool: rows = sorted(r for part in pool.map(compare, roots) for r in part)
stamp = lambda t: time.strftime('%d %H:%M', time.localtime(t))
open(f'{G}/copy-diff.tsv', 'w').writelines(f'{s}\t{stamp(a)}\t{stamp(b) if b else "-"}\t{p}\n' for s, a, b, p in rows)
count = collections.Counter(r[0] for r in rows); print(dict(count))
