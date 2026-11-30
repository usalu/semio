#!/usr/bin/env python3
"""Rewrites the callers of one grouped norm family's flat mutation variants to the grouped shape: `Root::Leaf(x)` becomes `Root::Group(GroupMutation::Leaf(x))`.

usage: grouped-mutations-callers.py <Root e.g. En1997Mutation> <mutations-dir> <file>... [--apply]
The group of each leaf is read from the converted group enums of <mutations-dir>. A file that gains group types gets one `use` per group type
(after its last top-level `use`); `--import-leaves` additionally imports every leaf module the file names from its defining crate (for files that relied on the former private leaf imports of the root through `use super::*`).
"""
import os, re, sys

root_name, mdir = sys.argv[1], sys.argv[2]
files = [a for a in sys.argv[3:] if not a.startswith('--')]
apply = '--apply' in sys.argv
import_leaves = '--import-leaves' in sys.argv
agg = open(os.path.join(mdir, '🦀️.rs')).read()
group_rows = re.findall(r'^    (\w+)\((\w+)::(\w+)\),$', agg[agg.index('pub enum ' + root_name):], re.M)
groups = {}
for variant, crate, ty in group_rows:
    pk = None
    for name in os.listdir(mdir):
        t = os.path.join(mdir, name, '📦️packages', '🦀️rust', 'Cargo.toml')
        if os.path.isfile(t) and f'name = "{crate.replace("_", "-")}"' in open(t).read():
            pk = name
    lib = open(os.path.join(mdir, pk, '🦀️.rs')).read()
    body = lib[lib.index('pub enum ' + ty):]
    body = body[:body.index('\n}\n')]
    for leaf, mod, leaf_ty in re.findall(r'^    (\w+)\((\w+)::(\w+)\),$', body, re.M):
        groups[leaf] = (variant, ty, crate, mod)
print(f'{len(groups)} leaves in {len(group_rows)} groups')
needle = re.compile(re.escape(root_name) + r'::([A-Z]\w*)\(')

def match_paren(text, i):
    depth = 0
    while i < len(text):
        c = text[i]
        if c == '"':
            i += 1
            while text[i] != '"':
                i += 2 if text[i] == '\\' else 1
        elif c == "'" and re.match(r"'(\\.[^']*|[^\\'])'", text[i:]):
            i += len(re.match(r"'(\\.[^']*|[^\\'])'", text[i:]).group(0)) - 1
        elif c == '(':
            depth += 1
        elif c == ')':
            depth -= 1
            if depth == 0:
                return i
        i += 1
    raise ValueError('unbalanced')

def rewrite(text, used):
    out, pos = [], 0
    while True:
        m = needle.search(text, pos)
        if not m:
            out.append(text[pos:])
            return ''.join(out)
        leaf = m.group(1)
        if leaf not in groups:
            out.append(text[pos:m.end()])
            pos = m.end()
            continue
        variant, ty, crate, _ = groups[leaf]
        close = match_paren(text, m.end() - 1)
        inner = rewrite(text[m.end():close], used)
        used.add((crate, ty))
        out.append(text[pos:m.start()] + f'{root_name}::{variant}({ty}::{leaf}({inner}))')
        pos = close + 1

for path in files:
    text = open(path).read()
    used = set()
    new = rewrite(text, used)
    imports = [f'use {crate}::{ty};' for crate, ty in sorted(used) if f'use {crate}::{ty};' not in new and not re.search(r'\b' + ty + r'\b[^\n]*\buse\b', '')]
    if import_leaves:
        have = set(re.findall(r'\b(?:change|insert|remove)_\w+(?=[,;}])', ''.join(re.findall(r'^use [^\n]*', new, re.M))))
        named = set(re.findall(r'\b((?:change|insert|remove)_[a-z0-9_]+)::[A-Z]', new))
        by_mod = {mod: crate for _, _, crate, mod in groups.values()}
        imports += [f'use {by_mod[m]}::{m};' for m in sorted(named - have) if m in by_mod]
    last = [m.end() for m in re.finditer(r'^use [^\n]*;\n', new, re.M)]
    at = last[-1] if last else 0
    new = new[:at] + ''.join(i + '\n' for i in imports) + new[at:]
    print(f'{os.path.basename(os.path.dirname(path))}: {len(used)} groups, {len(imports)} imports')
    if apply:
        open(path, 'w').write(new)
