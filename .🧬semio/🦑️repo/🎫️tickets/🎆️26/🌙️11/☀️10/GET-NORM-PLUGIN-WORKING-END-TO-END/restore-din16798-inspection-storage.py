from pathlib import Path
import io, json, sys, tarfile

archive=tarfile.open('/Users/ueli/.cache/semio-norms-custody/g1-m08-working-tree-20261213T175608Z.tar.gz')
suffixes=('snapshot/🗄️.sql','snapshot/🦀️.rs','snapshot/🟦️.ts','snapshot/🛂️admission/🦀️.rs')
names=[m.name for m in archive.getmembers() if 'din16798' in m.name and 'sqlite' in m.name and any(m.name.endswith(x) for x in suffixes)]
assert len(names)==4
paths=[Path(n) for n in names];before={p:p.read_bytes() for p in paths};stamps={p:p.stat().st_mtime_ns for p in paths};changes={}
def line(lines,marker):
    found=[x for x in lines if marker in x]
    assert len(found)==1,(marker,len(found))
    return found[0]
for path in paths:
    old=archive.extractfile(str(path)).read().decode().splitlines(keepends=True)
    current=before[path].decode().splitlines(keepends=True)
    if path.suffix=='.sql':
        markers=('building_use_periods TEXT NOT NULL','kind TEXT NOT NULL CHECK (kind IN (\'supply\'','kind TEXT NOT NULL CHECK (kind IN (\'fanPowerReference\'')
        for marker in markers:
            a=line(current,marker);b=line(old,marker)
            if marker.startswith('building_use'):
                i=old.index(b);b+=old[i+1];assert 'on_site_measurement_count' in b
            current[current.index(a)]=b
    elif 'admission' in str(path):
        markers=('if let F::Absent=n::field(r,17)?','for(index,kind) in [(10,"supply")','let state=n::field(e,20)?','for system in n::list(n::field(root,4)?)?')
        for marker in markers:
            if marker.startswith('let state='):
                source=line(old,marker);target=line(current,'for(index,kind) in [(18,"fanPowerReference")')
            else: source=line(old,marker);target=line(current,marker)
            current[current.index(target)]=source
    elif path.suffix=='.rs':
        markers=('for(position,v)in self.vent_systems','for(kind,value) in [("supply"','for(kind,value) in [("fanPowerReference"','control.checkpoint(SqliteSnapshotPhase::EncodeNative,0,0)?;let mut rows=','for system in &self.vent_systems{bound.add','let mut inspections=entities(database,"din16798_inspection_evidence"','for row in entities(database,"din16798_inspection_airflow"','for row in entities(database,"din16798_inspection_optional_text"','let mut vent_systems=Vec::new();for v in ordered')
        for marker in markers:
            a=line(current,marker);b=line(old,marker);current[current.index(a)]=b
        anchor=line(current,'fn inspection_states(')
        helpers=[line(old,'fn '+name+'(') for name in ('gas_operation','method2_state','inspection_method','distribution_state')]
        current.insert(current.index(anchor),''.join(helpers))
    else:
        markers=('export type Din16798SqliteInspection=','for(let position=0;position<snapshot.ventSystems.length','for(const [kind,value] of [["supply"','for(const [kind,value] of [["fanPowerReference"','const inspections=await entities(tables[8]!','for(const row of (await entities(tables[9]!','for(const row of (await entities(tables[10]!')
        for marker in markers:
            a=line(current,marker);b=line(old,marker);current[current.index(a)]=b
        anchor=line(current,'function inspection(row:')
        helpers=[line(old,'function '+name+'(') for name in ('gasOperation','method2Agreement','method2Visit','meterChoice','inspectionMethod','distributionState','coolingSizingApplicability','refrigerationAssessment')]
        current[current.index(anchor)]=''.join(helpers)+line(old,'function inspection(row:')
    changes[path]=''.join(current)
if '--dry-run' in sys.argv:
    for path in paths: print(path, len(before[path]), len(changes[path].encode()))
    raise SystemExit(0)
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
backup=Path('/Users/ueli/.cache/semio-norms-custody/din16798-inspection-storage-pre-recovery-20261213T2115Z.tar.gz')
assert not backup.exists()
with tarfile.open(backup,'w:gz') as dest:
    for path,data in before.items():
        info=tarfile.TarInfo(str(path));info.size=len(data);info.mtime=path.stat().st_mtime
        dest.addfile(info,io.BytesIO(data))
assert all(p.read_bytes()==b and p.stat().st_mtime_ns==stamps[p] for p,b in before.items())
for path,value in changes.items():path.write_text(value)
print('recovered inspection storage cohort',backup)
