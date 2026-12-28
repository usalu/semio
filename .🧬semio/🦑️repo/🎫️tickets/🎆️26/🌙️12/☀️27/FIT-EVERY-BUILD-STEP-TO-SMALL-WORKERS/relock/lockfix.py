"""🧷️ Proposes the Cargo.lock of a workspace from its manifests, for packages of our own only; Cargo decides whether the proposal is right.
Rules: an optional dependency is carried if it was locked before, and in the wider proposal also if an enabled feature switches it on; a member (listed, or a path dependency inside the workspace folder that belongs to it) carries all its dependencies; any other package carries normal and build dependencies, optional ones only if they were locked before. A needed external package that the lock lacks is a problem, never added."""
import collections, glob, os, re

SECTIONS = ('dependencies', 'build-dependencies', 'dev-dependencies')
field = lambda block, key: (re.search(r'^' + key + r' = "([^"]*)"', block, re.M) or [None, None])[1]
external = lambda block: re.search(r'^source = ', block, re.M) is not None
DEPENDENCIES = re.compile(r'^dependencies = \[\n(.*?)^\]\n', re.M | re.S)


def rows(block):
    """📋️ The dependency strings of one lock block."""
    match = DEPENDENCIES.search(block)
    return re.findall(r'^ "([^"]+)",?$', match[1], re.M) if match else []


def blocks(text):
    """🧱️ Header, package blocks and whatever follows the last block, such as [metadata]."""
    head, *parts = text.split('[[package]]\n')
    tail = ''
    match = parts and re.search(r'\n(\[(?!\[package).*)', parts[-1], re.S)
    if match:
        tail, parts[-1] = parts[-1][match.start() + 1:], parts[-1][:match.start() + 1]
    return head, [part.rstrip('\n') + '\n' for part in parts], tail


def own(text):
    """🏠️ (name, version) of the packages in a lock that have no source, i.e. ours."""
    return {(field(b, 'name'), field(b, 'version')) for b in blocks(text)[1] if not external(b)}


def members(folder, manifest):
    """👥️ Folders of the listed members, globs expanded."""
    found = set()
    for member in manifest.get('workspace', {}).get('members', []):
        path = os.path.join(glob.escape(folder), member)
        found |= {os.path.normpath(p) for p in (glob.glob(path) if '*' in member else [os.path.join(folder, member)])}
    return found


class Tree:
    """🌳️ A folder of manifests and locks; `parse` turns a Cargo.toml path into its parsed table.
    `reads` collects every manifest an answer depended on, also when the answer comes from memory."""

    def __init__(self, root, parse):
        self.root, self.parse, self.reads, self.tables = os.path.normpath(root), parse, set(), {}

    def load(self, path):
        """📖️ The parsed manifest, noted as read."""
        self.reads.add(path)
        return self.parse(path)

    def home(self, folder, manifest):
        """🏡️ The workspace folder that a package's inherited values come from."""
        pointer = manifest.get('package', {}).get('workspace')
        if pointer:
            return os.path.normpath(os.path.join(folder, pointer))
        while len(folder) >= len(self.root):
            path = os.path.join(folder, 'Cargo.toml')
            if os.path.isfile(path) and 'workspace' in self.load(path):
                return folder
            folder = os.path.dirname(folder)

    def table(self, folder):
        """🧠️ `resolve`, once per folder."""
        if folder not in self.tables:
            before, self.reads = self.reads, set()
            try:
                self.tables[folder] = self.resolve(folder), self.reads
            finally:
                self.reads = before | self.reads
        result, reads = self.tables[folder]
        self.reads |= reads
        return result

    def resolve(self, folder):
        """📦️ Name, version and dependencies (name, dev, optional, path, key, features asked for) of the package in a folder."""
        manifest = self.load(os.path.join(folder, 'Cargo.toml'))
        home = self.home(folder, manifest)
        workspace = self.load(os.path.join(home, 'Cargo.toml'))['workspace'] if home else {}
        found = []
        for scope in [manifest, *manifest.get('target', {}).values()]:
            for section in SECTIONS:
                for name, value in scope.get(section, {}).items():
                    value = {'version': value} if isinstance(value, str) else dict(value)
                    base = folder
                    if value.get('workspace'):
                        shared = workspace.get('dependencies', {}).get(name)
                        shared = {'version': shared} if isinstance(shared, str) else dict(shared or {})
                        value = {**shared, **{k: v for k, v in value.items() if k != 'workspace'}, 'features': [*shared.get('features', []), *value.get('features', [])]}
                        base = home
                    path = os.path.normpath(os.path.join(base, value['path'])) if 'path' in value else None
                    asked = [*value.get('features', []), *(['default'] if value.get('default-features', value.get('default_features', True)) else [])]
                    found.append((value.get('package', name), section == 'dev-dependencies', bool(value.get('optional')), path, name, asked))
        version = manifest['package'].get('version', '0.0.0')
        if isinstance(version, dict):
            version = workspace.get('package', {}).get('version', '0.0.0')
        return manifest['package']['name'], version, found

    def joins(self, path, folder, excluded):
        """🤝️ A path dependency inside the workspace folder that belongs to this workspace is a member too."""
        return path.startswith(folder + os.sep) and not any(path == e or path.startswith(e + os.sep) for e in excluded) and os.path.isfile(os.path.join(path, 'Cargo.toml')) and self.home(path, self.load(os.path.join(path, 'Cargo.toml'))) == folder

    def switched(self, folder):
        """🎚️ {package folder: optional dependency keys that enabled features switch on}. Members have all their features on; features unify."""
        manifest = self.load(os.path.join(folder, 'Cargo.toml'))
        excluded = [os.path.normpath(os.path.join(folder, e)) for e in manifest.get('workspace', {}).get('exclude', [])]
        inside = members(folder, manifest) | ({folder} if 'package' in manifest else set())
        on, weak, asked, seen, todo = collections.defaultdict(set), collections.defaultdict(set), set(), set(), []

        def declared(current):
            if not os.path.isfile(os.path.join(current, 'Cargo.toml')):
                return {}, []
            return self.load(os.path.join(current, 'Cargo.toml')).get('features', {}), self.table(current)[2]

        def follow(current, key, path, features):
            if path:
                todo.extend([(path, None), *((path, f) for f in [*features, *weak[current, key]])])

        def switch(current, key):
            if key not in on[current]:
                on[current].add(key)
                for _, dev, optional, path, name, features in declared(current)[1]:
                    if name == key and optional and (not dev or current in inside):
                        follow(current, key, path, features)

        def pass_on(current, key, feature):
            weak[current, key].add(feature)
            for _, dev, optional, path, name, _ in declared(current)[1]:
                if name == key and path and (not optional or key in on[current]) and (not dev or current in inside):
                    todo.append((path, feature))

        todo.extend((current, None) for current in inside)
        while todo:
            current, feature = todo.pop()
            table, dependencies = declared(current)
            if current not in seen:
                seen.add(current)
                for _, dev, optional, path, key, features in dependencies:
                    if path and current in inside and path not in inside and self.joins(path, folder, excluded):
                        inside.add(path)
                        seen.discard(path)
                        todo.append((path, None))
                    if not optional and (not dev or current in inside):
                        follow(current, key, path, features)
                if current in inside:
                    todo.extend((current, f) for f in table)
                    for _, _, optional, _, key, _ in dependencies:
                        if optional:
                            switch(current, key)
            if feature is None or (current, feature) in asked:
                continue
            asked.add((current, feature))
            optionals = {key for _, _, optional, _, key, _ in dependencies if optional}
            if feature not in table:
                if feature in optionals:
                    switch(current, feature)
                continue
            for item in table[feature]:
                if item.startswith('dep:'):
                    switch(current, item[4:])
                elif '/' in item:
                    key, wanted = item.split('/', 1)
                    if not key.endswith('?') and key in optionals:
                        switch(current, key)
                        if key in table:
                            todo.append((current, key))
                    pass_on(current, key.rstrip('?'), wanted)
                else:
                    todo.append((current, item))
        return on

    def propose(self, folder, before, focus=(), wide=False):
        """🔮️ For the workspace in `folder` whose lock is `before`: the one-line change for the packages named in `focus` (None when that cannot be),
        the full proposal, and the problems that forbid the full one. `wide` also carries the optional dependencies that features switch on."""
        manifest = self.load(os.path.join(folder, 'Cargo.toml'))
        head, parts, tail = blocks(before)
        old = {field(b, 'name'): b for b in parts if not external(b)}
        foreign = collections.defaultdict(list)
        for part in parts:
            if external(part):
                foreign[field(part, 'name')].append(part)
        workspace = manifest.get('workspace', {})
        inside = members(folder, manifest) | ({folder} if 'package' in manifest else set())
        excluded = [os.path.normpath(os.path.join(folder, e)) for e in workspace.get('exclude', [])]
        problems, new, todo, seen = [], {}, sorted(inside), set()
        switched = self.switched(folder) if wide else {}
        while todo:
            current = todo.pop()
            if current in seen:
                continue
            seen.add(current)
            if not os.path.isfile(os.path.join(current, 'Cargo.toml')):
                problems.append('missing manifest ' + os.path.relpath(current, self.root))
                continue
            name, version, dependencies = self.table(current)
            was = {row.split(' ')[0]: row for row in rows(old.get(name, ''))}
            want = {}
            for dependency, dev, optional, path, key, _ in dependencies:
                if current not in inside and (dev or optional and dependency not in was and key not in switched.get(current, ())):
                    continue
                want[dependency] = path
                if path:
                    if current in inside and path not in inside and self.joins(path, folder, excluded):
                        inside.add(path)
                        seen.discard(path)
                    todo.append(path)
                elif dependency not in foreign:
                    problems.append(f'external package {dependency} is new for this lock (needed by {name})')
            row = []
            for dependency, path in want.items():
                if dependency not in was and path is None and len(foreign.get(dependency, [])) > 1:
                    problems.append(f'{name} needs {dependency}, of which several versions are locked')
                row.append(was.get(dependency, dependency))
            block = f'name = "{name}"\nversion = "{version}"\n' + ('dependencies = [\n' + ''.join(f' "{x}",\n' for x in sorted(set(row))) + ']\n' if row else '')
            if new.get(name, block) != block:
                problems.append('two packages named ' + name)
            new[name] = block
        use = collections.deque(x for b in new.values() for x in rows(b))
        live = set()
        while use:
            wanted = use.popleft().split(' ')
            for part in foreign.get(wanted[0], []):
                key = (wanted[0], field(part, 'version'))
                if key not in live and (len(wanted) == 1 or wanted[1] == key[1]):
                    live.add(key)
                    use.extend(rows(part))
        kept = [p for group in foreign.values() for p in group if (field(p, 'name'), field(p, 'version')) in live]
        order = lambda b: (field(b, 'name'), [(0, int(t), '') if t.isdigit() else (1, 0, t) for t in re.split(r'[.+-]', field(b, 'version'))])
        full = head + '\n'.join('[[package]]\n' + b for b in sorted([*new.values(), *kept], key=order)) + ('\n' + tail if tail else '')
        if sorted(p for p in parts if external(p)) != sorted(kept):
            problems.append('external packages would change: ' + ', '.join(sorted(field(p, 'name') for p in parts if external(p) and p not in kept)[:4]))
        complete = not any(p.startswith('missing manifest') for p in problems)
        roots = set(new) - {r.split(' ')[0] for b in new.values() for r in rows(b)}
        return one_line(before, new, focus, roots) if complete else None, smallest(before, full), problems


def rewrite(before, lists):
    """🖊️ `before` with the dependency lists of the named own packages replaced; every other byte stays."""
    head, *parts = before.split('[[package]]\n')
    for index, part in enumerate(parts):
        name = field(part, 'name')
        if external(part) or name not in lists or set(rows(part)) == set(lists[name]):
            continue
        section = 'dependencies = [\n' + ''.join(f' "{x}",\n' for x in sorted(lists[name])) + ']\n' if lists[name] else ''
        if DEPENDENCIES.search(part):
            parts[index] = DEPENDENCIES.sub(lambda _: section, part, count=1)
        else:
            parts[index] = re.sub(r'\A((?:(?:name|version) = .*\n)+)', lambda m: m[1] + section, part)
    return '[[package]]\n'.join([head, *parts])


def one_line(before, new, focus, roots):
    """1️⃣ Only the lists of the changed packages, when every added name is already locked and nothing is left without a user."""
    parts = blocks(before)[1]
    lists = {name: rows(new[name]) for name in focus if name in new}
    present = {field(b, 'name') for b in parts}
    old = {field(b, 'name'): set(rows(b)) for b in parts if not external(b)}
    if not lists or any(name not in old or field(new[name], 'version') not in {field(b, 'version') for b in parts if field(b, 'name') == name} for name in lists):
        return None
    if any(row.split(' ')[0] not in present for name in lists for row in set(lists[name]) - old[name]):
        return None
    used = {row.split(' ')[0] for b in parts for row in (lists.get(field(b, 'name'), rows(b)) if not external(b) else rows(b))}
    if any(row.split(' ')[0] not in used | roots for name in lists for row in old[name] - set(lists[name])):
        return None
    return rewrite(before, lists)


def smallest(before, full):
    """✂️ When only dependency lists of packages that are already there differ, changes exactly those lines of `before`."""
    identity = lambda b: (field(b, 'name'), field(b, 'version'), field(b, 'source'))
    wanted = {identity(b): b for b in blocks(full)[1]}
    present = [identity(b) for b in blocks(before)[1]]
    if len(present) != len(set(present)) or set(present) != set(wanted):
        return full
    return rewrite(before, {key[0]: rows(block) for key, block in wanted.items() if key[2] is None})
