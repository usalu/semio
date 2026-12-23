#!/usr/bin/env python3
"""🩺️ Errors, finished component crates and running state of one wave-check request: python3 wave-errors.py <cargo.log>"""
import json, re, sys
t = open(sys.argv[1], encoding='utf8', errors='replace').read(); seen = set(); arts = set()
for b in re.split(r'\n(?=(?:error|warning)(?:\[|:)|\s+Checking |\{")', t):
    if re.match(r'error(\[|:)', b) and b[:400] not in seen: seen.add(b[:400]); print('\n'.join(l[:300] for l in b.splitlines()[:16]) + '\n')
for l in t.splitlines():
    if l.startswith('{"reason":"compiler-artifact"'):
        try: arts.add(json.loads(l)['target']['name'])
        except ValueError: pass
print(len(seen), 'error blocks |', len(arts), 'crates | components done:', sorted(a for a in arts if a.endswith('_component')))
