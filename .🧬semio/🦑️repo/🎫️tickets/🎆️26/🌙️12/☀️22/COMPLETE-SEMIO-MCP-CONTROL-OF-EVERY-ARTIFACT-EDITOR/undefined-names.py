#!/usr/bin/env python3
"""🕵️ Finds names that newly placed Rust files use and nothing in the tree defines, the mark of a half-published change: python3 undefined-names.py <tree> <stage table> <folder with the replaced files>. Looks at identifiers in added lines that no version before used in that file and that the tree nowhere declares (fn, struct, enum, trait, type, const, static, mod, macro, field, variant, binding). A heuristic: std names are listed as well, so read the hits."""
import collections, os, re, sys
tree, table, before = sys.argv[1:4]; word = re.compile(r'[A-Za-z_][A-Za-z0-9_]{3,}'); clean = lambda t: re.sub(r'//[^\n]*|"(?:[^"\\\n]|\\.)*"', ' ', t)
read = lambda p: open(p, encoding='utf8', errors='replace').read() if os.path.isfile(p) else ''
placed = [l.rstrip('\n').split('\t')[-1] for l in open(table, encoding='utf8') if l.split('\t')[0] not in ('deleted', 'held', 'no base', 'ours has it')]
new = {}
for p in placed:
    if p.endswith('.rs') and '🧪️tests' not in p and os.path.isfile(f'{tree}/{p}'):
        used = set(word.findall(clean(read(f'{tree}/{p}')))) - set(word.findall(read(f'{before}/{p}')))
        if used: new[p] = used
wanted = set().union(*new.values()) if new else set(); declared = set(); other = collections.Counter(); touched = set(placed)
decl = re.compile(r'\b(?:fn|struct|enum|trait|type|const|static|mod|union|macro_rules!|let|mut|ref|crate|as|for)\s+(?:mut\s+)?([A-Za-z_]\w{3,})|\b([A-Za-z_]\w{3,})\s*:(?!:)|(?:^|[{,(|]|\])\s*([A-Za-z_]\w{3,})\s*(?=[,}({=|)])', re.M)
for top in ('🧰️framework', '✏️s', '🌎️hub'):
    for d, ds, fs in os.walk(f'{tree}/{top}'):
        ds[:] = [x for x in ds if x not in ('node_modules', 'target', '🗑️generated')]
        for f in fs:
            if f == 'Cargo.toml': declared |= {n.replace('-', '_') for n in re.findall(r'(?m)^(?:name\s*=\s*")?([\w-]+)', read(f'{d}/{f}'))}
            if not f.endswith('.rs'): continue
            t = clean(read(f'{d}/{f}')); own = (d + '/' + f)[len(tree) + 1:] in touched
            for m in decl.finditer(t):
                n = m.group(1) or m.group(2) or (None if own else m.group(3))
                if n in wanted: declared.add(n)
            if not own:
                for n in wanted.intersection(word.findall(t)): other[n] += 1
for p, used in sorted(new.items()):
    bad = sorted(n for n in used if n not in declared and other[n] == 0)
    if bad: print(p, ' '.join(bad), sep='\t')
