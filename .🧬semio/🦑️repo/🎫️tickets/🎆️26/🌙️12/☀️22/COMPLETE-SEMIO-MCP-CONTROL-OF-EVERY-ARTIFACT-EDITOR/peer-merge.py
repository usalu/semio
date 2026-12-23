#!/usr/bin/env python3
"""🧪️ Trial merge of another machine's own work with live, outside live: python3 peer-merge.py <origin> [path prefix…]. Base is the committed or published version nearest to the other machine's file. Results in 🗑️generated/live-tree/merge/<origin>/, table merge-<origin>.tsv: state (new, take, merged, unparsed, conflict, no-base), conflicts, path."""
import collections, concurrent.futures as cf, hashlib, json, os, pickle, subprocess, sys, tempfile
os.chdir('/Users/ueli/Documents/semio'); G = os.path.dirname(os.path.abspath(__file__)) + '/🗑️generated/live-tree'; origin, prefixes = sys.argv[1], tuple(sys.argv[2:]) or ('',)
RUSTC = os.path.expanduser('~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc')
entries = pickle.load(open(f'{G}/journal.pickle', 'rb'))['entries']; read = lambda p: open(p, 'rb').read() if os.path.isfile(p) else None
rows = [r for r in (l.rstrip('\n').split('\t') for l in open(f'{G}/peer-{origin}-own.tsv')) if r[4].startswith(prefixes)]
def judge(row):
    p = row[4]; theirs, live = read(f'{G}/peer/{origin}/{p}'), read(p); out = f'{G}/merge/{origin}/{p}'; os.makedirs(os.path.dirname(out), exist_ok=True)
    if live is None: open(out, 'wb').write(theirs); return 'new', 0, p
    bases = []
    c = subprocess.run(['git', 'show', f'f7277870b18d:{p}'], capture_output=True)
    if c.returncode == 0: bases.append(c.stdout)
    for digest in {d for _, _, s, b in entries.get(p, ()) for d in (s, b) if d}:
        data = read(f'/Volumes/semio-store/v1/blobs/{digest[:2]}/{digest}')
        if data is not None: bases.append(data)
    if not bases: return 'no-base', 0, p
    own = collections.Counter(theirs.split(b'\n')); base = min(bases, key=lambda b: sum(((own - (k := collections.Counter(b.split(b'\n')))) + (k - own)).values()))
    if live == base: open(out, 'wb').write(theirs); return 'take', 0, p
    with tempfile.TemporaryDirectory() as d:
        for n, b in (('live', live), ('base', base), ('theirs', theirs)): open(f'{d}/{n}', 'wb').write(b)
        r = subprocess.run(['git', 'merge-file', '-p', '--diff3', f'{d}/live', f'{d}/base', f'{d}/theirs'], capture_output=True)
        open(out, 'wb').write(r.stdout)
        if r.returncode: return 'conflict', r.returncode, p
        if p.endswith('.rs'):
            open(f'{d}/m.rs', 'wb').write(r.stdout)
            if b'error' in subprocess.run([RUSTC, '--edition', '2021', '-Zparse-crate-root-only', f'{d}/m.rs'], capture_output=True).stderr: return 'unparsed', 0, p
        if p.endswith('.json'):
            try: json.loads(r.stdout)
            except ValueError: return 'unparsed', 0, p
    return ('merged' if r.stdout != live else 'nothing new'), 0, p
with cf.ThreadPoolExecutor(3) as pool: results = sorted(pool.map(judge, rows))
open(f'{G}/merge-{origin}.tsv', 'w').writelines('\t'.join(map(str, r)) + '\n' for r in results)
print(dict(collections.Counter(r[0] for r in results)), 'hunks in conflict', sum(r[1] for r in results))
