#!/usr/bin/env python3
"""🔍️ Prints the distinct errors of the newest central build without the ones named: show-errors.py [--skip=a,b] [--lines=14]"""
import os, re, sys
here = os.path.dirname(os.path.abspath(__file__)); skip = [x for a in sys.argv[1:] if a.startswith('--skip=') for x in a[7:].split(',') if x]; lines = int(next((a[8:] for a in sys.argv if a.startswith('--lines=')), 14))
s = open(f'{here}/🗑️generated/central-latest.log', 'rb').read().decode('utf8', 'replace'); seen = set()
for m in re.finditer(r'^error(?:\[E\d+\])?:.*?(?=\n\n|\nwarning|\nerror|\n *(?:Checking|Compiling) )', s, re.S | re.M):
    t = m.group(0).replace('🏅️standards/🔖️1/🪆️subsets/✳️any/', '@/')
    if 'could not compile' in t or any(x in t for x in skip) or t in seen: continue
    seen.add(t); print('\n'.join(l[:300] for l in t.split('\n')[:lines])); print()
print(len(seen), 'errors')
