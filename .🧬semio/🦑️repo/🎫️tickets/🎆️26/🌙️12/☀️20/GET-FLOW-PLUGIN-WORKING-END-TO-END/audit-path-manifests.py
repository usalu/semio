import glob
import pathlib
import tomllib

root = pathlib.Path.cwd()
queue = [root / 'Cargo.toml', root / '🧰️framework/Cargo.toml']
seen = set()
missing = []
while queue:
    path = queue.pop()
    if path in seen:
        continue
    seen.add(path)
    if not path.is_file():
        missing.append((None, path))
        continue
    try:
        data = tomllib.loads(path.read_text())
    except (OSError, tomllib.TOMLDecodeError) as error:
        print('PARSE', path.relative_to(root), error)
        continue
    workspace = data.get('workspace', {})
    for member in workspace.get('members', []):
        matches = glob.glob(str(path.parent / member))
        if not matches and not any(c in member for c in '*?['):
            missing.append((path, path.parent / member / 'Cargo.toml'))
        queue.extend(pathlib.Path(item) / 'Cargo.toml' for item in matches)
    def walk(value):
        if isinstance(value, dict):
            if isinstance(value.get('path'), str):
                target = (path.parent / value['path']).resolve() / 'Cargo.toml'
                if target.is_file():
                    queue.append(target)
                else:
                    missing.append((path, target))
            for child in value.values():
                walk(child)
        elif isinstance(value, list):
            for child in value:
                walk(child)
    for key in ('dependencies', 'dev-dependencies', 'build-dependencies', 'target'):
        walk(data.get(key, {}))
    walk(workspace.get('dependencies', {}))
print('SCANNED', len(seen))
for origin, target in sorted(set(missing), key=lambda row: str(row[1])):
    print('MISSING', origin.relative_to(root) if origin else '-', target.relative_to(root) if target.is_relative_to(root) else target)
