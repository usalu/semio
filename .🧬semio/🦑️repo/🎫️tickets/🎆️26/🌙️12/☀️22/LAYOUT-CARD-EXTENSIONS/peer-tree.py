#!/usr/bin/env python3
"""🌲️ Reads folders of another machine's worktree with the read-only mesh verbs and lists what differs from live: peer-tree.py <origin> <folder>… Differing files are stored under 🗑️generated/peer/<origin>; live is never written."""
import base64, concurrent.futures as cf, hashlib, json, os, subprocess, sys, time
os.chdir('/Users/ueli/Documents/semio')
OUT = f"{os.path.dirname(os.path.abspath(__file__))}/🗑️generated/peer/{sys.argv[1]}"
SKIP = {'node_modules', 'target', '🤖️generated'}
def call(verb, request):
    last = ''
    for _ in range(5):
        r = subprocess.run(['repo', 'fleet', 'mesh', 'call', sys.argv[1], verb, '--input=-', '--language=en'], input=json.dumps(request, ensure_ascii=False), capture_output=True, text=True, errors='replace', timeout=120)
        key = 'dirs' if verb == 'listing' else 'paths'; name = 'dir' if verb == 'listing' else 'path'
        if '\ufffd' in r.stdout and len(request[key]) > 1:
            half = len(request[key]) // 2
            return call(verb, {key: request[key][:half]}) + call(verb, {key: request[key][half:]})
        try:
            rows = json.loads(r.stdout)['result']['rows']
            if {row.get(name) for row in rows} >= set(request[key]): return rows
            last = 'rows are missing'
        except (ValueError, KeyError, TypeError): last = (r.stdout + r.stderr)[-300:]; time.sleep(3)
    raise SystemExit(f'incomplete: {verb} failed five times: {last}')
def chunks(rows, n): return [rows[i:i + n] for i in range(0, len(rows), n)]
files, level = {}, sys.argv[2:]
with cf.ThreadPoolExecutor(2) as pool:
    while level:
        following = []
        for rows in pool.map(lambda c: call('listing', {'dirs': c}), chunks(level, 100)):
            for row in rows:
                for name, kind, size, at in row.get('entries', []):
                    p = f"{row['dir']}/{name}"
                    if kind == 'd' and name not in SKIP: following.append(p)
                    elif kind == 'f' and p.endswith(('.rs', '.toml', '.json', '.ts', '.tsx', '.mjs', '.mts')) and size < 2_000_000: files[p] = (size, at)
        level = following
    for rows in pool.map(lambda c: call('read', {'paths': c}), chunks(sorted(files), 40)):
        for r in rows:
            if 'base64' not in r: continue
            data = base64.b64decode(r['base64']); p = r['path']
            if hashlib.sha256(data).hexdigest() != r['sha256']: print('damaged', p); continue
            live = open(p, 'rb').read() if os.path.isfile(p) else None
            if live == data: continue
            os.makedirs(os.path.dirname(f'{OUT}/{p}'), exist_ok=True); open(f'{OUT}/{p}', 'wb').write(data)
            at = files[p][1]; at = at / 1000 if at > 1e11 else at
            print('absent ' if live is None else 'differs', time.strftime('%d %H:%M', time.localtime(at)), time.strftime('%d %H:%M', time.localtime(os.path.getmtime(p))) if live is not None else '-----', len(data), len(live or b''), p, sep='\t')
for root in sys.argv[2:]:
    for folder, dirs, names in os.walk(root):
        dirs[:] = [d for d in dirs if d not in SKIP]
        for n in names:
            if n.endswith('.rs') and f'{folder}/{n}' not in files: print('only-live', folder + '/' + n, sep='\t')
print(len(files), 'files compared', file=sys.stderr)
