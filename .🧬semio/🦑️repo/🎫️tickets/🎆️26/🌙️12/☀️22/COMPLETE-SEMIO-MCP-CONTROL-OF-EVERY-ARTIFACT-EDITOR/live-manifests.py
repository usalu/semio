#!/usr/bin/env python3
"""📦️ Static check of every Cargo manifest of the live tree without Cargo: missing members, path dependencies without manifest or with another package name, workspace dependencies without entry, targets without file, unmounted features, duplicate names. python3 live-manifests.py"""
import collections, os, re, sys
os.chdir(os.environ.get('CHECK_TREE', '/Users/ueli/Documents/semio')); SKIP = {'node_modules', 'target', '.cache', '.git', '🗑️generated', '♻️mit-bestand', '.🧬semio'}
def parse(path):
    tables, current, buffer = collections.defaultdict(dict), None, None
    for raw in open(path, encoding='utf8'):
        line = re.sub(r'\s+#[^"]*$', '', raw.rstrip('\n'))
        if buffer is not None:
            buffer[1] += line
            if buffer[1].count('[') + buffer[1].count('{') <= buffer[1].count(']') + buffer[1].count('}'): current[buffer[0]] = buffer[1]; buffer = None
            continue
        if line.lstrip().startswith('#') or not line.strip(): continue
        head = re.match(r'\s*\[\[?(.+?)\]\]?\s*$', line)
        if head and line.lstrip().startswith('['): name = head.group(1); current = tables[name if name not in ('bin', 'test', 'example', 'bench') else f'{name}#{len(tables)}']; continue
        entry = re.match(r'\s*("[^"]+"|[\w.-]+)\s*=\s*(.*)', line)
        if entry and current is not None:
            key, value = entry.group(1).strip('"'), entry.group(2)
            if value.count('[') + value.count('{') > value.count(']') + value.count('}'): buffer = [key, value]
            else: current[key] = value
    return tables
manifests = {}
for root, names, files in os.walk('.'):
    names[:] = [n for n in names if n not in SKIP]
    if 'Cargo.toml' in files:
        d = os.path.normpath(root)
        try: manifests[d] = parse(f'{root}/Cargo.toml')
        except (OSError, UnicodeDecodeError) as e: print('unreadable', d, e, sep='\t')
text = lambda v: (re.match(r'"([^"]*)"', v or '') or [None, None])[1]
name = lambda d: text(manifests[d].get('package', {}).get('name'))
roots = {d: m for d, m in manifests.items() if 'workspace' in m}
owner_of = {}
for d in manifests:
    declared = text(manifests[d].get('package', {}).get('workspace'))
    at = os.path.normpath(f'{d}/{declared}') if declared else d
    while not declared and at not in roots and at not in ('', '.'): at = os.path.dirname(at) or '.'
    owner_of[d] = at if at in roots else '.'
for d, m in roots.items():
    for member in re.findall(r'"([^"]+)"', m['workspace'].get('members', '')):
        if '*' not in member and os.path.normpath(f'{d}/{member}') not in manifests: print('member missing', d, member, sep='\t')
seen = collections.defaultdict(list)
for d, m in manifests.items():
    if name(d): seen[(owner_of[d], name(d))].append(d)
    for table, rows in m.items():
        if table.split('#')[0] in ('lib', 'bin', 'test', 'example', 'bench') and text(rows.get('path')) and not os.path.exists(f"{d}/{text(rows['path'])}"): print('target missing', d, text(rows['path']), sep='\t')
        single = re.match(r'(.*dependencies)\.([\w-]+)$', table)
        kind = single.group(1) if single else table
        if not kind.endswith('dependencies'): continue
        items = {single.group(2): '{' + ', '.join(f'{k} = {v}' for k, v in rows.items()) + '}'} if single else rows
        for key, value in items.items():
            key, dotted = (key[:-10], True) if key.endswith('.workspace') else (key, False)
            path = re.search(r'\bpath\s*=\s*"([^"]+)"', value); package = re.search(r'\bpackage\s*=\s*"([^"]+)"', value)
            if dotted or re.search(r'\bworkspace\s*=\s*true', value):
                table_ = roots.get(owner_of[d], {}).get('workspace.dependencies', {})
                if key not in table_ and f'workspace.dependencies.{key}' not in roots.get(owner_of[d], {}): print('workspace dependency missing', d, key, owner_of[d], sep='\t')
            elif path:
                target = os.path.normpath(f'{d}/{path.group(1)}'); wanted = package.group(1) if package else key
                if target not in manifests: print('dependency missing', d, key, target, sep='\t')
                elif name(target) != wanted: print('dependency renamed', d, wanted, name(target), sep='\t')
                else:
                    features = set(manifests[target].get('features', {})) | {k for t, r in manifests[target].items() if t.endswith('dependencies') for k in r}
                    for f in re.findall(r'"([^"]+)"', (re.search(r'\bfeatures\s*=\s*\[([^\]]*)\]', value) or ['', ''])[1]):
                        if f not in features: print('feature missing', d, f'{wanted}/{f}', sep='\t')
for (w, n), ds in seen.items():
    if len(ds) > 1: print('duplicate package', w, n, *ds, sep='\t')
print(len(manifests), 'manifests,', len(roots), 'workspaces', file=sys.stderr)
