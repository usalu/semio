from pathlib import Path
import hashlib, io, json, tarfile

base = Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798')
snapshot_rs = next(base.rglob('🧬️schema/📸️snapshot/🦀️.rs'))
snapshot_json = next(base.rglob('🧬️schema/📸️snapshot/🔣️.json'))
aggregate_rs = next(base.rglob('🧬️schema/🦀️.rs'))
aggregate_json = next(base.rglob('🧬️schema/🔣️.json'))
lost = Path('.cache/f/lost')
archive = Path('/Users/ueli/.cache/semio-norms-custody/g1-m08-working-tree-20261213T175608Z.tar.gz')
with tarfile.open(archive, 'r:gz') as source:
    old_rs = source.extractfile(str(snapshot_rs)).read().decode()
    old_json = json.load(source.extractfile(str(snapshot_json)))
prior_rs = (lost / '1796954459014-000014-g1-server' / aggregate_rs).read_text()
prior_json = (lost / '1796954459014-000016-g1-server' / aggregate_json).read_text()

current = {path: path.read_bytes() for path in (snapshot_rs, snapshot_json, aggregate_rs, aggregate_json)}
stamps = {path: path.stat().st_mtime_ns for path in current}
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
assert hashlib.sha256(current[snapshot_rs]).hexdigest().startswith('494a977e5531')
assert hashlib.sha256(current[snapshot_json]).hexdigest().startswith('4718c3b3ff7f')
assert hashlib.sha256(current[aggregate_rs]).hexdigest().startswith('ca7944fc0d')
assert hashlib.sha256(current[aggregate_json]).hexdigest().startswith('634ec40af5')

live_rs = current[snapshot_rs].decode()
start = '    pub night_setback_k: f64,\n'
end = '\nimpl Default for Din16798Snapshot {'
assert live_rs.count(start) == old_rs.count(start) == 1
live_end, old_end = live_rs.index(end), old_rs.index(end)
live_start, old_start = live_rs.index(start) + len(start), old_rs.index(start) + len(start)
assert live_rs[live_start:live_end] == '}\n'
live_rs = live_rs[:live_start] + old_rs[old_start:old_end] + live_rs[live_end:]
for number in ('4.0', '3.0', '1.0'):
    anchor = f'            night_setback_k: {number},\n'
    assert live_rs.count(anchor) == 1
    live_rs = live_rs.replace(anchor, anchor + '            envelope_pressure_test: None,\n            site_wind: None,\n            steady_pressure: None,\n')

live_schema = current[snapshot_json].decode()
names = ('envelopePressureTest', 'siteWind', 'steadyPressure')
defs = ('EnvelopePressureTestEvidence', 'SiteWindEvidence', 'SteadyPressureEvidence', 'SteadyPressurePath')
parsed = json.loads(live_schema)
assert all(name not in parsed['properties'] for name in names)
assert all(name not in parsed['$defs'] for name in defs)
def fragment(name, value, indent):
    rendered = json.dumps(value, ensure_ascii=False, indent=2)
    return ' ' * indent + json.dumps(name) + ': ' + rendered.replace('\n', '\n' + ' ' * indent)
anchor = '    "nightSetbackK": {\n      "type": "number"\n    }\n  },\n  "$defs": {'
assert live_schema.count(anchor) == 1
replacement = '    "nightSetbackK": {\n      "type": "number"\n    },\n' + ',\n'.join(fragment(n, old_json['properties'][n], 4) for n in names) + '\n  },\n  "$defs": {\n' + ',\n'.join(fragment(n, old_json['$defs'][n], 4) for n in defs) + ','
live_schema = live_schema.replace(anchor, replacement)
updated = json.loads(live_schema)
assert all(updated['properties'][n] == old_json['properties'][n] for n in names)
assert all(updated['$defs'][n] == old_json['$defs'][n] for n in defs)

before = json.loads(current[aggregate_json])
after = json.loads(prior_json)
assert set(after['properties']) - set(before['properties']) == set(names)
assert {k:v for k,v in after['properties'].items() if k not in names} == before['properties']
assert current[aggregate_rs].decode().count('pub night_setback_k: f64,') == 1
backup = Path('/Users/ueli/.cache/semio-norms-custody/din16798-model-pre-recovery-20261213T2044Z.tar.gz')
assert not backup.exists()
with tarfile.open(backup, 'w:gz') as destination:
    for path, data in current.items():
        info = tarfile.TarInfo(str(path)); info.size = len(data); info.mtime = path.stat().st_mtime
        destination.addfile(info, io.BytesIO(data))
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
assert all(path.read_bytes() == data and path.stat().st_mtime_ns == stamps[path] for path, data in current.items())
for path, text in ((snapshot_json, live_schema), (aggregate_json, prior_json), (snapshot_rs, live_rs), (aggregate_rs, prior_rs)):
    path.write_text(text)
print('restored', len(current), 'model/schema files; backup', backup)
