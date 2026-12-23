#!/usr/bin/env python3
"""🔗️ Static check of crate names in live Rust without Cargo: for every library crate, first path segments in `use`, `extern crate` and `crate::…` style paths that name a workspace crate the manifest does not declare, and items imported by name from a workspace crate whose sources never mention them. python3 live-uses.py [start crate…] limits it to those crates and their dependencies."""
import collections, os, re, runpy, sys
os.chdir(os.environ.get('CHECK_TREE', '/Users/ueli/Documents/semio')); T = os.path.dirname(os.path.realpath(__file__))
stdout, sys.stdout = sys.stdout, open(os.devnull, 'w'); M = runpy.run_path(f'{T}/live-manifests.py'); sys.stdout = stdout
manifests, text, owner_of, roots = M['manifests'], M['text'], M['owner_of'], M['roots']
package = lambda d: text(manifests[d].get('package', {}).get('name'))
library = lambda d: text(manifests[d].get('lib', {}).get('name')) or (package(d) or '').replace('-', '_')
declared = {}
for d, m in manifests.items():
    if not package(d): continue
    names = {}
    for table, rows in m.items():
        single = re.match(r'(.*dependencies)\.([\w-]+)$', table); kind = single.group(1) if single else table
        if not kind.endswith('dependencies') or table.startswith('workspace'): continue
        for key, value in ({single.group(2): ' '.join(f'{k} = {v}' for k, v in rows.items())} if single else rows).items():
            shared = key.endswith('.workspace') or 'workspace = true' in value; key = key[:-10] if key.endswith('.workspace') else key; base = d
            if shared: base = owner_of[d]; value = roots.get(base, {}).get('workspace.dependencies', {}).get(key, '')
            path = re.search(r'\bpath\s*=\s*"([^"]+)"', value); target = os.path.normpath(f'{base}/{path.group(1)}') if path else None
            names[key.replace('-', '_')] = target; 
            if target in manifests: names.setdefault(library(target), target) if key.replace('-', '_') == (package(target) or '').replace('-', '_') else None
    declared[d] = names
by_name = {library(d): d for d in declared}
start = [d for d in declared if package(d) in sys.argv[1:]] or list(declared); todo, chosen = list(start), set()
while todo:
    d = todo.pop()
    if d in chosen: continue
    chosen.add(d); todo += [t for t in declared[d].values() if t in declared]
MOUNT = re.compile(r'((?:#\[[^\]]*\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*(;|\{)')
def sources(root):
    """🌳️ The files a crate root mounts outside cfg(test), with their text."""
    seen, queue, found = set(), [(root, None)], []
    while queue:
        f, _ = queue.pop(); f = os.path.normpath(f)
        if f in seen or not os.path.isfile(f): continue
        seen.add(f); s = open(f, encoding='utf8', errors='replace').read(); found.append((f, s)); folders = [(0, os.path.dirname(f))]; depth = 0; at = 0
        for m in MOUNT.finditer(re.sub(r'(?m)^\s*//.*$', lambda x: ' ' * len(x[0]), s)):
            between = s[at:m.start()]; depth += between.count('{') - between.count('}'); at = m.end()
            while len(folders) > 1 and folders[-1][0] > depth: folders.pop()
            p = re.search(r'#\[path\s*=\s*"([^"]+)"\]', m[1]); here = folders[-1][1]
            if m[3] == '{': depth += 1; folders.append((depth, os.path.join(here, p[1] if p else m[2]))); continue
            if 'cfg(test)' in m[1]: continue
            queue += [(os.path.join(here, p[1]), None)] if p else [(os.path.join(here, m[2] + '.rs'), None), (os.path.join(here, m[2], 'mod.rs'), None)]
        for i in re.finditer(r'include!\(\s*"([^"]+)"', s): queue.append((os.path.join(os.path.dirname(f), i[1]), None))
    return found
def flatten(t, prefix=()):
    """🪜️ Every imported path of a use tree."""
    t = t.strip(); brace = t.find('{')
    if brace < 0: yield prefix + tuple(x.strip() for x in t.split(' as ')[0].split('::') if x.strip()); return
    head = prefix + tuple(x.strip() for x in t[:brace].split('::') if x.strip()); depth, piece = 0, ''
    for c in t[brace + 1:t.rfind('}')]:
        depth += (c == '{') - (c == '}')
        if c == ',' and not depth: yield from flatten(piece, head) if piece.strip() else (); piece = ''
        else: piece += c
    if piece.strip(): yield from flatten(piece, head)
cache, words = {}, {}
def of(d):
    if d not in cache: cache[d] = sources(f"{d}/{text(manifests[d].get('lib', {}).get('path')) or 'src/lib.rs'}")
    return cache[d]
def vocabulary(d):
    if d not in words: words[d] = {w for _, s in of(d) for w in re.findall(r'\w+', s)}
    return words[d]
closures = {}
def reach(d):
    """🌐️ The names mentioned in a crate or in any crate it depends on."""
    if d not in closures:
        seen, queue = set(), [d]
        while queue:
            x = queue.pop()
            if x in seen: continue
            seen.add(x); queue += [t for t in declared[x].values() if t in declared]
        closures[d] = seen
    return closures[d]
count = collections.Counter()
for d in sorted(chosen):
    names = declared[d]; whole = of(d); alias = {b: names.get(a, by_name.get(a)) for _, s in whole for a, b in re.findall(r'extern crate (\w+) as (\w+);', s)}
    for f, s in whole:
        clean = re.sub(r'(?m)//.*$', '', s); clean = re.sub(r'#\[cfg\(test\)\]\s*(?:pub\s+)?(?:use|extern crate)[^;]*;', '', clean)
        for first in sorted(set(re.findall(r'(?<![\w:$])(?:::)?(semio_\w+)::', re.sub(r'"(?:\\.|[^"\\])*"', '""', clean)))):
            if first in by_name and first not in names and first not in alias and first != library(d) and not re.search(rf'\b(?:mod|as|crate) {first}\b', ''.join(x for _, x in whole)): count['undeclared path'] += 1; print('undeclared path', package(d), first, f, sep='\t')
        for m in re.finditer(r'(?m)^\s*(?:pub(?:\([^)]*\))?\s+)?use\s+(?:::)?([^;]+);', clean):
            for path in flatten(m[1]):
                if len(path) < 2: continue
                first = path[0]
                if first in by_name and first not in names and first not in alias and first != library(d) and not re.search(rf'\bmod {first}\b', ''.join(x for _, x in whole)): count['undeclared'] += 1; print('undeclared', package(d), first, f, sep='\t'); continue
                target = alias.get(first) or names.get(first)
                if target not in declared: continue
                item = next((x for x in reversed(path) if x not in ('*', 'self', '_')), None)
                if item != first and item not in vocabulary(target) and not any(item in vocabulary(x) for x in reach(target)): count['unknown item'] += 1; print('unknown item', package(d), '::'.join(path), f, sep='\t')
print(len(chosen), 'crates,', dict(count), file=sys.stderr)
