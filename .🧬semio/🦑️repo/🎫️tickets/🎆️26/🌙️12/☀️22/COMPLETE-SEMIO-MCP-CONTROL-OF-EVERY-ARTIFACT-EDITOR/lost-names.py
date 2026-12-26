#!/usr/bin/env python3
"""🧩️ Finds definitions that got lost: python3 lost-names.py <tree that compiled> <tree to judge>. Lists functions, types, constants and macros a file of the first tree declares, no file of the second declares any more, and the second still uses outside tests: name, how often used, where it was declared, first use."""
import collections, os, re, sys
old, new = (a.rstrip('/') for a in sys.argv[1:3]); decl = re.compile(r'\b(?:fn|struct|enum|trait|type|const|static|union|macro_rules!)\s+(?:mut\s+)?([A-Za-z_]\w{3,})'); word = re.compile(r'[A-Za-z_]\w{3,}'); clean = lambda t: re.sub(r'//[^\n]*|"(?:[^"\\\n]|\\.)*"', ' ', t)
def files(root):
    for top in ('🧰️framework', '✏️s', '🌎️hub'):
        for d, ds, fs in os.walk(f'{root}/{top}'):
            ds[:] = [x for x in ds if x not in ('node_modules', 'target', '🗑️generated', '🦑️repo')]
            for f in fs:
                if f.endswith('.rs'): yield f'{d}/{f}'[len(root) + 1:]
read = lambda p: clean(open(p, encoding='utf8', errors='replace').read()); lost = {}; have = set(); texts = {}
for p in files(new): texts[p] = read(f'{new}/{p}'); have |= set(decl.findall(texts[p]))
for p in files(old):
    t = None
    try:
        a = os.stat(f'{old}/{p}'); b = os.stat(f'{new}/{p}')
        if a.st_size == b.st_size and a.st_mtime == b.st_mtime: continue
    except OSError: pass
    for n in set(decl.findall(read(f'{old}/{p}'))) - have: lost.setdefault(n, p)
used = collections.defaultdict(list)
for p, t in texts.items():
    if '🧪️tests' in p or '🧪️testing' in p: continue
    for n in set(word.findall(t)) & lost.keys(): used[n].append(p)
for n, ps in sorted(used.items(), key=lambda x: lost[x[0]]): print(n, len(ps), lost[n], ps[0], sep='\t')
