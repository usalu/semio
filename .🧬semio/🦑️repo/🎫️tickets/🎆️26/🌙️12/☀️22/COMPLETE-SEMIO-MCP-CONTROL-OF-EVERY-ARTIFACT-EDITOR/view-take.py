#!/usr/bin/env python3
"""🧺️ Brings single folders of the finished view up to date, the rest stays: python3 view-take.py [--check] <folder or =file>…. Newest publications (journal-index.py first) and the authors' unpublished texts of rehearsal-extra.tsv (origin-group.py first) replace what the view holds of others; where the view holds a merge or our text, a publication younger than the last dry run is merged in against the one before it. `=file` takes the published text as it is. What does not merge is only named (exit 1). Writes the view and rehearsal.tsv."""
import pathlib, subprocess, sys
if "--check" not in sys.argv and subprocess.run([sys.executable, str(pathlib.Path(__file__).resolve().parents[0] / "view-may-write.py")]).returncode:
    sys.exit(1)
import hashlib, os, pickle, subprocess, sys, time
T = os.path.dirname(os.path.realpath(__file__)); G = T + '/🗑️generated/live-tree'; os.chdir('/Users/ueli/Documents/semio'); V, N = '.cache/live-tree/view/', '.cache/native-mcp/live-next/'; check = '--check' in sys.argv; args = [a for a in sys.argv[1:] if a != '--check']
E = pickle.load(open(G + '/journal.pickle', 'rb'))['entries']; since = os.path.getmtime(G + '/index.log'); ms = lambda h: int(h.split('-')[0]) / 1000; blob = lambda d: f'/Volumes/semio-store/v1/blobs/{d[:2]}/{d}'; sha = lambda f: hashlib.sha256(open(f, 'rb').read()).hexdigest() if os.path.isfile(f) else None; tsv = lambda f: [l.rstrip('\n').split('\t') for l in open(f, encoding='utf8') if l.strip()]
table = {r[2]: r for r in tsv(T + '/live-tree/rehearsal.tsv')}; extra = {p: o for o, p in tsv(T + '/live-tree/rehearsal-extra.tsv')}; whole = {a[1:] for a in args if a[0] == '='}; heads = tuple(a.rstrip('/') + '/' for a in args if a[0] != '='); bad = n = 0
def put(p, text, kind):
    global n
    n += 1; print(kind, p[-140:])
    if check: return
    os.makedirs(os.path.dirname(V + p), exist_ok=True); open(V + p + '.new', 'wb').write(text); os.replace(V + p + '.new', V + p); table[p] = [kind, '-', p]
for p in sorted({p for p in set(E) | set(extra) if p in whole or p.startswith(heads or ('\0',))}):
    if p.endswith('Cargo.lock'): continue
    v = sorted(E.get(p, [])); h = v[-1] if v else None; mine = table.get(p, ['live'])[0].startswith(('ours', 'by hand', 'merged')); f = f'{G}/peer-read/{extra[p]}/{p}' if p in extra else None
    if p in whole: put(p, open(blob(h[2]), 'rb').read(), 'others, not here yet'); continue
    if f and h and ms(h[0]) > os.path.getmtime(f) and h[0].endswith('-' + extra[p]): f = None
    new = f or (blob(h[2]) if h and h[1] == 'put' else None)
    if not new:
        if h and h[1] != 'put' and os.path.isfile(V + p) and not mine: print('deleted by its author', p[-140:]); n += 1; check or (os.unlink(V + p), table.pop(p, None))
        continue
    if not os.path.isfile(new): bad += 1; print('TEXT NOT HERE YET', p); continue
    if (sha(f) if f else h[2]) == sha(V + p): continue
    if not mine: put(p, open(new, 'rb').read(), f'read from {extra[p]}' if f else 'others, not here yet'); continue
    if not f and ms(h[0]) < since: continue
    old = [x for x in v if ms(x[0]) < since and x[1] == 'put']; base = blob(old[-1][2]) if old else '.cache/live-tree/base/' + p
    r = subprocess.run(['git', 'merge-file', '-p', '--diff3', V + p, base, new], capture_output=True)
    if r.returncode: bad += 1; print('BOTH CHANGED', r.returncode, p); continue
    if r.stdout != open(V + p, 'rb').read(): put(p, r.stdout, 'merged')
if not check: open(T + '/live-tree/rehearsal.tsv', 'w', encoding='utf8').write(''.join('\t'.join(table[p]) + '\n' for p in sorted(table)))
print(n, 'files,', bad, 'open'); sys.exit(bool(bad))
