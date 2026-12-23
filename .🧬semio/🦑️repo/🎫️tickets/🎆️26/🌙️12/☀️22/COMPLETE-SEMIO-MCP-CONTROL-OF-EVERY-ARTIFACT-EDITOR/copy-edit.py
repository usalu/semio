#!/usr/bin/env python3
"""🪄️ For each path: finds the published version the build copy was edited from, and merges that edit into the live file without writing it.
python3 copy-edit.py <list.tsv | path…>  → state per file; full diffs in 🗑️generated/live-tree/copy-edits/<n>.diff (part 1: our edit in the copy, part 2: what the merge would still change in live).
States: in-live (nothing left to do), missing (merges cleanly but live lacks it), conflict (judge by hand), absent (no live file)."""
import concurrent.futures as cf, difflib, hashlib, os, pickle, subprocess, sys, tempfile, time
os.chdir('/Users/ueli/Documents/semio'); COPY = '.cache/native-mcp/src'; T = os.path.dirname(os.path.abspath(__file__)); G = f'{T}/🗑️generated/live-tree'
OUT = f'{G}/copy-edits'; os.makedirs(OUT, exist_ok=True)
entries = pickle.load(open(f'{G}/journal.pickle', 'rb'))['entries']
paths = [l.rstrip('\n').split('\t')[-1] for l in open(sys.argv[1], encoding='utf8')] if sys.argv[1].endswith('.tsv') else sys.argv[1:]
read = lambda p: open(p, 'rb').read() if os.path.isfile(p) else None
def versions(p):
    found = {}
    for h, op, s, b in sorted(entries.get(p, ())):
        for digest, at in ((b, 'base of ' + h), (s, h)):
            if digest and digest not in found:
                data = read(f'/Volumes/semio-store/v1/blobs/{digest[:2]}/{digest}')
                if data is not None: found[digest] = (at, data)
    r = subprocess.run(['git', 'show', f'f7277870b18d:{p}'], capture_output=True)
    if r.returncode == 0: found.setdefault(hashlib.sha256(r.stdout).hexdigest(), ('commit', r.stdout))
    return list(found.values())
lines = lambda b: b.decode('utf8', 'replace').splitlines()
def distance(a, b):
    a, b = set(lines(a)), set(lines(b)); return len(a ^ b)
def judge(item):
    n, p = item; mine, live = read(f'{COPY}/{p}'), read(p)
    if mine is None: return n, 'no copy', p, ''
    candidates = versions(p)
    if not candidates: return n, 'never published', p, ''
    at, base = min(candidates, key=lambda c: distance(c[1], mine))
    name = f'{OUT}/{hashlib.sha256(p.encode()).hexdigest()[:10]}.diff'
    edit = list(difflib.unified_diff(lines(base), lines(mine), f'published {at}', 'copy', lineterm='', n=2)); state, rest = 'absent', []
    if live is not None:
        with tempfile.TemporaryDirectory() as d:
            for k, b in (('live', live), ('base', base), ('copy', mine)): open(f'{d}/{k}', 'wb').write(b)
            r = subprocess.run(['git', 'merge-file', '-p', '--diff3', f'{d}/live', f'{d}/base', f'{d}/copy'], capture_output=True)
        state = 'conflict' if r.returncode else 'in-live' if r.stdout == live else 'missing'
        rest = list(difflib.unified_diff(lines(live), lines(r.stdout), 'live', 'live + our edit', lineterm='', n=2))
    open(name, 'w', encoding='utf8').write('\n'.join([p, '', '##### 1 our edit in the copy', *edit, '', '##### 2 what live lacks', *rest]))
    return n, state, p, f'{os.path.basename(name)}\t+{sum(l.startswith("+") for l in edit) - 1 if edit else 0}'
with cf.ThreadPoolExecutor(8) as pool:
    for n, state, p, more in pool.map(judge, enumerate(paths)): print(state, more, p, sep='\t')
