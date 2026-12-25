#!/usr/bin/env python3
"""📎️ Fetches named files of another machine for peer-newer.py: peer-files.py <origin> <list file> → tsv on stdout. Read only."""
import base64, hashlib, json, os, runpy, subprocess, sys, time
os.chdir('/Users/ueli/Documents/semio'); origin, wanted = sys.argv[1], [l.strip() for l in open(sys.argv[2]) if l.strip()]
OUT = f"{os.path.dirname(os.path.abspath(__file__))}/🗑️generated/peer/{origin}"
def call(verb, key, name, items):
    r = subprocess.run(['repo', 'fleet', 'mesh', 'call', origin, verb, '--input=-', '--language=en'], input=json.dumps({key: items}, ensure_ascii=False), capture_output=True, text=True, errors='replace', timeout=120)
    try: rows = json.loads(r.stdout)['result']['rows']
    except (ValueError, KeyError, TypeError): rows = None
    if rows is not None and '\ufffd' not in r.stdout: return rows
    if len(items) == 1: raise SystemExit(f'no answer for {items[0]}: {(r.stdout + r.stderr)[-200:]}')
    h = len(items) // 2; return call(verb, key, name, items[:h]) + call(verb, key, name, items[h:])
times = {}
for row in call('listing', 'dirs', 'dir', sorted({os.path.dirname(p) for p in wanted})):
    for name, kind, size, at in row.get('entries', []): times[f"{row['dir']}/{name}"] = at / 1000 if at > 1e11 else at
for i in range(0, len(wanted), 30):
    for r in call('read', 'paths', 'path', wanted[i:i + 30]):
        if 'base64' not in r: continue
        data, p = base64.b64decode(r['base64']), r['path']; assert hashlib.sha256(data).hexdigest() == r['sha256']
        live = open(p, 'rb').read() if os.path.isfile(p) else None
        if live == data: continue
        os.makedirs(os.path.dirname(f'{OUT}/{p}'), exist_ok=True); open(f'{OUT}/{p}', 'wb').write(data)
        print('absent ' if live is None else 'differs', time.strftime('%d %H:%M', time.localtime(times.get(p, 0))), time.strftime('%d %H:%M', time.localtime(os.path.getmtime(p))) if live is not None else '-----', len(data), len(live or b''), p, sep='\t')
