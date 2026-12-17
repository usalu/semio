from pathlib import Path
import io, json, tarfile
archive=tarfile.open('/Users/ueli/.cache/semio-norms-custody/g1-m08-working-tree-20261213T175608Z.tar.gz')
suffixes=('snapshot/🗄️.sql','snapshot/🦀️.rs','snapshot/🟦️.ts','snapshot/🛂️admission/🦀️.rs')
names=[m.name for m in archive.getmembers() if 'din16798' in m.name and 'sqlite' in m.name and any(m.name.endswith(x) for x in suffixes)];assert len(names)==4
paths=[Path(n) for n in names];before={p:p.read_bytes() for p in paths};stamps={p:p.stat().st_mtime_ns for p in paths};changes={}
def line(lines,marker):
    found=[x for x in lines if marker in x];assert len(found)==1,(marker,len(found));return found[0]
def sub(s,old,new):assert_count(s,old);return s.replace(old,new)
def assert_count(s,old):assert s.count(old)==1,(old[:120],s.count(old))
for path in paths:
    s=before[path].decode();old=archive.extractfile(str(path)).read().decode(); prior=old.splitlines(keepends=True)
    if path.suffix=='.sql':
        start=old.index('CREATE TABLE din16798_zone_effectiveness (');end=old.index('CREATE TABLE din16798_envelope_pressure_test (',start);anchor='CREATE TABLE din16798_envelope_pressure_test ('
        s=sub(s,anchor,old[start:end]+anchor)
    elif 'admission' in str(path):
        source=line(prior,'for (index,table) in [(24,"din16798_zone_effectiveness")');anchor=' if let Some(u)=unoccupied(r)?{';s=sub(s,anchor,source+anchor)
        source=line(prior,'for(index,kind) in [(18,"fanPowerReference")');anchor=' }\n if let F::Absent=n::field(r,18)?{}else{';s=sub(s,anchor,source+anchor)
        s=sub(s,'  let zone=n::record(zone)?;if unoccupied(zone)?.is_some()', '  let zone=n::record(zone)?;for index in [24,25]{if !matches!(n::field(zone,index)?,F::Absent){rows=n::add(rows,1)?;}}if unoccupied(zone)?.is_some()')
        s=sub(s,'SQLITE_SCHEMA,17,48,rows,write','SQLITE_SCHEMA,19,48,rows,write')
    elif path.suffix=='.rs':
        anchor='const DOCUMENT_FLOATS:';s=sub(s,anchor,line(prior,'const EFFECTIVENESS_FLOATS:')+anchor)
        a=line(prior,'if let Some(value) = z.ventilation_effectiveness {');b=line(prior,'if let Some(value) = &z.ventilation_effectiveness_reference {');anchor='            if let Some(u) = &z.unoccupied_ventilation {';s=sub(s,anchor,a+b+anchor)
        s=sub(s,'SQLITE_SCHEMA,17,48,control','SQLITE_SCHEMA,19,48,control')
        anchor='for zone in &self.zones{if zone.unoccupied_ventilation.is_some()';s=sub(s,anchor,'for zone in &self.zones{rows=add(rows,usize::from(zone.ventilation_effectiveness.is_some())+usize::from(zone.ventilation_effectiveness_reference.is_some()))?;if zone.unoccupied_ventilation.is_some()')
        anchor='for zone in &self.zones{bound.add(16384)?;';s=sub(s,anchor,'for zone in &self.zones{bound.add(16384)?;if zone.ventilation_effectiveness.is_some(){bound.add(16384)?;}if let Some(reference)=&zone.ventilation_effectiveness_reference{bound.add(16384)?;bound.repeated(reference.len(),24)?;}')
        anchor='        let mut zones=Vec::new();for z in ordered';a=line(prior,'let mut effectiveness=entities(database,');b=line(prior,'let mut effectiveness_reference=entities(database,');s=sub(s,anchor,a+b+anchor)
        current=line(s.splitlines(keepends=True),'let mut zones=Vec::new();for z in ordered');replacement=line(prior,'let mut zones=Vec::new();for z in ordered')+line(prior,'if !effectiveness.is_empty() || !effectiveness_reference.is_empty()');s=sub(s,current,replacement)
    else:
        current=line(s.splitlines(keepends=True),'export type Din16798SqliteZone=');s=sub(s,current,line(prior,'export type Din16798SqliteZone='))
        anchor='const DOCUMENT_FLOATS:';s=sub(s,anchor,line(prior,'const EFFECTIVENESS_FLOATS:')+anchor)
        current=line(s.splitlines(keepends=True),'for(let position=0;position<snapshot.zones.length');s=sub(s,current,line(prior,'for(let position=0;position<snapshot.zones.length'))
        for i in (18,17,16,15,14,13):s=s.replace(f'tables[{i}]!',f'TEMP_TABLE_{i+2}!')
        for i in (15,16,17,18,19,20):s=s.replace(f'TEMP_TABLE_{i}!',f'tables[{i}]!')
        anchor=' const zones:Din16798SqliteZone[]=[];';s=sub(s,anchor,line(prior,'const effectiveness=await entities(tables[13]!')+anchor)
        current=line(s.splitlines(keepends=True),'const zones:Din16798SqliteZone[]=[];');replacement=line(prior,'const zones:Din16798SqliteZone[]=[];')+line(prior,'if(effectiveness.size||effectivenessReference.size)');s=sub(s,current,replacement)
    changes[path]=s
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
backup=Path('/Users/ueli/.cache/semio-norms-custody/din16798-effectiveness-storage-pre-recovery-20261213T2127Z.tar.gz');assert not backup.exists()
with tarfile.open(backup,'w:gz') as dest:
    for path,data in before.items():
        info=tarfile.TarInfo(str(path));info.size=len(data);info.mtime=path.stat().st_mtime;dest.addfile(info,io.BytesIO(data))
assert all(p.read_bytes()==b and p.stat().st_mtime_ns==stamps[p] for p,b in before.items())
for path,value in changes.items():path.write_text(value)
print('recovered effectiveness archive and native bounds',backup)
