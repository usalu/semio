#!/usr/bin/env python3
"""🔎️ Checks after the landing that no side lost work: python3 landing-names-check.py [tree] [part of a path]. Every three-way file of live-tree/landing-names.json must hold the names ours added and the names theirs added; names a decision gives up stand in live-tree/landing-names-waived.tsv (path, name, reason). Exit 1 with every missing name."""
import json, os, sys
T = os.path.dirname(os.path.realpath(__file__)); tree = sys.argv[1] if len(sys.argv) > 1 else '/Users/ueli/Documents/semio'; part = sys.argv[2] if len(sys.argv) > 2 else ''
f = T + '/live-tree/landing-names-waived.tsv'; waived = {tuple(l.rstrip('\n').split('\t')[:2]) for l in open(f, encoding='utf8')} if os.path.exists(f) else set(); bad = files = 0
for p, v in sorted(json.load(open(T + '/live-tree/landing-names.json', encoding='utf8'))['three_way'].items()):
    if part not in p: continue
    files += 1; t = open(f'{tree}/{p}', encoding='utf8', errors='replace').read() if os.path.isfile(f'{tree}/{p}') else ''
    for side in ('ours', 'theirs'):
        miss = [n for n in v[side + '_added'] if n not in t and (p, n) not in waived and (p, '*' + side) not in waived]
        if miss: bad += 1; print(f'{side} missing {len(miss)} in {p}: ' + ' | '.join(n[:70] for n in miss[:8]))
print(files, 'three-way files,', bad, 'lists with missing names'); sys.exit(bool(bad))
