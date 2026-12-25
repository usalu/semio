#!/usr/bin/env python3
"""🤝️ Trial merge of our unpublished edits with the newer published version of the same file (waiting-own.txt), outside live: python3 merge-own.py. Base is the ancestor of the newest version (or the committed one) that is nearest to ours. Results in 🗑️generated/live-tree/own-merge/, table own-merge.tsv: state, conflicts, origin, lines we add, path."""
import collections, concurrent.futures as cf, hashlib, json, os, pickle, subprocess, tempfile
os.chdir('/Users/ueli/Documents/semio'); G = os.path.dirname(os.path.abspath(__file__)) + '/🗑️generated/live-tree'; OUT = f'{G}/own-merge'; os.makedirs(OUT, exist_ok=True)
RUSTC = os.path.expanduser('~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'); entries = pickle.load(open(f'{G}/journal.pickle', 'rb'))['entries']
def blob(d):
    try: return open(f'/Volumes/semio-store/v1/blobs/{d[:2]}/{d}', 'rb').read()
    except (OSError, TypeError): return None
def far(a, b): a, b = collections.Counter(a.split(b'\n')), collections.Counter(b.split(b'\n')); return sum(((a - b) + (b - a)).values())
def judge(row):
    origin, p = row; ours = open(p, 'rb').read(); versions = sorted(entries[p]); newest = blob(versions[-1][2]); head = versions[-1][2]
    if newest is None: return 'no blob', 0, origin, 0, p
    line, parents = {head}, [b for _, _, s, b in versions if s == head and b]
    while parents: d = parents.pop(); parents += [] if d in line else [b for _, _, s, b in versions if s == d and b]; line.add(d)
    bases = [b for b in (blob(d) for d in line - {head}) if b is not None]
    c = subprocess.run(['git', 'show', f'f7277870b18d:{p}'], capture_output=True); bases += [c.stdout] if c.returncode == 0 and c.stdout != newest else []
    if not bases: return 'no base', 0, origin, 0, p
    base = min(bases, key=lambda b: far(b, ours)); added = far(base, ours)
    with tempfile.TemporaryDirectory() as d:
        for n, b in (('ours', ours), ('base', base), ('theirs', newest)): open(f'{d}/{n}', 'wb').write(b)
        r = subprocess.run(['git', 'merge-file', '-p', '--diff3', f'{d}/ours', f'{d}/base', f'{d}/theirs'], capture_output=True); out = f'{OUT}/{hashlib.sha256(p.encode()).hexdigest()[:10]}'; open(out, 'wb').write(r.stdout)
        if r.returncode: return 'conflict', r.returncode, origin, added, p
        if p.endswith('.rs'):
            open(f'{d}/m.rs', 'wb').write(r.stdout)
            if b'error' in subprocess.run([RUSTC, '--edition', '2021', '-Zparse-crate-root-only', f'{d}/m.rs'], capture_output=True).stderr: return 'unparsed', 0, origin, added, p
    return 'ours has it' if r.stdout == ours else 'newest has ours' if r.stdout == newest else 'merges', 0, origin, added, p
with cf.ThreadPoolExecutor(4) as pool: rows = sorted(pool.map(judge, [l.rstrip('\n').split('\t') for l in open(f'{G}/waiting-own.txt', encoding='utf8')]))
open(f'{G}/own-merge.tsv', 'w').writelines('\t'.join(map(str, r)) + '\n' for r in rows); print(dict(collections.Counter(r[0] for r in rows)))
