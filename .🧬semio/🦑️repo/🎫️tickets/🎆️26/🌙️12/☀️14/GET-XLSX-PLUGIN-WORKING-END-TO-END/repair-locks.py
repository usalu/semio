"""🔧️ Reconciles the rows of every stale Cargo.lock with its manifests without touching third-party versions; `--write` applies, otherwise it only reports; lock paths as arguments limit it to those."""
import collections, functools, os, subprocess, sys, tomllib

ONLY = {a for a in sys.argv[1:] if not a.startswith('--')}

def git(*args):
    return subprocess.run(['git', '--no-optional-locks', *args], capture_output=True, text=True).stdout

@functools.cache
def load(path):
    with open(path, 'rb') as handle:
        return tomllib.load(handle)

@functools.cache
def workspace_of(directory):
    manifest = os.path.join(directory, 'Cargo.toml')
    explicit = load(manifest).get('package', {}).get('workspace') if os.path.exists(manifest) else None
    if explicit:
        return os.path.normpath(os.path.join(directory, explicit)).removeprefix('.')  if os.path.normpath(os.path.join(directory, explicit)) != '.' else ''
    while directory:
        manifest = directory + '/Cargo.toml'
        if os.path.exists(manifest) and 'workspace' in load(manifest):
            return directory
        directory = os.path.dirname(directory)
    return ''

def inherited(directory, key, value):
    owner = workspace_of(directory)
    shared = load(os.path.join(owner, 'Cargo.toml'))['workspace'].get('dependencies', {}).get(key, {})
    shared = {'version': shared} if isinstance(shared, str) else dict(shared)
    shared['optional'] = value.get('optional', False)
    return shared, owner

def declarations(directory):
    """Yields (kind, package, optional, requirement, path directory) of one manifest."""
    manifest = load(directory + '/Cargo.toml')
    for table in [manifest, *manifest.get('target', {}).values()]:
        for kind in ('dependencies', 'build-dependencies', 'dev-dependencies'):
            for key, value in table.get(kind, {}).items():
                value, base = {'version': value} if isinstance(value, str) else value, directory
                if value.get('workspace'):
                    value, base = inherited(directory, key, value)
                path = os.path.normpath(os.path.join(base, value['path'])) if 'path' in value else None
                yield kind, value.get('package', key), value.get('optional', False), value.get('version'), path

def version_of(directory):
    version = load(directory + '/Cargo.toml')['package'].get('version', '0.0.0')
    if isinstance(version, dict):
        return load(os.path.join(workspace_of(directory), 'Cargo.toml'))['workspace']['package']['version']
    return version

def locals_of(root):
    """Maps every path package below the manifests of a workspace to (directory, explicit member)."""
    manifest = load(os.path.join(root, 'Cargo.toml'))
    explicit = {os.path.normpath(os.path.join(root, m)) for m in manifest.get('workspace', {}).get('members', []) if '*' not in m}
    roots = [*explicit, *([root or '.'] if 'package' in manifest else [])]
    pending, seen, found, members = list(roots), set(), {}, []
    while pending:
        directory = pending.pop()
        if directory in seen or not os.path.exists(directory + '/Cargo.toml'):
            continue
        seen.add(directory)
        current = load(directory + '/Cargo.toml')
        if 'package' not in current:
            continue
        name = current['package']['name']
        member = directory in explicit or directory == (root or '.')
        found[name] = (directory, member)
        if directory in roots:
            members.append(name)
        for _, _, _, _, path in declarations(directory):
            if path:
                pending.append(path)
    return found, members

def core(version):
    return tuple(int(part) for part in version.split('-')[0].split('+')[0].split('.'))

def satisfies(version, requirement):
    if not requirement:
        return True
    text = requirement.split(',')[0].strip()
    exact = text.startswith('=')
    want = core(text.lstrip('^=~>< '))
    have = core(version)
    if exact:
        return have[:len(want)] == want
    lead = next((i for i, part in enumerate(want) if part), len(want) - 1)
    return have[:lead + 1] == want[:lead + 1] and have >= want

def identity(block):
    return block['name'], block['version'], block.get('source')

def parse(text):
    document = tomllib.loads(text)
    blocks = {identity(b): b for b in document['package']}
    names = collections.defaultdict(list)
    for key in blocks:
        names[key[0]].append(key)
    for block in blocks.values():
        block['rows'] = []
        for row in block.pop('dependencies', []):
            parts = row.split(' ')
            matches = [k for k in names[parts[0]] if (len(parts) < 2 or k[1] == parts[1]) and (len(parts) < 3 or f'({k[2]})' == parts[2])]
            block['rows'].append(matches[0])
    return document, blocks

def order(key):
    return key[0], core(key[1]), key[1], key[2] or ''

def serialize(text, document, blocks):
    names = collections.Counter(k[0] for k in blocks)
    versions = collections.Counter(k[:2] for k in blocks)
    out = [text[:text.index('[[package]]')].rstrip('\n') + '\n']
    for key in sorted(blocks, key=order):
        block = blocks[key]
        lines = ['[[package]]'] + [f'{field} = "{block[field]}"' for field in ('name', 'version', 'source', 'checksum') if field in block]
        if block['rows']:
            rows = [k[0] if names[k[0]] == 1 else f'{k[0]} {k[1]}' if versions[k[:2]] == 1 else f'{k[0]} {k[1]} ({k[2]})' for k in sorted(set(block['rows']), key=order)]
            lines += ['dependencies = ['] + [f' "{row}",' for row in rows] + [']']
        out.append('\n'.join(lines) + '\n')
    tail = text.find('\n[[patch.unused]]')
    tail = text.find('\n[metadata]') if tail < 0 else tail
    return '\n'.join(out) + (text[tail:] if tail >= 0 else '')

LOCKS = [p for p in git('ls-files', '-z', '--', '*Cargo.lock').split('\0') if p and '🎫️tickets' not in p and os.path.exists(p)]

@functools.cache
def donors():
    """Third-party blocks of every live and committed lock, keyed by identity, with their dependency identities."""
    found = {}
    for path in LOCKS:
        for text in (open(path, encoding='utf-8').read(), git('show', 'HEAD:' + path)):
            if not text:
                continue
            for key, block in parse(text)[1].items():
                if key[2]:
                    found.setdefault(key, block)
    return found

def reconcile(lock):
    root = os.path.dirname(lock)
    text = open(lock, encoding='utf-8').read()
    document, blocks = parse(text)
    canonical = serialize(text, document, blocks)
    if sorted(canonical.splitlines()) != sorted(text.splitlines()):
        raise ValueError('round trip differs')
    local, members = locals_of(root)
    notes = [] if canonical == text else ['~order rows']

    def adopt(key):
        if key in blocks:
            return
        block = dict(donors()[key])
        blocks[key] = block
        notes.append(f'+package {key[0]} {key[1]}')
        for child in block['rows']:
            adopt(child)

    def target(name, requirement, path, source):
        if path:
            key = (name, version_of(path), None)
            if key not in blocks:
                blocks[key] = {'name': name, 'version': key[1], 'rows': []}
                notes.append(f'+package {name} (path)')
            return key
        matches = sorted((k for k in blocks if k[0] == name and k[2] and satisfies(k[1], requirement)), key=order)
        if not matches:
            matches = sorted((k for k in donors() if k[0] == name and satisfies(k[1], requirement)), key=order)
            if not matches:
                raise ValueError(f'no locked or donor package for {name} {requirement} declared by {source}')
            adopt(matches[-1])
        return matches[-1]

    pending = sorted(members, reverse=True)
    done = set()
    while pending:
        name = pending.pop()
        if name in done or name not in local:
            continue
        done.add(name)
        directory, member = local[name]
        key = (name, version_of(directory), None)
        if key not in blocks:
            blocks[key] = {'name': name, 'version': key[1], 'rows': []}
            notes.append(f'+package {name} (path)')
        block = blocks[key]
        declared, required = set(), {}
        for kind, package, optional, requirement, path in declarations(directory):
            if kind == 'dev-dependencies' and not member:
                continue
            declared.add(package)
            if not optional or any(r[0] == package for r in block['rows']):
                required.setdefault(package, (requirement, path))
        for row in [r for r in block['rows'] if r[0] not in declared]:
            block['rows'].remove(row)
            notes.append(f'-row {name} -> {row[0]}')
        have = {r[0] for r in block['rows']}
        for package, (requirement, path) in sorted(required.items()):
            if package not in have:
                block['rows'].append(target(package, requirement, path, directory))
                notes.append(f'+row {name} -> {package}')
        pending += [r[0] for r in block['rows'] if r[2] is None]

    if notes:
        reached, stack = set(), [k for k in blocks if k[2] is None and k[0] in members]
        while stack:
            key = stack.pop()
            if key not in reached:
                reached.add(key)
                stack += blocks[key]['rows']
        for key in [k for k in blocks if k not in reached]:
            del blocks[key]
            notes.append(f'-package {key[0]} {key[1]}')
    return text, serialize(text, document, blocks), notes

write = '--write' in sys.argv
changed = failed = 0
for lock in sorted(LOCKS):
    if ONLY and lock not in ONLY:
        continue
    for attempt in range(3):
        try:
            before, after, notes = reconcile(lock)
        except (OSError, KeyError, IndexError, ValueError, tomllib.TOMLDecodeError) as error:
            failed += 1
            print('FAILED', lock, repr(error))
            break
        if before == after:
            break
        if write:
            if open(lock, encoding='utf-8').read() != before:
                continue
            with open(lock, 'w', encoding='utf-8', newline='') as handle:
                handle.write(after)
        changed += 1
        print(lock)
        for note in notes:
            print('   ', note)
        break
print('changed', changed, 'failed', failed)
