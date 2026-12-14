import pathlib, tomllib
root = pathlib.Path.cwd()
manifest = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📨️emission/📦️packages/🦀️rust/Cargo.toml'
data = tomllib.loads(manifest.read_text())
name = 'semio-plugin-window-transient'
assert (manifest.parent / data['dependencies'][name]['path'] / 'Cargo.toml').is_file()
for path in ('Cargo.lock', '✏️s/Cargo.lock', '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.lock', '🌎️hub/Cargo.lock'):
    packages = tomllib.loads((root / path).read_text())['package']
    owner = [p for p in packages if p['name'] == data['package']['name']]
    dep = [p for p in packages if p['name'] == name]
    assert len(owner) == len(dep) == 1 and name in owner[0]['dependencies'], path
print('all four lockfiles bind the exact window-transient package')
