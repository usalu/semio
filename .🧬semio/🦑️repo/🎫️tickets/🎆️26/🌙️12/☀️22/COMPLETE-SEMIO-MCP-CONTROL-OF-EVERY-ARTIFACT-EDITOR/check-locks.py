#!/usr/bin/env python3
"""🔒️ Lists, for every Cargo.lock of the tree, the dependencies a package without `source` declares in its manifest but its lock entry lacks
(normal, build, target and, for workspace members, dev dependencies; renames resolved; optional ones left out, features decide them). Reads only.
python3 check-locks.py [--json] [--extra] ; --extra also lists lock edges no manifest section declares."""
import glob, json, os, re, sys
ROOT = '/Users/ueli/Documents/semio'
SKIP = {'target', 'node_modules', '.cache', '.git', '.🧬semio', 'dist', '🗑️generated'}

def value(text, i):
    while text[i] in ' \t\r\n': i += 1
    c = text[i]
    if text.startswith('"""', i) or text.startswith("'\''\''", i):
        end = text.index(text[i:i + 3], i + 3); return text[i + 3:end], end + 3
    if c == '"':
        j = i + 1
        while text[j] != '"': j += 2 if text[j] == '\\' else 1
        return text[i + 1:j], j + 1
    if c == "'":
        j = text.index("'", i + 1); return text[i + 1:j], j + 1
    if c in '[{':
        close, items = ']' if c == '[' else '}', [] if c == '[' else {}
        i += 1
        while True:
            while text[i] in ' \t\r\n,': i += 1
            if text[i] == '#': i = text.index('\n', i); continue
            if text[i] == close: return items, i + 1
            if c == '[': item, i = value(text, i); items.append(item)
            else:
                name, i = key(text, i); item, i = value(text, i); put(items, name, item)
    m = re.compile(r'[^,\]\}\n#]+').match(text, i)
    word = m[0].strip(); return {'true': True, 'false': False}.get(word, word), m.end()

def key(text, i):
    parts = []
    while True:
        while text[i] in ' \t': i += 1
        if text[i] in '"\'': name, i = value(text, i)
        else:
            m = re.compile(r'[A-Za-z0-9_\-]+').match(text, i); name, i = m[0], m.end()
        parts.append(name)
        while text[i] in ' \t': i += 1
        if text[i] == '.': i += 1; continue
        return parts, i + 1 if text[i] == '=' else i

def put(table, parts, item):
    for part in parts[:-1]: table = table.setdefault(part, {})
    table[parts[-1]] = item

def toml(path):
    text = open(path, encoding='utf8').read() + '\n'
    out, here, i = {}, [], 0
    while i < len(text):
        c = text[i]
        if c in ' \t\r\n': i += 1
        elif c == '#': i = text.index('\n', i)
        elif c == '[':
            twice = text[i + 1] == '['
            parts, i = key(text, i + (2 if twice else 1))
            i += 2 if twice else 1
            here = parts
            if twice:
                table = out
                for part in parts[:-1]: table = table.setdefault(part, {})
                table.setdefault(parts[-1], []).append({})
                here = parts
            else:
                table = out
                for part in parts: table = table.setdefault(part, {})
        else:
            parts, i = key(text, i); item, i = value(text, i)
            table = out
            for part in here:
                table = table[part]
                if isinstance(table, list): table = table[-1]
            put(table, parts, item)
    return out

def walk(name):
    for folder, folders, files in os.walk(ROOT):
        folders[:] = [f for f in folders if f not in SKIP]
        if name in files: yield os.path.join(folder, name)

def lock_packages(path):
    packages = []
    for block in open(path, encoding='utf8').read().split('\n[[package]]\n')[1:]:
        name = re.search(r'^name = "([^"]+)"', block, re.M)[1]
        version = re.search(r'^version = "([^"]+)"', block, re.M)[1]
        deps = re.search(r'^dependencies = \[\n(.*?)^\]', block, re.M | re.S)
        packages.append({'name': name, 'version': version, 'source': bool(re.search(r'^source = ', block, re.M)), 'deps': re.findall(r'"([^"]+)"', deps[1]) if deps else []})
    return packages

manifests, by_name, broken = {}, {}, []
for path in walk('Cargo.toml'):
    try: manifests[path] = toml(path)
    except Exception as error: broken.append((path, repr(error))); continue
    package = manifests[path].get('package')
    if package and 'name' in package: by_name.setdefault(package['name'], []).append(path)

def workspace_of(path):
    declared = manifests[path].get('package', {}).get('workspace')
    if isinstance(declared, str): return os.path.normpath(os.path.join(os.path.dirname(path), declared, 'Cargo.toml'))
    folder = os.path.dirname(path)
    while folder.startswith(ROOT):
        candidate = os.path.join(folder, 'Cargo.toml')
        if candidate in manifests and 'workspace' in manifests[candidate]: return candidate
        folder = os.path.dirname(folder)
    return path

def sections(manifest):
    for table in [manifest, *manifest.get('target', {}).values()]:
        for section, kind in (('dependencies', 'normal'), ('build-dependencies', 'build'), ('build_dependencies', 'build'), ('dev-dependencies', 'dev'), ('dev_dependencies', 'dev')):
            for alias, spec in table.get(section, {}).items(): yield kind, alias, spec

def declared(path):
    """🔗️ (kind, package name, version requirement, manifest of a path dependency, optional) for each declared dependency."""
    root = workspace_of(path)
    shared = manifests.get(root, {}).get('workspace', {}).get('dependencies', {})
    for kind, alias, spec in sections(manifests[path]):
        spec = {'version': spec} if isinstance(spec, str) else spec
        base, optional = os.path.dirname(path), spec.get('optional') is True
        if spec.get('workspace') is True:
            inherited = shared.get(alias, {})
            spec = {'version': inherited} if isinstance(inherited, str) else inherited
            base = os.path.dirname(root)
        target = os.path.normpath(os.path.join(base, spec['path'], 'Cargo.toml')) if 'path' in spec else None
        yield kind, spec.get('package', alias), spec.get('version'), target, optional

def members(root):
    """👥️ The workspace members of `root`: itself, its listed members and every path dependency of a member below it that is not excluded."""
    manifest, folder = manifests.get(root, {}), os.path.dirname(root)
    workspace = manifest.get('workspace', {})
    excluded = [os.path.normpath(os.path.join(folder, e)) for e in workspace.get('exclude', [])]
    queue = [root] if 'package' in manifest else []
    for pattern in workspace.get('members', []):
        queue += [os.path.join(os.path.normpath(m), 'Cargo.toml') for m in glob.glob(os.path.join(glob.escape(folder), pattern))]
    found = set()
    while queue:
        path = queue.pop()
        if path in found or path not in manifests: continue
        found.add(path)
        for _, _, _, target, _ in declared(path):
            if target and target.startswith(folder + os.sep) and not any(target.startswith(e + os.sep) for e in excluded): queue.append(target)
    return found

def manifest_of(package, near):
    paths = [p for p in by_name.get(package['name'], [])]
    if len(paths) > 1:
        version = [p for p in paths if manifests[p]['package'].get('version') in (package['version'], None) or isinstance(manifests[p]['package'].get('version'), dict)]
        paths = [p for p in version if p in near] or version or paths
    return paths[0] if len(paths) == 1 else None

def examine(lock):
    packages = lock_packages(lock)
    root = os.path.join(os.path.dirname(lock), 'Cargo.toml')
    if root not in manifests: return packages, [], [], [f'no manifest beside the lock']
    member = members(root)
    reached, queue = set(member), list(member)
    while queue:
        for _, _, _, target, _ in declared(queue.pop()):
            if target in manifests and target not in reached: reached.add(target); queue.append(target)
    missing, extra, unknown = [], [], []
    for package in packages:
        if package['source']: continue
        path = manifest_of(package, reached)
        if path is None: unknown.append(f"{package['name']}: {'no' if not by_name.get(package['name']) else 'several'} manifest"); continue
        have = {d.split(' ')[0] for d in package['deps']}
        wanted = {}
        for kind, name, requirement, target, optional in declared(path):
            if kind == 'dev' and path not in member: continue
            wanted.setdefault(name, []).append((kind, requirement, target, optional))
        for name, uses in wanted.items():
            if name not in have and not all(optional for *_, optional in uses): missing.append((package, path, name, uses))
        extra += [(package['name'], d) for d in package['deps'] if d.split(' ')[0] not in wanted]
    return packages, missing, extra, unknown

if __name__ == '__main__':
    locks = sorted(walk('Cargo.lock'))
    report = {}
    for lock in locks:
        _, missing, extra, unknown = examine(lock)
        report[os.path.relpath(lock, ROOT)] = {'missing': [f"{p['name']} -> {n}{' (dev)' if all(u[0] == 'dev' for u in uses) else ''}" for p, _, n, uses in missing],
                                               'extra': [f'{a} -> {b}' for a, b in extra], 'unknown': unknown}
    if '--json' in sys.argv: print(json.dumps(report, ensure_ascii=False, indent=1))
    else:
        for lock, found in report.items():
            for line in found['missing']: print(lock, 'missing', line)
            if '--extra' in sys.argv:
                for line in found['extra']: print(lock, 'extra', line)
    edges = [e for r in report.values() for e in r['missing']]
    print(f"{len(locks)} locks, {sum(bool(r['missing']) for r in report.values())} incomplete, {len(edges)} missing edges ({len(set(edges))} distinct), "
          f"{sum(len(r['extra']) for r in report.values())} undeclared, {sum(len(r['unknown']) for r in report.values())} packages without a manifest, {len(broken)} unreadable manifests", file=sys.stderr)
