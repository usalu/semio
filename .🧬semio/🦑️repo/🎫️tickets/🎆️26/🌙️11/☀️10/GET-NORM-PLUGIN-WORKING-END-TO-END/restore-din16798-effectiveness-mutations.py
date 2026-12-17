from pathlib import Path
import difflib,io,json,tarfile
base=Path('.cache/f/lost')
sources=[('1796989241778-000000-g1-server','🗺️zones/🦀️.rs'),('1796954840833-000067-g1-server','🧬️mutations/🦀️.rs'),('1796968965424-000007-g1-m06','📝️text/🧬️mutations/🦀️.rs'),('1796968965424-000015-g1-m06','💾️binary/🧬️mutations/🦀️.rs'),('1796968965424-000013-g1-m06','📡️.protocol.semio'),('1796954840833-000068-g1-server','🧬️mutations/🟦️.ts')]
changes={}
for lost,pattern in sources:
    oldpath=next((base/lost).rglob(pattern));path=Path(str(oldpath).split(lost+'/',1)[1]);data=path.read_bytes();stamp=path.stat().st_mtime_ns
    a=data.decode().splitlines(keepends=True);b=oldpath.read_text().splitlines(keepends=True);edits=[]
    for op,i,j,k,l in difflib.SequenceMatcher(None,a,b,autojunk=False).get_opcodes():
        value=''.join(b[k:l])
        if op not in ('insert','replace') or not any(x in value for x in ('ventilation_effectiveness','VentilationEffectiveness','ventilation-effectiveness')):continue
        if pattern=='💾️binary/🧬️mutations/🦀️.rs' and 'write_json_bin' in value:continue
        if pattern=='📝️text/🧬️mutations/🦀️.rs' and 'value:None' in value:continue
        edits.append((i,j,value))
    expected={'🗺️zones/🦀️.rs':1,'🧬️mutations/🦀️.rs':3,'📝️text/🧬️mutations/🦀️.rs':3,'💾️binary/🧬️mutations/🦀️.rs':4,'📡️.protocol.semio':1,'🧬️mutations/🟦️.ts':3}[pattern]
    assert len(edits)==expected,(pattern,len(edits))
    for i,j,value in reversed(edits):a[i:j]=[value]
    s=''.join(a)
    if pattern=='💾️binary/🧬️mutations/🦀️.rs':
        old=oldpath.read_text();start=old.index('            Din16798Mutation::ChangeZoneVentilationEffectiveness(p) => {');end=old.index('            Din16798Mutation::ClearZoneUnoccupiedVentilation(p) => {',start);anchor='            Din16798Mutation::ClearZoneUnoccupiedVentilation(p) => {'
        assert s.count(anchor)==1;s=s.replace(anchor,old[start:end]+anchor)
    changes[path]=(data,stamp,s)
r=Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798');p=next(r.rglob('🧬️schema/🧬️mutations/🔣️.json'));data=p.read_bytes();stamp=p.stat().st_mtime_ns;s=data.decode();doc=json.loads(s);assert json.dumps(doc,ensure_ascii=False,indent=2)+'\n'==s
old=next((base/'1796954840833-000065-g1-server').rglob('🧬️mutations/🔣️.json'));prior=json.loads(old.read_text());selected=[v for v in prior['oneOf'] if 'ZoneVentilationEffectiveness' in next(iter(v['properties']))];assert len(selected)==4
assert all(not any(next(iter(x['properties']))==next(iter(v['properties'])) for x in doc['oneOf']) for v in selected);doc['oneOf'].extend(selected);changes[p]=(data,stamp,json.dumps(doc,ensure_ascii=False,indent=2)+'\n')
p=next(r.rglob('🧬️schema/🧬️mutations/🔗️.graphql'));data=p.read_bytes();stamp=p.stat().st_mtime_ns;s=data.decode();assert 'change_zone_ventilation_effectiveness' not in s
pos=s.index('}');s=s[:pos]+'change_zone_ventilation_effectiveness clear_zone_ventilation_effectiveness change_zone_ventilation_effectiveness_reference clear_zone_ventilation_effectiveness_reference '+s[pos:];changes[p]=(data,stamp,s)
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
backup=Path('/Users/ueli/.cache/semio-norms-custody/din16798-effectiveness-mutations-pre-recovery-20261213T2131Z.tar.gz');assert not backup.exists()
with tarfile.open(backup,'w:gz') as dest:
    for path,(data,_,_) in changes.items():
        info=tarfile.TarInfo(str(path));info.size=len(data);info.mtime=path.stat().st_mtime;dest.addfile(info,io.BytesIO(data))
assert all(p.read_bytes()==b and p.stat().st_mtime_ns==stamp for p,(b,stamp,_) in changes.items())
for path,(_,_,value) in changes.items():path.write_text(value)
print('recovered four effectiveness mutation operations and codecs',backup)
