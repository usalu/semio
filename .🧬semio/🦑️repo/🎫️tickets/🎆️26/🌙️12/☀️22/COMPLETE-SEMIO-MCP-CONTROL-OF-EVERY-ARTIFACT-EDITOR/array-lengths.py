#!/usr/bin/env python3
"""🔢️ Finds Rust constants whose declared array length differs from the literal: python3 array-lengths.py (CHECK_TREE names the tree). Closure parameters and generics with commas can give false hits."""
import os, re
os.chdir(os.environ.get('CHECK_TREE', '/Users/ueli/Documents/semio'))
def count(s, i):
    """🧮️ Top-level elements of the array literal that opens at i, or None for `[x; n]`."""
    depth = k = 0; seen = False; j = i
    while j < len(s):
        c = s[j]
        if s.startswith('//', j): j = s.find('\n', j); j = len(s) if j < 0 else j; continue
        if s.startswith('/*', j): j = s.find('*/', j) + 2; continue
        r = re.match(r'b?r(#*)"', s[j:j + 12])
        if r and not s[j - 1].isalnum(): j = s.find('"' + r[1], j + r.end()) + 1 + len(r[1]); seen = True; continue
        if c == '"':
            j += 1
            while s[j] != '"': j += 2 if s[j] == '\\' else 1
            j += 1; seen = True; continue
        q = re.match(r"b?'(?:\\.[^']*|[^\\'])'", s[j:j + 14])
        if q: j += q.end(); seen = True; continue
        if c in '([{': depth += 1; seen = seen or depth > 1
        elif c in ')]}':
            depth -= 1
            if not depth: return k + seen
        elif c == ',' and depth == 1: k += 1; seen = False
        elif c == ';' and depth == 1: return None
        elif c == '|' and depth == 1 and not seen: j = s.find('|', j + 1); seen = True
        elif not c.isspace(): seen = True
        j += 1
for root in ('🧰️framework', '✏️s', '🌎️hub'):
    for r, ds, fs in os.walk(root):
        ds[:] = [d for d in ds if d not in ('node_modules', 'target', '🤖️generated')]
        for f in fs:
            if not f.endswith('.rs'): continue
            s = open(f'{r}/{f}', encoding='utf8', errors='replace').read()
            for m in re.finditer(r"(?:const|static)\s+(\w+)\s*:\s*(?:&(?:'static\s+)?)?\[[^=;\[\]]+;\s*(\d+)\]\s*=\s*&?(\[)", s):
                try: k = count(s, m.start(3))
                except IndexError: continue
                if k is not None and k != int(m[2]): print(m[1], m[2], k, f"{r}/{f}:{s.count(chr(10), 0, m.start()) + 1}", sep='\t')
