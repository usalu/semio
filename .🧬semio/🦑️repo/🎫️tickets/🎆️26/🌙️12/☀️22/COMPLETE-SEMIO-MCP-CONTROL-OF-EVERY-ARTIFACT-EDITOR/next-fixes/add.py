#!/usr/bin/env python3
"""➕️ Adds corrections to changes.json: a JSON list of path, old, new, why, count on standard input."""
import json, os, sys
f = os.path.dirname(os.path.abspath(__file__)) + '/changes.json'; have = json.load(open(f, encoding='utf8')) if os.path.exists(f) else []
new = [c for c in json.load(sys.stdin) if c not in have]; json.dump(have + new, open(f, 'w', encoding='utf8'), ensure_ascii=False, indent=1); print(len(have), '+', len(new))
