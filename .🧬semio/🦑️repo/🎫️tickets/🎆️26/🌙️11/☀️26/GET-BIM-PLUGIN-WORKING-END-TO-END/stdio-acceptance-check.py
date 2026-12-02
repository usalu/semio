from pathlib import Path
import hashlib, json, re, tomllib

root = Path.cwd()
component = root / '🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim'
manifest = tomllib.loads((component / '📦️packages/🦀️rust/Cargo.toml').read_text())
lock = tomllib.loads((root / '🌎️hub/Cargo.lock').read_text())
package = next(row for row in lock['package'] if row['name'] == manifest['package']['name'])
expected = set(manifest['dependencies']) | set(manifest['dev-dependencies'])
assert expected == {name.split()[0] for name in package['dependencies']}
descriptor = json.loads((component / '🧩️component/🔣️.json').read_text())
apps = descriptor['manifest']['apps']
assert len(apps) == 14 and len({app['id'] for app in apps}) == 14
for app in apps:
    dialect = app['dialect']
    prefix = f"{dialect['artifactKind']}@{dialect['standard']}/{dialect['subset']}"
    assert {prefix + '#editor', prefix + '#viewer'} <= {item['id'] for item in apps}
assert all(item['owner'] == 'stdio' for item in descriptor['manifest']['hostedArtifactKinds'])
assert {row['onArtifactKind']['kind'] for row in descriptor['activationEvents']} == {'s.stdio.ifc', 's.stdio.bcf'}
samples = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏛️official'
contract = json.loads((samples / '🔣️.json').read_text())
for row in contract['samples']:
    raw = (samples / row['file']).read_bytes()
    assert len(raw) == row['bytes'] and hashlib.sha256(raw).hexdigest() == row['sha256']
    text = raw.decode('utf-8')
    assert re.search(r"FILE_SCHEMA\s*\(\s*\(\s*'IFC4'\s*\)\s*\)\s*;", text, re.I)
    code = re.sub(r"/\*.*?\*/|'(?:''|[^'])*'", '', text, flags=re.S)
    ids = re.findall(r'#(\d+)\s*=', code)
    assert len(ids) == len(set(ids)) == row['entityCount']
    refs = set(re.findall(r'#(\d+)\b(?!\s*=)', code))
    assert refs <= set(ids), (row['file'], refs - set(ids))
    print(row['file'], 'bytes', len(raw), 'entities', len(ids), 'references', len(refs))
print('descriptor apps 14; hub lock matches direct dependencies')
