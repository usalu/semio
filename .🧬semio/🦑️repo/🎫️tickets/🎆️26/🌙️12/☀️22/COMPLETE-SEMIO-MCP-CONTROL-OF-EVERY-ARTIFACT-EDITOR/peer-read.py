#!/usr/bin/env python3
"""📞️ Reads named files from one other machine with the read-only mesh verb `read`: python3 peer-read.py <origin>[,…] < paths; stores them under 🗑️generated/live-tree/peer-read/<origin>/ and says how each compares with live-next and live."""
import base64, hashlib, json, os, subprocess, sys
T = os.path.dirname(os.path.realpath(__file__)); G = T + '/🗑️generated/live-tree/peer-read'; os.chdir('/Users/ueli/Documents/semio'); paths = [l.rstrip('\n') for l in sys.stdin if l.strip()]
sha = lambda p: hashlib.sha256(open(p, 'rb').read()).hexdigest() if os.path.isfile(p) else None
for origin in sys.argv[1].split(','):
    try: r = subprocess.run(['repo', 'fleet', 'mesh', 'call', origin, 'read', '--input=-', '--language=en'], input=json.dumps({'paths': paths}, ensure_ascii=False), capture_output=True, text=True, timeout=50); rows = json.loads(r.stdout)['result']['rows']
    except Exception as e: print(origin, 'no answer', str(e)[:120]); continue
    for x in rows:
        if 'base64' not in x: print(origin, 'has it not', x.get('path', '')[-90:]); continue
        d = base64.b64decode(x['base64']); f = f"{G}/{origin}/{x['path']}"; os.makedirs(os.path.dirname(f), exist_ok=True); open(f, 'wb').write(d); h = hashlib.sha256(d).hexdigest()
        print(origin, h[:6], len(d), 'as in ' + ('live-next' if h == sha('.cache/native-mcp/live-next/' + x['path']) else 'live' if h == sha(x['path']) else 'neither'), x['path'][-100:])
