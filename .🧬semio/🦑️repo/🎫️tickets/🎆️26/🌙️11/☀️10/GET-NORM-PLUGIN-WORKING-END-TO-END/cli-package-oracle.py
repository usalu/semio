import json, pathlib, re, sqlite3, tomllib

root = pathlib.Path.cwd()
cases = json.loads(pathlib.Path(__file__).with_name('cli-package-cases.json').read_text())
workspace = tomllib.loads((root / 'Cargo.toml').read_text())
lock = tomllib.loads((root / 'Cargo.lock').read_text())
db = sqlite3.connect(':memory:')
db.execute('create table locks(name text, version text, dependencies text)')
db.executemany('insert into locks values(?,?,?)', [(p['name'], p['version'], json.dumps(sorted(p.get('dependencies', [])))) for p in lock['package']])
for case in cases:
    base = root / case['path']
    manifest = tomllib.loads((base / 'Cargo.toml').read_text())
    package = manifest['package']
    assert case['path'] in workspace['workspace']['members']
    assert package['name'] == case['name']
    assert (base / manifest['lib']['path']).is_file()
    build = base / 'build.rs'
    if build.is_file():
        for path in re.findall(r'include_str!\("([^\"]+)"\)', build.read_text()):
            assert (base / path).is_file(), path
    deps = dict(manifest.get('dependencies', {})) | dict(manifest.get('build-dependencies', {}))
    assert sorted(deps) == case['dependencies']
    for name, spec in deps.items():
        if isinstance(spec, dict) and 'path' in spec:
            dependency = tomllib.loads((base / spec['path'] / 'Cargo.toml').read_text())
            assert dependency['package']['name'] == name
    rows = db.execute('select version, dependencies from locks where name=?', (case['name'],)).fetchall()
    assert rows == [(package['version'], json.dumps(case['dependencies']))]
print('both authored package graphs match the workspace and lock')
