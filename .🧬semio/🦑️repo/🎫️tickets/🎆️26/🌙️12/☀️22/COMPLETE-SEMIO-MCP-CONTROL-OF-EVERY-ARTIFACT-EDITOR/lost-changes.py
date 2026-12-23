#!/usr/bin/env python3
"""🔎️ Finds changes of other machines that are missing from files whose local edit was put back: python3 lost-changes.py [--fix]
For every overwritten file since midnight it takes the incoming content from the replica's store and three-way merges it with the present file."""
import hashlib, json, os, subprocess, sys, tempfile, time
os.chdir('/Users/ueli/Documents/semio'); LOST = '.cache/f/lost'; BASE = 'f7277870b18d'; STORE = '/Volumes/semio-store/v1/blobs'
midnight = time.mktime(time.localtime()[:3] + (0,) * 6)
events = []
for l in open('.cache/f/conflicts/events.jsonl', encoding='utf8', errors='replace'):
    try: events.append(json.loads(l))
    except ValueError: pass
def blob(sha):
    for p in (f'{STORE}/{sha[:2]}/{sha}', f'{STORE}/{sha[:2]}/{sha[2:]}', f'{STORE}/{sha}'):
        if os.path.exists(p): return open(p, 'rb').read()
newest = {}
for d in sorted(os.listdir(LOST)):
    m = f'{LOST}/{d}/.lost.json'
    if not os.path.exists(m) or os.path.getmtime(m) < midnight: continue
    j = json.load(open(m, encoding='utf8')); p = j['path']
    if '🎫️tickets' in p or p.endswith('Cargo.lock') or not os.path.exists(p): continue
    for e in events:
        if e.get('path') == p and (e.get('hlc') == j['hlc'] or e.get('local') == j['sha256']) and e.get('sha256'): newest.setdefault(p, []).append((j['hlc'], j['origin'], e['sha256']))
for p, found in sorted(newest.items()):
    hlc, origin, sha = max(found); base = subprocess.run(['git', 'show', f'{BASE}:{p}'], capture_output=True).stdout; now = open(p, 'rb').read()
    if sha == hashlib.sha256(base).hexdigest() or sha == hashlib.sha256(now).hexdigest(): continue
    theirs = blob(sha)
    if theirs is None: print('NO BLOB', origin, sha[:12], p); continue
    missing = set(theirs.splitlines()) - set(base.splitlines()) - set(now.splitlines())
    if not missing: continue
    with tempfile.TemporaryDirectory() as t:
        for n, b in (('now', now), ('base', base), ('theirs', theirs)): open(f'{t}/{n}', 'wb').write(b)
        r = subprocess.run(['git', 'merge-file', '--diff3', '-L', 'now', '-L', 'base', '-L', 'theirs', '-p', f'{t}/now', f'{t}/base', f'{t}/theirs'], capture_output=True)
    print('MISSING', len(missing), 'conflicts', r.returncode, origin, sha[:12], p)
    if r.returncode and len(sys.argv) > 2: open(f'{sys.argv[2]}/{hashlib.sha1(p.encode()).hexdigest()[:8]}', 'wb').write(p.encode() + b'\n' + r.stdout)
    if '--fix' in sys.argv and r.returncode == 0: open(p, 'wb').write(r.stdout); print('  merged')
