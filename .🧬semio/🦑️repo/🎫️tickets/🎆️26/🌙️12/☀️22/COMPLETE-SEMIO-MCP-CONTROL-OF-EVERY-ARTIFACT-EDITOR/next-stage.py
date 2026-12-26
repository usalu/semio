#!/usr/bin/env python3
"""🎭️ Prepares the newer files of others for live-next in a staging folder and writes nothing else: python3 next-stage.py. Reads the journal and live-next, not live: this Mac put old text into live at 10:07 on 24 December and published some of it at 10:10, so its own publications since 10:00 are left out. A publication that was placed before and corrected since is not offered again (stage-placed-*.tsv). Publications before 22 December 14:55, the state the compiling build copy was made of, are no new work. A file counts when another machine published something younger than the text of live-next (for a text that was never published: younger than its file).
A file whose text in live-next is an ancestor of the newer one is taken as it is; otherwise both changed and a three-way merge runs, with the ancestor of theirs that is nearest to ours as base. Results in 🗑️generated/live-tree/stage/files, conflicts with marks in stage/conflicts; groups of next-held-groups.tsv are left out because they are published only in part; table live-tree/stage.tsv: state, conflicts, lines of ours beyond the base, origin, hash of theirs, hash of live-next, base, path."""
import collections, concurrent.futures as cf, hashlib, json, os, pickle, re, shutil, subprocess, tempfile
T = os.path.dirname(os.path.realpath(__file__)); G = T + '/🗑️generated/live-tree'; os.chdir('/Users/ueli/Documents/semio'); N = '.cache/native-mcp/live-next/'; OUT = G + '/stage'
RUSTC = os.path.expanduser('~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'); entries = pickle.load(open(G + '/journal.pickle', 'rb'))['entries']
sha = lambda d: hashlib.sha256(d).hexdigest()
def read(p):
    try: return open(p, 'rb').read()
    except OSError: return None
def blob(d):
    data = read(f'/Volumes/semio-store/v1/blobs/{d[:2]}/{d}') if d else None; return data if data is not None and sha(data) == d else None
def far(a, b): a, b = collections.Counter(a.split(b'\n')), collections.Counter(b.split(b'\n')); return sum(((a - b) + (b - a)).values())
def put(kind, p, d): f = f'{OUT}/{kind}/{p}'; os.makedirs(os.path.dirname(f), exist_ok=True); open(f, 'wb').write(d)
TAKEN = {(r[7], r[4]) for f in sorted(os.listdir(T + '/live-tree')) if f.startswith('stage-placed-') for r in (l.rstrip('\n').split('\t') for l in open(f'{T}/live-tree/{f}', encoding='utf8')) if r[0] not in ('held', 'no base')}
SOLVED = {(c['path'], c['theirs'], c['ours']): c['file'] for c in json.load(open(T + '/next-resolved/resolved.json', encoding='utf8'))}
SINCE = 1797947700000; OWN = 1798102800000; ms = lambda h: int(h.split('-')[0]); origin = lambda h: h.split('-', 2)[2]
def younger(p):
    """📬️ The newest publication of another machine, when it is younger than the text of live-next."""
    v = sorted(x for x in entries[p] if not (origin(x[0]) == 'g1-m14' and ms(x[0]) >= OWN)); ours = read(N + p); dn = sha(ours) if ours is not None else None
    if not v or v[-1][2] == dn and v[-1][1] == 'put': return None
    if ms(v[-1][0]) < SINCE: return None
    if (p, v[-1][2]) in TAKEN: return None
    h, op, d, _ = v[-1]; mine = [x[0] for x in v if x[2] == dn]
    if ours is None: return (h, op, d) if op == 'put' and ms(h) > BASE else None
    if mine: return (h, op, d) if h > max(mine) else None
    return (h, op, d) if ms(h) > min(os.stat(N + p).st_mtime, os.stat(B + p).st_mtime if os.path.exists(B + p) else 1e12) * 1000 else None
HELD = tuple(l.split('\t')[0] for l in open(T + '/next-held-groups.tsv', encoding='utf8') if l.strip()); B = '.cache/live-tree/base/'; BASE = 1798094000000
def stage(row):
    p, (h, op, dl) = row; who = origin(h); ours = read(N + p); dn = sha(ours) if ours is not None else '-'
    if p.startswith(HELD): return 'held', 0, 0, who, dl or '-', dn, '-', p
    if op != 'put': return 'deleted', 0, 0, who, '-', dn, '-', p
    theirs = blob(dl)
    if theirs is None: return 'no blob', 0, 0, who, dl, dn, '-', p
    if ours is None: put('files', p, theirs); return 'new', 0, 0, who, dl, dn, '-', p
    if dl == dn: return 'equal meanwhile', 0, 0, who, dl, dn, '-', p
    v = entries.get(p, []); line, todo = set(), [dl]
    while todo: d = todo.pop(); todo += [b for _, _, s, b in v if s == d and b and b not in line and b != dl]; line.add(d)
    if dn in line: put('files', p, theirs); return 'theirs', 0, 0, who, dl, dn, dn, p
    found = [(d, b) for d in line - {dl} for b in [blob(d)] if b is not None]; c = subprocess.run(['git', 'show', f'HEAD:{p}'], capture_output=True)
    if c.returncode == 0 and c.stdout != theirs: found.append((sha(c.stdout), c.stdout))
    if not found: return 'no base', 0, 0, who, dl, dn, '-', p
    d, base = min(found, key=lambda t: far(t[1], ours)); added = far(base, ours)
    with tempfile.TemporaryDirectory() as t:
        for n, b in (('ours', ours), ('base', base), ('theirs', theirs)): open(f'{t}/{n}', 'wb').write(b)
        r = subprocess.run(['git', 'merge-file', '-p', '--diff3', '-L', 'live-next', '-L', 'base', '-L', 'theirs', f'{t}/ours', f'{t}/base', f'{t}/theirs'], capture_output=True)
        if r.returncode and (p, dl, dn) in SOLVED: put('files', p, read(f'{T}/next-resolved/' + SOLVED[p, dl, dn])); return 'solved by hand', r.returncode, added, who, dl, dn, d, p
        if r.returncode: put('conflicts', p, r.stdout); return 'CONFLICT', r.returncode, added, who, dl, dn, d, p
        if p.endswith('.rs'):
            open(f'{t}/m.rs', 'wb').write(r.stdout)
            if b'error' in subprocess.run([RUSTC, '--edition', '2021', '-Zparse-crate-root-only', f'{t}/m.rs'], capture_output=True).stderr: put('conflicts', p, r.stdout); return 'UNPARSED', 0, added, who, dl, dn, d, p
    if p.endswith('Cargo.toml'):
        parts = re.split(rb'(?m)^(?=\[)', r.stdout); kept = [x for i, x in enumerate(parts) if not (x.startswith(b'[') and x.strip() in {y.strip() for y in parts[:i]})]
        kept = [b'\n'.join(l for i, l in enumerate(ls) if not (re.match(rb'[\w.-]+\s*=', l) and l in ls[:i])) for x in kept for ls in [x.split(b'\n')]]
        r = subprocess.CompletedProcess(r.args, 0, b''.join(kept), r.stderr)
    if r.stdout == ours: return 'ours has it', 0, added, who, dl, dn, d, p
    put('files', p, r.stdout); return 'theirs holds ours' if r.stdout == theirs else 'merged', 0, added, who, dl, dn, d, p
if os.path.isdir(OUT): shutil.rmtree(OUT)
rows = [(p, y) for p in sorted(entries) if p.startswith(('✏️s/', '🌎️hub/', '🧰️framework/', '.cargo/')) or p in ('Cargo.toml', 'Cargo.lock', 'package.json', '📋️build-owners.json') for y in [younger(p)] if y]
with cf.ThreadPoolExecutor(4) as pool: done = sorted(pool.map(stage, rows), key=lambda r: (r[0], r[-1]))
open(T + '/live-tree/stage.tsv', 'w', encoding='utf8').writelines('\t'.join(map(str, r)) + '\n' for r in done); print(len(rows), dict(collections.Counter(r[0] for r in done)))
