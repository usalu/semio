from pathlib import Path
import io, json, tarfile
old=next(Path('.cache/f/lost/1796968965424-000001-g1-m06').rglob('📸️snapshot/🛂️admission/🦀️.rs'))
path=Path(str(old).split('g1-m06/',1)[1])
data=path.read_bytes();stamp=path.stat().st_mtime_ns;s=data.decode(); prior=old.read_text().splitlines(keepends=True)
anchor=' for(index,value)in n::list(n::field(root,3)?)?'
assert s.count(anchor)==1
pressure=''.join(prior[15:19])
assert 'din16798_steady_pressure_path' in pressure
s=s.replace(anchor,pressure+anchor)
anchor=' n::admit(root,native,limits,Din16798Snapshot::SQLITE_SCHEMA,13,48,rows,write)'
assert s.count(anchor)==1
s=s.replace(anchor,''.join(prior[55:57])+' n::admit(root,native,limits,Din16798Snapshot::SQLITE_SCHEMA,17,48,rows,write)')
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
backup=Path('/Users/ueli/.cache/semio-norms-custody/din16798-admission-pre-recovery-20261213T2103Z.tar.gz')
assert not backup.exists()
with tarfile.open(backup,'w:gz') as dest:
    info=tarfile.TarInfo(str(path));info.size=len(data);info.mtime=path.stat().st_mtime
    dest.addfile(info,io.BytesIO(data))
assert path.read_bytes()==data and path.stat().st_mtime_ns==stamp
path.write_text(s)
print('restored native physical admission',backup)
