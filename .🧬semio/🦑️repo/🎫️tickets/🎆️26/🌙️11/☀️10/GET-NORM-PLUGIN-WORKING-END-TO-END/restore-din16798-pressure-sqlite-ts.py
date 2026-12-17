from pathlib import Path
import io, json, tarfile

archive = tarfile.open('/Users/ueli/.cache/semio-norms-custody/g1-m08-working-tree-20261213T175608Z.tar.gz')
name = next(m.name for m in archive.getmembers() if 'din16798' in m.name and 'sqlite' in m.name and m.name.endswith('snapshot/🟦️.ts'))
path = Path(name)
before = path.read_bytes()
stamp = path.stat().st_mtime_ns
old = archive.extractfile(name).read().decode().splitlines(keepends=True)
s = before.decode()
def replace(anchor, value):
    global s
    assert s.count(anchor) == 1, anchor
    s = s.replace(anchor, value)
current_type = next(line for line in s.splitlines(keepends=True) if line.startswith('export type Din16798SqliteSnapshot='))
replace(current_type, old[17])
anchor = next(line for line in s.splitlines(keepends=True) if line.startswith('const DOCUMENT_FLOATS:'))
replace(anchor, ''.join(old[19:23]) + anchor)
anchor = next(line for line in s.splitlines(keepends=True) if 'for(let position=0;position<snapshot.zones.length' in line)
replace(anchor, ''.join(old[71:74]) + anchor)
anchor = next(line for line in s.splitlines(keepends=True) if 'const tables=await artifactSqliteTables(' in line)
pressure = ''.join(old[91:100])
for source, target in ((18, 16), (17, 15), (16, 14), (15, 13)):
    pressure = pressure.replace(f'tables[{source}]!', f'pressureTable{target}')
for target in (13, 14, 15, 16):
    pressure = pressure.replace(f'pressureTable{target}', f'tables[{target}]!')
replace(anchor, anchor + pressure)
replace('nightSetbackK:readBinary64(d,8,DOCUMENT_FLOATS),zones,ventSystems', 'nightSetbackK:readBinary64(d,8,DOCUMENT_FLOATS),envelopePressureTest,siteWind,steadyPressure,zones,ventSystems')
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
backup = Path('/Users/ueli/.cache/semio-norms-custody/din16798-sqlite-ts-pre-recovery-20261213T2053Z.tar.gz')
assert not backup.exists()
with tarfile.open(backup, 'w:gz') as dest:
    info = tarfile.TarInfo(str(path)); info.size = len(before); info.mtime = path.stat().st_mtime
    dest.addfile(info, io.BytesIO(before))
assert path.read_bytes() == before and path.stat().st_mtime_ns == stamp
path.write_text(s)
print('recovered pressure SQLite TypeScript owner', backup)
