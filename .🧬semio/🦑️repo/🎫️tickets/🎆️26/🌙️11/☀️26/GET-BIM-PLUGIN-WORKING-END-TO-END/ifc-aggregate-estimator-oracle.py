import hashlib, json, math, os, sys
from pathlib import Path
fixture = json.loads(Path(__file__).with_name('ifc-aggregate-estimator-fixture.json').read_text())
base = Path(sys.argv[1]) / fixture['aggregateRoot']
def digest(data): return hashlib.sha256(data).hexdigest()
old = (base / fixture['oldSource']).read_bytes()
manifest = (base / fixture['manifest']).read_bytes()
schema = (base / fixture['schema']).read_bytes()
assert digest(old) == fixture['sha256']['oldSource']
assert digest(manifest) == fixture['sha256']['oldManifest']
assert digest(schema) == fixture['sha256']['schema']
assert old.count(b'include_str!("\xf0\x9f\x93\x9c\xef\xb8\x8fartifact-definition.json")') == 1
assert manifest.count('path = "../../🦀️.rs"'.encode()) == 1
new = old.replace('include_str!("📜️artifact-definition.json")'.encode(), 'include_str!("../../📜️artifact-definition.json")'.encode())
new_manifest = manifest.replace('path = "../../🦀️.rs"'.encode(), 'path = "🦀️.rs"'.encode())
assert digest(new) == fixture['sha256']['newSource']
assert digest(new_manifest) == fixture['sha256']['newManifest']
assert not (base / fixture['newSource']).exists()
assert ((base / fixture['newSource']).parent / '../../📜️artifact-definition.json').resolve() == (base / fixture['schema']).resolve()
rows = []
for directory, dirs, files in os.walk(base):
    dirs[:] = [name for name in dirs if name not in {'target','node_modules','dist','.git'}]
    for name in files:
        if name.endswith('.rs'):
            data = (Path(directory) / name).read_bytes()
            rows.append((len(data),data.count(b'\n')))
assert len(rows) < 4000
before = {'files':len(rows),'lines':sum(v[1] for v in rows),'bytes':sum(v[0] for v in rows)}
package = (base / fixture['newSource']).parent
existing = [p for p in package.rglob('*.rs') if p.is_file()]
assert not existing
policy=fixture['policy']
def estimate(lines):return math.ceil(max(policy['floorBytes'],math.ceil(policy['coldBaseBytes']+policy['coldBytesPerKloc']*lines/1000))/(1<<20))
before['coldMibCeil']=estimate(before['lines'])
after={'files':1,'lines':new.count(b'\n'),'bytes':len(new),'coldMibCeil':estimate(new.count(b'\n'))}
assert before == fixture['before'], (before,fixture['before'])
assert after == fixture['after'], (after,fixture['after'])
print(json.dumps({'before':before,'after':after,'schemaSha256':digest(schema)},sort_keys=True))
