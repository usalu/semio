#!/usr/bin/env python3
"""🧯️ Prints each distinct compiler error of a cargo log once with its place: errors.py <log> [path part] [--full]"""
import re, sys
text = open(sys.argv[1], 'rb').read().decode('utf8', 'replace'); part = next((a for a in sys.argv[2:] if a[:2] != '--'), ''); seen = set()
for m in re.finditer(r'^error(?:\[E\d+\])?:.*?(?=\n\n|\nwarning|\nerror|\n *(?:Checking|Compiling) )', text, re.S | re.M):
    t = m.group(0)
    key = re.sub(r'\n *\d* *[|].*', '', t.split('\n...')[0])
    if key in seen or 'could not compile' in t or part not in t: continue
    seen.add(key); print(t[:1500] if '--full' in sys.argv else '\n'.join(t.split('\n')[:7])[:700]); print()
print(len(seen), 'distinct errors')
