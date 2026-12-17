from pathlib import Path
import tomllib
root = Path('✏️s/🔌️plugins/📕️norm')
packages = {}
for path in root.rglob('Cargo.toml'):
    doc = tomllib.loads(path.read_text())
    package = doc.get('package', {})
    if 'name' not in package:
        continue
    name = package['name']
    if name in packages:
        raise AssertionError(('duplicate', name))
    deps = set()
    for key, value in doc.get('dependencies', {}).items():
        deps.add(value.get('package', key) if isinstance(value, dict) else key)
    packages[name] = deps
targets = {'semio-s-artifact-norm-en1993-mut-general-cases', 'semio-s-artifact-norm-en1993-mut-general-materials'}
for origin in ['semio-s-artifact-norm-en1993-diff', 'semio-s-artifact-norm-en1993-model', 'semio-s-plugin-norm-compliance']:
    seen, todo = set(), [origin]
    while todo:
        name = todo.pop()
        if name in seen:
            continue
        seen.add(name)
        todo.extend(packages.get(name, set()) - seen)
    assert not (seen & targets), (origin, seen & targets)
    print(origin, 'reachable normal dependencies', len(seen), 'without either group')
