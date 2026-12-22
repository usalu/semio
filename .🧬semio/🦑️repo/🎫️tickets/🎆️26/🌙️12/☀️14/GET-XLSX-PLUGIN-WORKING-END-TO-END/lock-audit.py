"""🔒 Lists manifest dependencies that the Cargo.lock of each workspace does not record; reads only."""
import functools, os, subprocess, sys, tomllib

@functools.cache
def load(path):
    with open(path, 'rb') as handle:
        return tomllib.load(handle)

@functools.cache
def workspace_of(directory):
    while directory:
        manifest = directory + '/Cargo.toml'
        if os.path.exists(manifest) and 'workspace' in load(manifest):
            return directory
        directory = os.path.dirname(directory)
    return ''

def declared(manifest, dev):
    kinds = ['dependencies', 'build-dependencies'] + (['dev-dependencies'] if dev else [])
    for table in [manifest, *manifest.get('target', {}).values()]:
        for kind in kinds:
            yield from table.get(kind, {}).items()

def audit(root):
    locked = {}
    for package in load(os.path.join(root, 'Cargo.lock'))['package']:
        locked.setdefault(package['name'], []).append(package)
    manifest = load(os.path.join(root, 'Cargo.toml'))
    members = {os.path.normpath(os.path.join(root, m)) for m in manifest.get('workspace', {}).get('members', []) if '*' not in m}
    pending, seen, found = [*members, *([root or '.'] if 'package' in manifest else [])], set(), []
    while pending:
        directory = pending.pop()
        if directory in seen or not os.path.exists(directory + '/Cargo.toml'):
            continue
        seen.add(directory)
        current = load(directory + '/Cargo.toml')
        if 'package' not in current:
            continue
        name, owner = current['package']['name'], workspace_of(directory)
        shared = load(os.path.join(owner, 'Cargo.toml')).get('workspace', {}).get('dependencies', {})
        required = set()
        for key, value in declared(current, directory in members):
            base = directory
            if isinstance(value, dict) and value.get('optional'):
                continue
            if isinstance(value, dict) and value.get('workspace'):
                value, base = shared.get(key, {}), owner
            required.add(value.get('package', key) if isinstance(value, dict) else key)
            if isinstance(value, dict) and 'path' in value:
                pending.append(os.path.normpath(os.path.join(base, value['path'])))
        if name not in locked:
            found.append(f'unlocked {name}')
            continue
        have = {row.split()[0] for package in locked[name] for row in package.get('dependencies', [])}
        found += [f'{name} -> {row}' for row in sorted(required - have)]
    return found

listing = subprocess.run(['git', '--no-optional-locks', 'ls-files', '-z', '--', '*Cargo.lock'], capture_output=True, text=True, check=True).stdout
total = 0
for lock in sorted(path for path in listing.split('\0') if path and '🎫️tickets' not in path and os.path.exists(path)):
    try:
        rows = audit(os.path.dirname(lock))
    except (OSError, KeyError, tomllib.TOMLDecodeError) as error:
        rows = [f'unreadable: {error}']
    if rows:
        total += 1
        print(lock, len(rows))
        for row in rows[: int(sys.argv[1]) if len(sys.argv) > 1 else 6]:
            print('   ', row)
print('stale workspaces', total)
