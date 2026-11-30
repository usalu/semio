#!/usr/bin/env python3
"""Converts one norm family's flat `Mutations` aggregate into grouped dispatch: one `#[mutations(group)]` enum per leaf-defining crate and a `#[mutations(grouped)]` root over them.

usage: grouped-mutations-convert.py <family-prefix e.g. en1993> <mutations-dir> [--apply]
Without --apply only the plan is printed. Idempotent: refuses a root that already is grouped.
A root tagged with `#[value(tag = ".." , rename_all = "..")]` keeps its flat wire encoding: each group repeats the tag, the root becomes `#[value(grouped, tag = "..")]` over `serde(untagged)` and keeps its `KINDS` order (`order = KINDS`).
"""
import os, re, sys

family, root = sys.argv[1], sys.argv[2]
apply = '--apply' in sys.argv
leaf_mod = re.compile(r'#\[path\s*=\s*"([^"]+)"\]\s*pub mod (\w+);')
variant_re = re.compile(r'^    ([A-Z]\w*)\((\w+)::(\w+)\),$', re.M)
agg_path = os.path.join(root, '🦀️.rs')
agg = open(agg_path).read()
if '#[value(grouped)]' in agg:
    sys.exit('root is already grouped')
enum_start = agg.index('pub enum ')
head_start = agg.rfind('#[derive(', 0, enum_start)
enum_end = agg.index('\n}\n', enum_start) + 3
variants = variant_re.findall(agg[enum_start:enum_end])
mutation_attr = re.search(r'#\[mutations\(([^\]]*)\)\]', agg[head_start:enum_start]).group(1)
enum_name = re.match(r'pub enum (\w+)', agg[enum_start:]).group(1)
root_head = agg[head_start:enum_start]
tagged = re.search(r'#\[value\(tag = "([^"]+)", rename_all = "([^"]+)"\)\]', root_head)
serde_cond = re.search(r'#\[cfg_attr\((.*?), derive\(serde::Serialize', root_head).group(1)
snapshot = re.search(r'snapshot = (\w+)', mutation_attr).group(1)
diff = re.search(r'diff = (\w+)', mutation_attr).group(1)
leaf_to_crate = {}
crates = {}
for name in sorted(os.listdir(root)):
    pk = os.path.join(root, name, '📦️packages', '🦀️rust', 'Cargo.toml')
    if not os.path.isfile(pk):
        continue
    toml = open(pk).read()
    lib = re.search(r'\[lib\][^\[]*?path\s*=\s*"([^"]+)"', toml, re.S)
    if not lib:
        continue
    libfile = os.path.normpath(os.path.join(os.path.dirname(pk), lib.group(1)))
    if not os.path.isfile(libfile) or os.path.dirname(libfile) != os.path.join(root, name):
        continue
    package = re.search(r'name\s*=\s*"([^"]+)"', toml).group(1)
    src = open(libfile).read()
    for path, mod in leaf_mod.findall(src):
        leaf = os.path.normpath(os.path.join(os.path.dirname(libfile), path))
        if os.path.isfile(leaf) and 'MutationLeaf' in open(leaf).read():
            leaf_to_crate[mod] = name
            crates.setdefault(name, {'package': package, 'lib': libfile, 'leaves': []})
groups = []
for variant, mod, ty in variants:
    name = leaf_to_crate[mod]
    if name not in groups:
        groups.append(name)
    crates[name]['leaves'].append((variant, mod, ty))
assert sum(len(crates[g]['leaves']) for g in groups) == len(variants)
schema = re.search(r'schema = "([^"]+)"', mutation_attr).group(1)

def pascal(text):
    return ''.join(part.capitalize() for part in re.split(r'[-_]', text) if part)

taken = {m for _, m, _ in variants} | {ty for _, _, ty in variants}
for g in groups:
    suffix = crates[g]['package'].split('-mut-', 1)[1]
    crates[g]['variant'] = pascal(suffix)
    crates[g]['type'] = pascal(suffix) + 'Mutation'
    crates[g]['ident'] = crates[g]['package'].replace('-', '_')
    assert crates[g]['type'] not in taken, crates[g]['type']
diff_crate = re.search(r'use (\w+)::' + diff + ';', agg).group(1)
snapshot_crate = re.search(r'use (\w+)::' + snapshot + ';', agg).group(1)
print(f'{family}: {len(variants)} leaves in {len(groups)} groups; largest {max(len(crates[g]["leaves"]) for g in groups)}')

group_derive = '#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]'
serde_tag = f'#[cfg_attr({serde_cond}, serde(tag = "{tagged.group(1)}", rename_all = "{tagged.group(2)}"))]\n' if tagged else ''
wire = f'wire_variants, tag = "{tagged.group(1)}", rename_all = "{tagged.group(2)}"' if tagged else 'wire_variants'
def group_source(g):
    c = crates[g]
    rows = '\n'.join(f'    {v}({m}::{t}),' for v, m, t in c['leaves'])
    return f'''
//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use {diff_crate}::{diff};
use {snapshot_crate}::{snapshot};

/// 🧩️ Dispatch group of the `{g.split(os.sep)[-1]}` mutation leaves; its root aggregate forwards to it by wire tag.
{group_derive}
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr({serde_cond}, derive(serde::Serialize, serde::Deserialize))]
{serde_tag}#[mutations({mutation_attr}, group)]
#[value({wire})]
pub enum {c['type']} {{
{rows}
}}
//#endregion 🔖️Group
'''
root_rows = '\n'.join(f'    {crates[g]["variant"]}({crates[g]["ident"]}::{crates[g]["type"]}),' for g in groups)
def to_kebab(name):
    out = ''
    for i, c in enumerate(name):
        if c in '_-':
            if out and not out.endswith('-'):
                out += '-'
            continue
        if c.isupper():
            prev = name[i - 1] if i else None
            nxt = name[i + 1] if i + 1 < len(name) else None
            boundary = prev is not None and (prev.islower() or prev.isdigit() or (prev.isupper() and nxt is not None and nxt.islower()))
            if boundary and out and not out.endswith('-'):
                out += '-'
            out += c.lower()
        else:
            out += c
    return out
kinds = [to_kebab(v) for g in groups for v, _, _ in crates[g]['leaves']]
old_kinds = re.search(r'pub const KINDS: &\[&str\] = &\[\n(.*?)\];', agg, re.S).group(1)
old_kinds = re.findall(r'"([^"]+)"', old_kinds)
assert sorted(old_kinds) == sorted(kinds), 'kebab drift'
assert len(set(kinds)) == len(kinds)
if apply:
    for g in groups:
        lib = crates[g]['lib']
        src = open(lib).read()
        assert '#[mutations(' not in src
        open(lib, 'w').write(src.rstrip('\n') + '\n' + group_source(g))
    leaves_region = re.compile(r'//#region 🔖️Leaves\n.*?//#endregion 🔖️Leaves\n', re.S)
    assert leaves_region.search(agg)
    idents = {crates[g]['ident'] for g in groups}
    kept = [l for l in leaves_region.search(agg).group(0).split('\n')[1:-2] if not (l.startswith('use ') and l[4:].split('::')[0] in idents) and l.strip()]
    body = leaves_region.sub(lambda m: '//#region 🔖️Groups\n' + ''.join(l + '\n' for l in kept) + '//#endregion 🔖️Groups\n', agg, 1)
    enum_start = body.index('pub enum ')
    head_start = body.rfind('#[derive(', 0, enum_start)
    enum_end = body.index('\n}\n', enum_start) + 3
    new_attr = mutation_attr + (', grouped, order = KINDS' if tagged else ', grouped')
    head = body[head_start:enum_start]
    if tagged:
        head = re.sub(r'#\[value\(tag = [^\n]*\n', '', head, 1)
        head = re.sub(r'#\[cfg_attr\(' + re.escape(serde_cond) + r', serde\(tag[^\n]*\n', f'#[cfg_attr({serde_cond}, serde(untagged))]\n', head, 1)
    value_attr = f'#[value(grouped, tag = "{tagged.group(1)}")]' if tagged else '#[value(grouped)]'
    head = re.sub(r'#\[mutations\([^\]]*\)\]', lambda m: f'#[mutations({new_attr})]\n{value_attr}', head, 1)
    if not tagged:
        head = head.replace('#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]', '#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]\n#[cfg_attr(any(test, feature = "test-support"), serde(untagged))]', 1)
    body = body[:head_start] + head + f'pub enum {enum_name} {{\n{root_rows}\n}}\n' + body[enum_end:]
    if not tagged:
        kinds_re = re.compile(r'(pub const KINDS: &\[&str\] = &\[\n).*?(\];)', re.S)
        body = kinds_re.sub(lambda m: m.group(1) + ''.join(f'    "{k}",\n' for k in kinds) + m.group(2), body, 1)
    open(agg_path, 'w').write(body)
    print('applied')

if apply:
    pk = os.path.join(root, '📦️packages', '🦀️rust', 'Cargo.toml')
    toml = open(pk).read()
    package = re.search(r'name\s*=\s*"([^"]+)"', toml).group(1)
    family_root = os.path.normpath(os.path.join(os.path.dirname(pk), re.search(r'^workspace\s*=\s*"([^"]+)"', toml, re.M).group(1)))
    workspace = open(os.path.join(family_root, 'Cargo.toml')).read()
    names = [crates[g]['package'] for g in groups]
    missing = [n for n in names if not re.search(r'^' + re.escape(n) + r'\s*=', toml, re.M)]
    for n in missing:
        assert f'[workspace.dependencies.{n}]' in workspace, n
    toml = toml.replace('[dependencies]\n', '[dependencies]\n' + ''.join(f'{n} = {{ workspace = true }}\n' for n in missing), 1)
    forwarded = [n for n in names if f'"{n}/test-support"' not in toml]
    toml = re.sub(r'(test-support = \[)(.*?)(\])', lambda m: m.group(1) + m.group(2) + ''.join(f', "{n}/test-support"' for n in forwarded) + m.group(3), toml, 1, flags=re.S)
    open(pk, 'w').write(toml)
    repo_root = os.getcwd()
    locks = []
    for dp, dn, fn in os.walk(repo_root):
        dn[:] = [d for d in dn if d not in ('node_modules', 'target', '.cache', '.git', '.🧬semio')]
        if 'Cargo.lock' in fn:
            p = os.path.join(dp, 'Cargo.lock')
            if f'name = "{package}"\n' in open(p).read():
                locks.append(p)
    for lock in locks:
        t = open(lock).read()
        i = t.index(f'name = "{package}"\n')
        j = t.index('dependencies = [\n', i) + len('dependencies = [\n')
        k = t.index(']\n', j)
        have = {l.strip().strip(',').strip('"') for l in t[j:k].split('\n') if l.strip()}
        deps = sorted(have | set(names))
        open(lock, 'w').write(t[:j] + ''.join(f' "{d}",\n' for d in deps) + t[k:])
    print(f'manifest: +{len(missing)} deps, +{len(forwarded)} features; locks: {len(locks)}')
