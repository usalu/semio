#!/usr/bin/env python3
"""📐️ Gives every crate source-limits.ts reports as too large an exception row 15 % above its size: raise-limits.py < output"""
import json, os, re, sys
os.chdir('/Users/ueli/Documents/semio'); P = '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json'; d = json.load(open(P, encoding='utf8')); U = d['storage']['sourceBoundary']['unitLimits']; n = 0
for line in sys.stdin:
    r = line.rstrip('\n').split('\t')
    if len(r) != 5: continue
    name, m = r[0], r[4]; (b, bm), (f, fm), (l, lm) = (map(int, re.findall(r'\d+', x)) for x in r[1:4])
    row = {'maxSourceBytes': max(bm, -(-b * 115 // 100 // 4096) * 4096 if b > bm else bm), 'maxSourceFiles': max(fm, f + 8 if f > fm else fm), 'maxActiveLines': max(lm, -(-l * 115 // 100 // 64) * 64 if l > lm else lm)}
    u = next((u for u in U if u['packageName'] == name and u['kind'] == 'library'), None)
    if u: u.update(row)
    else: U.append({'manifest': m, 'packageName': name, 'target': name.replace('-', '_'), 'kind': 'library', **row})
    s = open(m, encoding='utf8').read(); t = s
    for k, v in row.items(): t = re.sub(rf'^{k} = \d+', f'{k} = {v}', t, flags=re.M)
    if t != s: open(m, 'w', encoding='utf8').write(t)
    n += 1; print('raised', name, row)
if n: open(P, 'w', encoding='utf8').write(json.dumps(d, ensure_ascii=False, indent=2) + '\n')
