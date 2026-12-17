from pathlib import Path
import hashlib, io, json, tarfile

base=Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798')
choices={'🔣️.json':'1796962172309-000008-g1-server','🟦️.ts':'1796962172309-000010-g1-server','🛰️.proto':'1796962172309-000011-g1-server','🔗️.graphql':'1796962172309-000009-g1-server','🦀️.rs':'1796989241767-000000-g1-server'}
paths={name:next(base.rglob('🧬️schema/🔺️diff/'+name)) for name in choices}
current={name:path.read_bytes() for name,path in paths.items()}
stamps={name:path.stat().st_mtime_ns for name,path in paths.items()}
expected={'🔣️.json':'139193e881','🟦️.ts':'7a776229ae','🛰️.proto':'67f8f9bc5c','🔗️.graphql':'abf5e66296','🦀️.rs':'39ee72d9ff'}
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
assert all(hashlib.sha256(current[k]).hexdigest().startswith(expected[k]) for k in paths)
texts={name:(Path('.cache/f/lost')/choices[name]/path).read_text() for name,path in paths.items()}
for name in ('🛰️.proto','🔗️.graphql'):
    texts[name]=''.join(line for line in texts[name].splitlines(keepends=True) if 'ventilation_effectiveness' not in line and 'ventilationEffectiveness' not in line and 'VentilationEffectiveness' not in line)
old=json.loads(current['🔣️.json']);new=json.loads(texts['🔣️.json'])
names={'envelopePressureTest','clearEnvelopePressureTest','siteWind','clearSiteWind','steadyPressure','clearSteadyPressure'}
assert set(new['properties'])-set(old['properties'])==names
assert {k:v for k,v in new['properties'].items() if k not in names}==old['properties']
backup=Path('/Users/ueli/.cache/semio-norms-custody/din16798-diff-pre-recovery-20261213T2047Z.tar.gz');assert not backup.exists()
with tarfile.open(backup,'w:gz') as destination:
    for name,path in paths.items():
        data=current[name];info=tarfile.TarInfo(str(path));info.size=len(data);info.mtime=path.stat().st_mtime;destination.addfile(info,io.BytesIO(data))
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
assert all(path.read_bytes()==current[name] and path.stat().st_mtime_ns==stamps[name] for name,path in paths.items())
for name,path in paths.items():path.write_text(texts[name])
print('restored',len(paths),'diff files; backup',backup)
