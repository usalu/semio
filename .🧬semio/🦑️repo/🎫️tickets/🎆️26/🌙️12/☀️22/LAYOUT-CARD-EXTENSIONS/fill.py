#!/usr/bin/env python3
"""🧩️ Completes half-delivered changes: takes over published files that wait in the store, then asks every machine for files that sources here refer to but that are absent, until nothing is found any more. Only absent files are created. fill.py <folder>…"""
import base64, concurrent.futures as cf, hashlib, json, os, re, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__)); os.chdir('/Users/ueli/Documents/semio'); PY = [sys.executable, '-I']; G = f'{HERE}/🗑️generated'
MACHINES = ['g1-m%02d' % n for n in (22, 21, 1, 15, 7, 14, 18, 16, 20, 11, 2, 10, 13, 3, 8, 6)]
def catch_up():
    subprocess.run([*PY, f'{HERE}/journal-index.py', '--hours=500'], stdout=open(f'{G}/missed.tsv', 'w'), stderr=subprocess.DEVNULL)
    r = subprocess.run([*PY, f'{HERE}/catch-up.py', '--since=24 08', '--apply'], capture_output=True, text=True); return len(r.stdout.splitlines())
def gaps(roots):
    r = subprocess.run([*PY, f'{HERE}/missing-mounts.py', *roots], capture_output=True, text=True); wanted = {}
    for line in r.stdout.splitlines():
        if line.count('\t') != 2: continue
        a, _, b = line.split('\t'); p = os.path.normpath(f'{os.path.dirname(a)}/{b.split("?")[0]}')
        if a.endswith('Cargo.toml'): p = p if p.endswith('.rs') else p + '/Cargo.toml'
        elif not re.search(r'\.(rs|tsx?|mts|json|sql|proto|wit|graphql|semio|md|csv|tsv)$', b): continue
        if ('--tests' in sys.argv or '🧪️test' not in p + a) and p.startswith(('🧰️', '✏️', '🌎️')) and not os.path.exists(p) and '🛍️products/🦑️repo/' not in p and '🔨️modules/🏃️process/' not in p: wanted[p] = a
    return wanted
def ask(machine, paths):
    try: r = subprocess.run(['repo', 'fleet', 'mesh', 'call', machine, 'read', '--input=-', '--language=en'], input=json.dumps({'paths': paths}, ensure_ascii=False), capture_output=True, text=True, errors='replace', timeout=60); rows = json.loads(r.stdout)['result']['rows']
    except (ValueError, KeyError, TypeError, subprocess.TimeoutExpired): return {}
    if '\ufffd' in r.stdout and len(paths) > 1: h = len(paths) // 2; return {**ask(machine, paths[:h]), **ask(machine, paths[h:])}
    return {row['path']: base64.b64decode(row['base64']) for row in rows if 'base64' in row and hashlib.sha256(base64.b64decode(row['base64'])).hexdigest() == row['sha256']}
print('published files taken over:', catch_up()); hopeless = set()
for turn in range(12):
    wanted = [p for p in gaps([a for a in sys.argv[1:] if a[:2] != '--']) if p not in hopeless][:900]
    if not wanted: break
    found = {}
    for machine in MACHINES:
        rest = [p for p in wanted if p not in found]
        if not rest: break
        with cf.ThreadPoolExecutor(6) as pool:
            for got in pool.map(lambda i: ask(machine, rest[i:i + 40]), range(0, len(rest), 40)):
                for p, data in got.items(): found.setdefault(p, (machine, data))
        print(machine, len(found), 'of', len(wanted), flush=True)
    for p, (machine, data) in sorted(found.items()):
        if os.path.exists(p): continue
        os.makedirs(os.path.dirname(p), exist_ok=True); open(p, 'xb').write(data); print('new', machine, p[-130:])
    hopeless |= set(wanted) - set(found); print(f'turn {turn + 1}: {len(wanted)} wanted, {len(found)} found', flush=True)
for p, a in sorted(gaps([a for a in sys.argv[1:] if a[:2] != '--']).items()): print('NOWHERE', p[-140:], '  ←', a[-90:])
