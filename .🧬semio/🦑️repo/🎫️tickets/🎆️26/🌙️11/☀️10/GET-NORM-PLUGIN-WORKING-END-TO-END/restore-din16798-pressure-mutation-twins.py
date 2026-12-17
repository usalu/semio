from pathlib import Path
import io, json, tarfile

base = Path('.cache/f/lost')
oldjson = next((base/'1796954840833-000065-g1-server').rglob('🧬️mutations/🔣️.json'))
oldts = next((base/'1796954840833-000068-g1-server').rglob('🧬️mutations/🟦️.ts'))
oldgql = next((base/'1796954840833-000066-g1-server').rglob('🧬️mutations/🔗️.graphql'))
def live(p): return Path(str(p).split('g1-server/',1)[1])
paths = [live(p) for p in (oldjson,oldts,oldgql)]
before = {p:p.read_bytes() for p in paths}
stamps = {p:p.stat().st_mtime_ns for p in paths}
doc = json.loads(before[paths[0]])
assert json.dumps(doc,ensure_ascii=False,indent=2)+'\n' == before[paths[0]].decode()
names = ('ChangeEnvelopePressureTest','ChangeSiteWind','ChangeSteadyPressure')
prior = json.loads(oldjson.read_text())
selected = [v for v in prior['oneOf'] if any(n in v.get('properties',{}) for n in names)]
assert len(selected) == 3 and all(not any(n in v.get('properties',{}) for v in doc['oneOf']) for n in names)
doc['oneOf'].extend(selected)
outjson = json.dumps(doc,ensure_ascii=False,indent=2)+'\n'
s = before[paths[1]].decode()
lines = oldts.read_text().splitlines(keepends=True)
def replace(anchor,value):
    global s
    assert s.count(anchor)==1, anchor
    s=s.replace(anchor,value)
replace('normWireExternal, type NormWireReader', 'normWireExternal, normWireObject, normWireRequired, normWireNullable, type NormWireReader')
anchor = 'export type Din16798Mutation =\n'
replace(anchor,''.join(lines[70:77])+anchor+''.join(lines[78:81]))
anchor = '  ChangeAnnex: parseChangeAnnex,'
replace(anchor,''.join(lines[147:150])+anchor)
g = before[paths[2]].decode()
assert 'change_steady_pressure' not in g
g = g.replace('enum Din16798MutationKind { ', 'enum Din16798MutationKind { change_steady_pressure change_envelope_pressure_test change_site_wind ',1)
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
backup=Path('/Users/ueli/.cache/semio-norms-custody/din16798-mutation-twins-pre-recovery-20261213T2055Z.tar.gz')
assert not backup.exists()
with tarfile.open(backup,'w:gz') as dest:
    for path,data in before.items():
        info=tarfile.TarInfo(str(path));info.size=len(data);info.mtime=path.stat().st_mtime
        dest.addfile(info,io.BytesIO(data))
assert all(p.read_bytes()==b and p.stat().st_mtime_ns==stamps[p] for p,b in before.items())
for path,value in zip(paths,(outjson,s,g)):path.write_text(value)
print('recovered pressure mutation twins',backup)
