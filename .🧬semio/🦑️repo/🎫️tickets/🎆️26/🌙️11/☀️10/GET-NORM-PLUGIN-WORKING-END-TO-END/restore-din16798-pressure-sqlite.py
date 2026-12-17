from pathlib import Path
import io, json, tarfile

archive = tarfile.open('/Users/ueli/.cache/semio-norms-custody/g1-m08-working-tree-20261213T175608Z.tar.gz')
names = [m.name for m in archive.getmembers() if 'din16798' in m.name and 'sqlite' in m.name and ('snapshot/🦀️.rs' in m.name or 'snapshot/🗄️.sql' in m.name)]
assert len(names) == 2
rust = Path(next(n for n in names if n.endswith('.rs')))
sql = Path(next(n for n in names if n.endswith('.sql')))
before = {p: p.read_bytes() for p in (rust, sql)}
stamps = {p: p.stat().st_mtime_ns for p in before}
old = archive.extractfile(str(rust)).read().decode().splitlines(keepends=True)
oldsql = archive.extractfile(str(sql)).read().decode()
s = before[rust].decode()
def insert(anchor, addition):
    global s
    assert s.count(anchor) == 1, anchor
    s = s.replace(anchor, addition + anchor)
def replace(anchor, replacement):
    global s
    assert s.count(anchor) == 1, anchor
    s = s.replace(anchor, replacement)
replace('use crate::{MonthlyFanEvidence', 'use crate::{SteadyPressureEvidence, SteadyPressurePath, SteadyPressurePathKind, EnvelopePressureTestEvidence, SiteWindEvidence, MonthlyFanEvidence')
insert(next(line for line in s.splitlines(keepends=True) if line.startswith('const ')), ''.join(old[10:14]))
insert(next(line for line in s.splitlines(keepends=True) if line.startswith('fn ')), ''.join(old[41:43]))
anchor = next(line for line in s.splitlines(keepends=True) if 'for(position,z)in self.zones' in line)
insert(anchor, ''.join(old[90:93]))
replace('SQLITE_SCHEMA,13,48,control', 'SQLITE_SCHEMA,17,48,control')
replace('control.check_rows(rows)?;', 'rows=add(rows,usize::from(self.envelope_pressure_test.is_some())+usize::from(self.site_wind.is_some()))?;if let Some(e)=&self.steady_pressure{rows=add(add(rows,1)?,e.paths.len())?;}control.check_rows(rows)?;')
replace('let mut bound=NativeEncodingBound::file_only(control)?;bound.add(16384)?;', old[134].strip())
insert('        for zone in &self.zones{bound.add(16384)?;', old[135].split('for zone in &self.zones')[0])
anchor = next(line for line in s.splitlines(keepends=True) if 'let mut zones=Vec::new();for z in ordered' in line)
insert(anchor, ''.join(old[149:156]))
replace('night_setback_k:d.real(8)?};', 'night_setback_k:d.real(8)?,envelope_pressure_test,site_wind,steady_pressure};')
q = before[sql].decode()
assert 'CREATE TABLE din16798_envelope_pressure_test' not in q
q += '\n' + oldsql[oldsql.index('CREATE TABLE din16798_envelope_pressure_test'):]
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
backup = Path('/Users/ueli/.cache/semio-norms-custody/din16798-sqlite-pre-recovery-20261213T2051Z.tar.gz')
assert not backup.exists()
with tarfile.open(backup, 'w:gz') as dest:
    for path, data in before.items():
        info = tarfile.TarInfo(str(path)); info.size = len(data); info.mtime = path.stat().st_mtime
        dest.addfile(info, io.BytesIO(data))
assert all(p.read_bytes() == data and p.stat().st_mtime_ns == stamps[p] for p, data in before.items())
rust.write_text(s)
sql.write_text(q)
print('recovered pressure SQLite owners', backup)
