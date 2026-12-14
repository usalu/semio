import pathlib, tomllib
root = pathlib.Path.cwd()
manifest = root / '🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔄️native/📦️packages/🦀️rust/Cargo.toml'
package = tomllib.loads(manifest.read_text())
for name in ('semio-framework-hash', 'serde_json'):
    assert package.get('build-dependencies', {}).get(name) == package['dependencies'][name], name
assert (manifest.parent / package['build-dependencies']['semio-framework-hash']['path'] / 'Cargo.toml').is_file()
lock = tomllib.loads((root / 'Cargo.lock').read_text())
row = next(row for row in lock['package'] if row['name'] == package['package']['name'])
assert {'semio-framework-hash', 'serde_json'} <= set(row['dependencies'])
for name in ('semio-framework-hash', 'serde_json'):
    assert len([row for row in lock['package'] if row['name'] == name]) == 1, name
print('build dependency identities, exact local path and existing lock closure agree')
