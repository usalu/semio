#!/usr/bin/env python3
"""🩺️ Prints the real compiler errors of plain Cargo logs, one block each: python3 errors.py <log> [...]"""
import re, sys
for p in sys.argv[1:]:
    L = open(p, encoding='utf8', errors='replace').read().split('\n'); seen = set()
    for i, l in enumerate(L):
        if l.startswith('error: could not compile'): print('^^^', l[7:130])
        elif re.match(r'error(\[|:)', l):
            block = [l[:240]]
            for m in L[i + 1:i + 9]:
                if not m.strip() or re.match(r'(error|warning)', m): break
                if m.strip() == '|': continue
                block.append(re.sub(r'/📦️packages/🦀️rust/(\.\./)+', '/', m).replace('🧰️framework/🛍️products/💻️os/🔨️modules/', 'OS/')[:330])
            key = '\n'.join(block)
            if key not in seen: seen.add(key); print(key + '\n')
