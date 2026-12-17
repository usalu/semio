from pathlib import Path
import hashlib, io, json, tarfile

base = Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798')
paths = {name: next(base.rglob('🧬️schema/' + name)) for name in ('📸️snapshot/🟦️.ts','📸️snapshot/🛰️.proto','📸️snapshot/🔗️.graphql','🛰️.proto','🔗️.graphql')}
archive = Path('/Users/ueli/.cache/semio-norms-custody/g1-m08-working-tree-20261213T175608Z.tar.gz')
with tarfile.open(archive, 'r:gz') as source:
    old = {name: source.extractfile(str(path)).read().decode() for name, path in paths.items() if name.startswith('📸️snapshot/')}
lost = Path('.cache/f/lost')
old['🛰️.proto'] = (lost / '1796954459014-000018-g1-server' / paths['🛰️.proto']).read_text()
old['🔗️.graphql'] = (lost / '1796954459014-000017-g1-server' / paths['🔗️.graphql']).read_text()
current = {name: path.read_bytes() for name, path in paths.items()}
stamps = {name: path.stat().st_mtime_ns for name, path in paths.items()}
expected = {'📸️snapshot/🟦️.ts':'f983d61f90', '📸️snapshot/🛰️.proto':'38528d3677', '📸️snapshot/🔗️.graphql':'0113d0d44b', '🛰️.proto':'7a18c82577', '🔗️.graphql':'5ca2190e73'}
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
assert all(hashlib.sha256(current[k]).hexdigest().startswith(expected[k]) for k in paths)
texts = {name:data.decode() for name,data in current.items()}
ts = texts['📸️snapshot/🟦️.ts']; prior = old['📸️snapshot/🟦️.ts']
anchor = 'export interface Din16798Snapshot {'
defs = prior[prior.index('export interface EnvelopePressureTestEvidence'):prior.index(anchor)]
assert ts.count(anchor) == 1 and 'export interface EnvelopePressureTestEvidence' not in ts
ts = ts.replace(anchor, defs + anchor)
field = '  nightSetbackK: number;\n'; assert ts.count(field)==1
ts = ts.replace(field, field + '  envelopePressureTest: EnvelopePressureTestEvidence | null;\n  siteWind: SiteWindEvidence | null;\n  steadyPressure: SteadyPressureEvidence | null;\n')
readers = '\n'.join(line for line in prior.splitlines() if line.startswith(('export const parseEnvelopePressureTestEvidence:', 'export const parseSiteWindEvidence:', 'export const parseSteadyPressurePath:', 'export const parseSteadyPressureEvidence:'))) + '\n'
assert readers.count('export const ') == 4
anchor = 'export const parseDin16798Snapshot:'; assert ts.count(anchor)==1
ts = ts.replace(anchor, readers + anchor)
needle = 'nightSetbackK: normWireRequired(normWireNumber) });'; assert ts.count(needle)==1
ts = ts.replace(needle, 'nightSetbackK: normWireRequired(normWireNumber), envelopePressureTest: normWireDefault(normWireNullable(normWireRef(() => parseEnvelopePressureTestEvidence)), () => null), siteWind: normWireDefault(normWireNullable(normWireRef(() => parseSiteWindEvidence)), () => null), steadyPressure: normWireDefault(normWireNullable(normWireRef(() => parseSteadyPressureEvidence)), () => null) });')
texts['📸️snapshot/🟦️.ts']=ts
for name in ('📸️snapshot/🛰️.proto','📸️snapshot/🔗️.graphql'):
    s=texts[name];prior=old[name];marker='message Din16798Zone {' if name.endswith('.proto') else 'type Din16798Zone {'
    prefix=prior[:prior.index(marker)]
    if name.endswith('.proto'):
        assert s.startswith('syntax = "proto3";\n') and prefix.startswith('syntax = "proto3";\n')
        s=prefix+s[len('syntax = "proto3";\n'):]
        needle='  double night_setback_k = 10;\n'; add='  EnvelopePressureTestEvidence envelope_pressure_test = 11;\n  SiteWindEvidence site_wind = 12;\n  SteadyPressureEvidence steady_pressure = 13;\n'
    else:
        s=prefix+s
        needle='  nightSetbackK: Float!\n'; add='  envelopePressureTest: EnvelopePressureTestEvidence\n  siteWind: SiteWindEvidence\n  steadyPressure: SteadyPressureEvidence\n'
    assert s.count(needle)==1;s=s.replace(needle,needle+add);texts[name]=s
for name in ('🛰️.proto','🔗️.graphql'):
    assert 'envelopePressureTest' not in texts[name] and 'envelope_pressure_test' not in texts[name]
    texts[name]=old[name]
backup=Path('/Users/ueli/.cache/semio-norms-custody/din16798-twins-pre-recovery-20261213T2045Z.tar.gz');assert not backup.exists()
with tarfile.open(backup,'w:gz') as destination:
    for name,path in paths.items():
        data=current[name];info=tarfile.TarInfo(str(path));info.size=len(data);info.mtime=path.stat().st_mtime;destination.addfile(info,io.BytesIO(data))
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
assert all(path.read_bytes()==current[name] and path.stat().st_mtime_ns==stamps[name] for name,path in paths.items())
for name,path in paths.items():path.write_text(texts[name])
print('restored',len(paths),'twins; backup',backup)
