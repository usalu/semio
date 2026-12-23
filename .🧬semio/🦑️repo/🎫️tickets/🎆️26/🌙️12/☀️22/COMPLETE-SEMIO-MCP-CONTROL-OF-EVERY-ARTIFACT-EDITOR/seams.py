#!/usr/bin/env python3
"""🪡️ Shows for every path matching a text which version the frozen copy holds, and all versions since a day with their time and origin: python3 seams.py <part of path> [text to look for] …"""
import hashlib, json, os, runpy, sys, time
T = os.path.dirname(os.path.abspath(__file__)); os.chdir('/Users/ueli/Documents/semio'); S = f'{T}/🗑️generated/shared'; OUT = '.cache/native-mcp/src'
fetch = runpy.run_path(f'{T}/fetch-missing.py', run_name='fetch'); overlay = json.load(open(f'{S}/overlay.json', encoding='utf8')); sha = lambda b: hashlib.sha256(b).hexdigest()[:10] if b is not None else None
part, texts = sys.argv[1], [t.encode() for t in sys.argv[2:]]
for path, versions in sorted(fetch['histories'](lambda p: part in p and p.endswith(('.rs', '.toml', '.json'))).items()):
    recent = [v for v in versions if int(v[0].split('-')[0]) > 1797890400000]
    if not recent: continue
    live, frozen = fetch['read'](path), fetch['read'](f'{OUT}/{path}')
    print(('OVERLAY ' if path in overlay else ''), path[-130:], 'live', sha(live), 'frozen', sha(frozen), [t in (frozen or b'') for t in texts])
    for v in recent:
        data = fetch['blob'](v[2]) if v[2] and v[1] == 'put' and texts else None
        print('   ', time.strftime('%d %H:%M', time.localtime(int(v[0].split('-')[0]) / 1000)), v[0].split('-', 2)[2], v[1], (v[2] or '')[:10], [t in data for t in texts] if data else '')
