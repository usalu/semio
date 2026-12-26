#!/usr/bin/env python3
"""🌱️ Whether crates were compiled in a carried run or taken from an earlier one: python3 wave-fresh.py <cargo.log> <crate name part>…"""
import json, sys
for l in open(sys.argv[1], encoding='utf8', errors='replace'):
    if not l.startswith('{"reason":"compiler-artifact"'): continue
    j = json.loads(l); n = j['target']['name']
    if any(p.replace('-', '_') in n for p in sys.argv[2:]): print('from an earlier run' if j['fresh'] else 'compiled in this run', n, j['filenames'][0].split('/')[-1][:60])
