from pathlib import Path
import hashlib, json, tomllib

root = Path.cwd()
ticket = Path(__file__).parent
stage = ticket / '🗑️generated/ac'
objects = {}
deleted = set()
for descriptor in sorted(stage.glob('*/stage.json')):
    data = json.loads(descriptor.read_text())
    for path in data.get('deletes', []):
        if path in objects or path in deleted: raise ValueError('duplicate path ' + path)
        deleted.add(path)
    for path, digest in data.get('objects', {}).items():
        if path in objects or path in deleted: raise ValueError('duplicate path ' + path)
        objects[path] = (descriptor.parent / 'objects' / digest, digest)

def get(path):
    name = str(path)
    if name in deleted: return None
    if name in objects:
        file, digest = objects[name]
        content = file.read_bytes()
        if hashlib.sha256(content).hexdigest() != digest: raise ValueError('object digest ' + name)
        return content
    try: return (root / path).read_bytes()
    except FileNotFoundError: return None

def document(path):
    data = get(path)
    return None if data is None else tomllib.loads(data.decode())

def workspace(path, data):
    if isinstance(data.get('workspace'), dict): return path, data
    explicit = data.get('package', {}).get('workspace')
    if explicit:
        candidate = Path(__import__('os').path.normpath(str(path.parent / explicit / 'Cargo.toml')))
        value = document(candidate)
        return (candidate, value) if value and isinstance(value.get('workspace'), dict) else (candidate, None)
    for parent in path.parents:
        candidate = parent / 'Cargo.toml'
        if candidate == path: continue
        value = document(candidate)
        if value and isinstance(value.get('workspace'), dict): return candidate, value
    return None, None

def dependency_tables(data):
    for key in ('dependencies', 'dev-dependencies', 'build-dependencies'):
        yield key, data.get(key, {})
    for target, row in data.get('target', {}).items():
        for key in ('dependencies', 'dev-dependencies', 'build-dependencies'):
            yield 'target.' + target + '.' + key, row.get(key, {})

manifests = sorted(Path(path) for path in objects if path.endswith('/Cargo.toml') or path == 'Cargo.toml')
issues, unresolved, checked, path_checked = [], [], 0, 0
for path in manifests:
    try:
        data = document(path)
        if not isinstance(data.get('package'), dict): continue
        wpath, ws = workspace(path, data)
        inherited = [(table, name) for table, rows in dependency_tables(data) for name, value in rows.items() if isinstance(value, dict) and value.get('workspace') is True]
        if inherited and ws is None:
            unresolved.append({'manifest': str(path), 'workspace': str(wpath) if wpath else None})
            continue
        declared = ws['workspace'].get('dependencies', {}) if ws else {}
        if inherited: checked += 1
        for table, name in inherited:
            if name not in declared: issues.append({'manifest': str(path), 'workspace': str(wpath), 'table': table, 'name': name})
        for table, rows in dependency_tables(data):
            for name, spec in rows.items():
                if not isinstance(spec, dict): continue
                inherited_spec = spec.get('workspace') is True
                actual = declared.get(name) if inherited_spec else spec
                if not isinstance(actual, dict) or not isinstance(actual.get('path'), str): continue
                base = wpath.parent if inherited_spec else path.parent
                target = Path(__import__('os').path.normpath(str(base / actual['path'] / 'Cargo.toml')))
                target_doc = document(target)
                path_checked += 1
                target_name = target_doc.get('package', {}).get('name') if target_doc else None
                expected = actual.get('package', name)
                if target_name != expected: issues.append({'manifest': str(path), 'table': table, 'name': name, 'target': str(target), 'expectedPackage': expected, 'actualPackage': target_name})
    except (ValueError, KeyError, TypeError) as error:
        unresolved.append({'manifest': str(path), 'error': str(error)})
print(json.dumps({'stagedManifestCount': len(manifests), 'withInheritedDependenciesChecked': checked, 'localPathDependenciesChecked': path_checked, 'missing': issues, 'unresolved': unresolved}, ensure_ascii=False))
