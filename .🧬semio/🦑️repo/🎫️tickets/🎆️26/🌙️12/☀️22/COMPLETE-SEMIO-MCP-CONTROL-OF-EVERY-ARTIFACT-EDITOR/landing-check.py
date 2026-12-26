#!/usr/bin/env python3
"""🛬️ Compares the landed files with live: python3 landing-check.py <list.json> [tree]. The list maps paths to the SHA-256 written at the landing (null for a file that was removed). Run it right after writing and again 10 minutes later: an older version of another machine can come in again. Exit code 1 when a file differs."""
import hashlib, json, os, sys, time
tree = sys.argv[2] if len(sys.argv) > 2 else '/Users/ueli/Documents/semio'; digest = lambda p: hashlib.sha256(open(p, 'rb').read()).hexdigest() if os.path.isfile(p) else None
rows = json.load(open(sys.argv[1], encoding='utf8')); changed = [p for p, d in rows.items() if digest(f'{tree}/{p}') != d]
print(time.strftime('%T'), len(rows) - len(changed), 'of', len(rows), 'landed files unchanged'); print(*changed, sep='\n'); sys.exit(bool(changed))
