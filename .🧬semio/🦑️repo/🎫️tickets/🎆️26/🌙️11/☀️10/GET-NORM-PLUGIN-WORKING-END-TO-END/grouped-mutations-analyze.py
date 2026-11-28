#!/usr/bin/env python3
"""Maps every mutation leaf of one norm family to its defining crate and checks that every inverse destination lives in the same crate.

usage: grouped-mutations-analyze.py <mutations-dir> [--json out]
"""
import os, re, sys, json

root = sys.argv[1]
leaf_mod = re.compile(r'#\[path\s*=\s*"([^"]+)"\]\s*pub mod (\w+);')
bound = re.compile(r'From<crate::(\w+)::(\w+)>')
crates = {}
for name in sorted(os.listdir(root)):
    pk = os.path.join(root, name, '📦️packages', '🦀️rust', 'Cargo.toml')
    if not os.path.isfile(pk):
        continue
    toml = open(pk).read()
    m = re.search(r'name\s*=\s*"([^"]+)"', toml)
    lib = re.search(r'\[lib\][^\[]*?path\s*=\s*"([^"]+)"', toml, re.S)
    if not lib:
        continue
    libfile = os.path.normpath(os.path.join(os.path.dirname(pk), lib.group(1)))
    if not os.path.isfile(libfile):
        continue
    src = open(libfile).read()
    mods = {}
    for path, mod in leaf_mod.findall(src):
        leafdir = os.path.normpath(os.path.join(os.path.dirname(libfile), path))
        if os.path.isfile(leafdir) and 'MutationLeaf' in open(leafdir).read():
            mods[mod] = leafdir
    crates[name] = {'crate': m.group(1), 'lib': libfile, 'mods': mods}
owner = {}
for name, c in crates.items():
    for mod in c['mods']:
        owner.setdefault(mod, []).append(name)
dups = {m: o for m, o in owner.items() if len(o) > 1}
cross = []
for name, c in crates.items():
    for mod, leaf in c['mods'].items():
        inv = os.path.join(os.path.dirname(leaf), '↩️inverse', '🦀️.rs')
        if not os.path.isfile(inv):
            continue
        for dest, _ in bound.findall(open(inv).read()):
            if dest not in c['mods']:
                cross.append((name, mod, dest, owner.get(dest)))
total = sum(len(c['mods']) for c in crates.values())
print(f'crates with leaves: {sum(1 for c in crates.values() if c["mods"])}, leaves: {total}, duplicate owners: {len(dups)}, cross-crate inverses: {len(cross)}')
for row in cross[:40]:
    print('cross', row)
for d in list(dups.items())[:10]:
    print('dup', d)
if '--json' in sys.argv:
    out = sys.argv[sys.argv.index('--json') + 1]
    json.dump({k: {'crate': v['crate'], 'lib': v['lib'], 'mods': list(v['mods'])} for k, v in crates.items() if v['mods']}, open(out, 'w'), ensure_ascii=False, indent=1)
