#!/usr/bin/env python3
"""⚖️ Source bytes of every CAD crate (its `#[path]` closure without test modules) against the 256 KiB limit of the browser build. Usage: crate-source-size.py [folder] [--files N]"""
import os, re, sys
LIMIT = 262144; base = next((a for a in sys.argv[1:] if not a.startswith('-') and not a.isdigit()), '✏️s/🔌️plugins/📐️cad'); shown = int(sys.argv[sys.argv.index('--files') + 1]) if '--files' in sys.argv else 0
TEST = re.compile(r'#\[cfg\(test\)\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*;')
def closure(root):
    seen, queue = {}, [os.path.normpath(root)]
    while queue:
        path = queue.pop()
        if path in seen or not os.path.isfile(path): continue
        text = open(path, encoding='utf8').read(); seen[path] = len(text.encode())
        queue += [os.path.normpath(os.path.join(os.path.dirname(path), p)) for p in re.findall(r'#\[path\s*=\s*"([^"]+)"\]', TEST.sub('', text)) if p.endswith('.rs')]
    return seen
rows = []
for folder, names, files in os.walk(base):
    names[:] = [n for n in names if n not in ('target', 'node_modules')]
    if 'Cargo.toml' not in files: continue
    manifest = open(os.path.join(folder, 'Cargo.toml'), encoding='utf8').read(); name = re.search(r'^name\s*=\s*"([^"]+)"', manifest, re.M); lib = re.search(r'\[lib\][^\[]*?path\s*=\s*"([^"]+)"', manifest)
    if name and lib: files_of = closure(os.path.join(folder, lib.group(1))); rows.append((sum(files_of.values()), name.group(1), files_of))
rows.sort(key=lambda row: -row[0])
for size, name, files_of in rows[:10]: print(f'{size:7d} {100 * size / LIMIT:4.0f} % {"OVER" if size > LIMIT else ""} {name}')
if shown:
    for path, size in sorted(rows[0][2].items(), key=lambda item: -item[1])[:shown]: print(f'   {size:6d} {path[-70:]}')
