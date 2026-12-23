#!/usr/bin/env python3
"""🕰️ Lists every known version of one path, and which contain a text: python3 history-of.py <path> [text]."""
import os, runpy, sys
T = os.path.dirname(os.path.abspath(__file__)); os.chdir('/Users/ueli/Documents/semio'); fetch = runpy.run_path(f'{T}/fetch-missing.py', run_name='fetch')
for operation, kind, digest, base in fetch['histories'](lambda p: p == sys.argv[1]).get(sys.argv[1], []):
    data = fetch['blob'](digest) if digest and kind == 'put' else None
    print(operation, kind, (digest or '')[:10], len(data or b''), sys.argv[2].encode() in (data or b'') if len(sys.argv) > 2 else '')
