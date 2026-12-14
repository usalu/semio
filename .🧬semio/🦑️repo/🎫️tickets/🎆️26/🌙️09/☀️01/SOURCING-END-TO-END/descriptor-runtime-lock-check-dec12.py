from pathlib import Path
import tomllib
root = Path.cwd()
manifest = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter/🏃️runtime/📦️packages/🦀️rust/Cargo.toml'
with manifest.open('rb') as f: package = tomllib.load(f)
names = {'semio-framework-kernel','semio-framework-kernel-identity','semio-framework-io-sqlite-snapshot'}
deps = package['dependencies']
assert 'semio-framework' not in deps
for name in names:
    with (manifest.parent / deps[name]['path'] / 'Cargo.toml').open('rb') as f: target = tomllib.load(f)
    assert (target['package']['name'],target['package']['version']) == (name,'0.1.0')
for path in [root/'Cargo.lock',root/'🧰️framework/Cargo.lock']:
    with path.open('rb') as f: lock = tomllib.load(f)
    for name in names | {'semio-plugin-interpreter-runtime'}:
        matches = [p for p in lock['package'] if p['name']==name]
        assert len(matches)==1 and matches[0]['version']=='0.1.0' and 'source' not in matches[0]
    runtime = next(p for p in lock['package'] if p['name']=='semio-plugin-interpreter-runtime')
    assert names <= set(runtime['dependencies']) and 'semio-framework' not in runtime['dependencies']
print('runtime path and lock identities passed')
