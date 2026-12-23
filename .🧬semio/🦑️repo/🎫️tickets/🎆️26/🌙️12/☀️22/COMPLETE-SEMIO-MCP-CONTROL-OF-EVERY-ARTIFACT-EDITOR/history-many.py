#!/usr/bin/env python3
"""🕰️ Lists the versions of many paths in one pass over the journals: python3 history-many.py <file with one path per line> [text to look for]"""
import hashlib, os, runpy, sys, time
T = os.path.dirname(os.path.abspath(__file__)); os.chdir('/Users/ueli/Documents/semio'); f = runpy.run_path(f'{T}/fetch-missing.py', run_name='fetch')
paths = {l.strip() for l in open(sys.argv[1], encoding='utf8') if l.strip()}; text = sys.argv[2].encode() if len(sys.argv) > 2 else None
H = f['histories'](lambda p: p in paths); sha = lambda b: hashlib.sha256(b).hexdigest()[:10] if b is not None else None
for p in sorted(paths):
    print(p[-120:], 'live', sha(f['read'](p)), 'copy', sha(f['read']('.cache/native-mcp/src/' + p)))
    for v in H.get(p, []):
        d = f['blob'](v[2]) if text and v[2] and v[1] == 'put' else None
        print('   ', time.strftime('%d %H:%M', time.localtime(int(v[0].split('-')[0]) / 1000)), v[0].split('-', 2)[2], v[1], (v[2] or '')[:10], text in d if d else '')
