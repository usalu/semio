#!/usr/bin/env python3
"""🔒️ Compares a workspace's Cargo.lock with its manifests without Cargo: python3 live-lock.py <workspace folder> [--fix <file>]. Lists path crates the lock lacks, crates it still has, and changed dependency lists. --fix writes a lock with the path crates' entries brought up to date, when every external package they need is already locked in one version."""
import collections, os, re, runpy, sys
T = os.path.dirname(os.path.realpath(__file__)); stdout, sys.stdout = sys.stdout, open(os.devnull, 'w'); M = runpy.run_path(f'{T}/live-manifests.py'); sys.stdout = stdout
manifests, text, owner_of, roots = M['manifests'], M['text'], M['owner_of'], M['roots']; W = os.path.normpath(sys.argv[1])
package = lambda d: text(manifests[d].get('package', {}).get('name'))
def needs(d, dev):
    """📎️ The packages a manifest names: package name to the folder of a path crate, or None for an external one."""
    out = {}
    for table, rows in manifests[d].items():
        single = re.match(r'(.*dependencies)\.([\w-]+)$', table); kind = single.group(1) if single else table
        if not kind.endswith('dependencies') or table.startswith('workspace') or kind.endswith('dev-dependencies') and not dev: continue
        for key, value in ({single.group(2): ', '.join(f'{k} = {v}' for k, v in rows.items())} if single else rows).items():
            base = d; rename = re.search(r'\bpackage\s*=\s*"([^"]+)"', value)
            if key.endswith('.workspace') or re.search(r'\bworkspace\s*=\s*true', value):
                key = key[:-10] if key.endswith('.workspace') else key; base = owner_of[d]; value = roots.get(base, {}).get('workspace.dependencies', {}).get(key) or ', '.join(f'{k} = {v}' for k, v in roots.get(base, {}).get(f'workspace.dependencies.{key}', {}).items())
                rename = re.search(r'\bpackage\s*=\s*"([^"]+)"', value) or rename
            path = re.search(r'\bpath\s*=\s*"([^"]+)"', value); out[rename.group(1) if rename else key] = os.path.normpath(f'{base}/{path.group(1)}') if path else None
    return out
def optional_of(d):
    """🎚️ The packages a manifest names only as optional."""
    found = set()
    for table, rows in manifests[d].items():
        if table.endswith('dependencies') and not table.startswith('workspace'): found |= {(re.search(r'\bpackage\s*=\s*"([^"]+)"', v) or [None, k])[1] for k, v in rows.items() if re.search(r'\boptional\s*=\s*true', v)}
        elif re.match(r'.*dependencies\.[\w-]+$', table) and rows.get('optional') == 'true': found.add(text(rows.get('package')) or table.rsplit('.', 1)[1])
    return found
members = [os.path.normpath(f'{W}/{m}') for m in re.findall(r'"([^"]+)"', roots[W]['workspace'].get('members', '')) if '*' not in m] + ([W] if package(W) else [])
wanted, todo = {}, [(m, True) for m in members]
while todo:
    d, dev = todo.pop()
    if d not in manifests or not package(d) or d in wanted: continue
    wanted[d] = needs(d, d in members); todo += [(p, p in members) for p in wanted[d].values() if p]
locked, blocks = collections.defaultdict(list), open(f'{W}/Cargo.lock', encoding='utf8').read().split('[[package]]\n')
for b in blocks[1:]:
    get = lambda k: (re.search(rf'^{k} = "([^"]+)"', b, re.M) or [None, None])[1]; deps = re.search(r'^dependencies = \[(.*?)\]', b, re.M | re.S)
    locked[get('name')].append({'version': get('version'), 'source': get('source'), 'deps': re.findall(r'"([^"]+)"', deps[1]) if deps else [], 'text': b})
local = {package(d): d for d in wanted}; new, missing, changed, external = [], [], [], set(); optional = 0
for name, d in sorted(local.items()):
    entry = next((e for e in locked.get(name, []) if not e['source']), None); need = set(wanted[d]); held = {x.split(' ')[0] for x in entry['deps']} if entry else set(); need -= optional_of(d) - held
    if entry is None: missing.append(name) if any(name in wanted[x] and name not in optional_of(x) for x in wanted) or d in members else None
    elif {x.split(' ')[0] for x in entry['deps']} != need: changed.append((name, sorted(need - {x.split(' ')[0] for x in entry['deps']}), sorted({x.split(' ')[0] for x in entry['deps']} - need)))
    external |= {n for n, p in wanted[d].items() if p is None and n not in locked}
gone = [n for n, es in locked.items() if any(not e['source'] for e in es) and n not in local]
print(W, len(local), 'path crates | not locked', len(missing), missing[:8], '| no longer used', len(gone), gone[:5], '| dependency lists differ', len(changed), '| external not locked', sorted(external)[:8])
for c in changed[:12]: print('  ', c[0], '+', c[1][:5], '-', c[2][:5])

if '--fix' in sys.argv:
    def reference(n):
        """🏷️ How the lock names a package: alone while only one version is locked."""
        assert n in missing or len(locked[n]) == 1, f'{n} is locked in {len(locked[n])} versions, resolve it with Cargo'
        return n
    entries = [b.rstrip('\n') for b in blocks[1:]]; edits = {c[0]: c for c in changed}
    def body(name, version, deps): return f'name = "{name}"\nversion = "{version}"' + (''.join(['\ndependencies = [\n', *[f' "{x}",\n' for x in sorted(deps)], ']']) if deps else '')
    for i, b in enumerate(entries):
        name = re.search(r'^name = "([^"]+)"', b, re.M)[1]
        if name not in edits or 'source = ' in b: continue
        old = next(e for e in locked[name] if not e['source']); deps = [x for x in old['deps'] if x.split(' ')[0] not in edits[name][2]] + [reference(n) for n in edits[name][1]]; entries[i] = body(name, old['version'], deps)
    for name in missing:
        d = local[name]; version = text(manifests[d]['package'].get('version')) or text(roots.get(owner_of[d], {}).get('workspace.package', {}).get('version')); entries.append(body(name, version, [reference(n) for n in set(wanted[d]) - optional_of(d)]))
    entries = [b for b in entries if re.search(r'^name = "([^"]+)"', b, re.M)[1] not in gone]
    entries.sort(key=lambda b: (re.search(r'^name = "([^"]+)"', b, re.M)[1], [int(x) if x.isdigit() else 0 for x in re.split(r'[.+-]', re.search(r'^version = "([^"]+)"', b, re.M)[1])]))
    open(sys.argv[sys.argv.index('--fix') + 1], 'w', encoding='utf8').write(blocks[0] + '\n'.join(f'[[package]]\n{b}\n' for b in entries)); print('written')
