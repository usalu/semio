#!/usr/bin/env python3
"""🧮️ What one Cargo.lock holds more, less or in another version than a second: python3 lock-diff.py <a> <b>."""
import collections, re, sys
def load(p):
    P = {}
    for b in open(p, encoding='utf8').read().split('[[package]]\n')[1:]:
        f = lambda k: (re.search(rf'^{k} = "(.+)"$', b, re.M) or [0, None])[1]; m = re.search(r'^dependencies = \[\n(.*?)^\]', b, re.S | re.M); P[f('name'), f('version')] = (f('source'), {x.strip().strip('",').split(' ')[0] for x in m[1].split('\n') if x.strip()} if m else set())
    return P
a, b = map(load, sys.argv[1:3])
for title, x, y in (('only first', a, b), ('only second', b, a)): print(title, 'local', sorted(k[0] for k in x if k not in y and not x[k][0]), 'external', sorted(' '.join(k) for k in x if k not in y and x[k][0]))
for k in a:
    if k in b and a[k][1] != b[k][1]: print('list', k[0], '+first', sorted(a[k][1] - b[k][1]), '+second', sorted(b[k][1] - a[k][1]))
