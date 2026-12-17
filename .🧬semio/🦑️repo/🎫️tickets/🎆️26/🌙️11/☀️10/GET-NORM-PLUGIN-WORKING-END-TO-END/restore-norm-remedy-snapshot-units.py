from pathlib import Path
import difflib,io,json,tarfile
sources=[('1796955812114-000100-g1-server','⌨️command-args-and-dispatch/🦀️.rs'),('1796955769186-000016-g1-server','🏛️norm-error-and-family/🦀️.rs')];changes={}
for lost,pattern in sources:
    prior=next(Path('.cache/f/lost',lost).rglob(pattern));p=Path(str(prior).split(lost+'/',1)[1]);data=p.read_bytes();stamp=p.stat().st_mtime_ns
    a=data.decode().splitlines(keepends=True);b=prior.read_text().splitlines(keepends=True);edits=[(i,j,''.join(b[k:l])) for op,i,j,k,l in difflib.SequenceMatcher(None,a,b,autojunk=False).get_opcodes() if op!='equal'];assert len(edits)==1
    i,j,value=edits[0];assert 'remedy_snapshot_value' in value;a[i:j]=[value];changes[p]=(data,stamp,''.join(a))
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
backup=Path('/Users/ueli/.cache/semio-norms-custody/norm-remedy-snapshot-pre-recovery-20261213T2142Z.tar.gz');assert not backup.exists()
with tarfile.open(backup,'w:gz') as dest:
    for p,(b,_,_) in changes.items():
        info=tarfile.TarInfo(str(p));info.size=len(b);info.mtime=p.stat().st_mtime;dest.addfile(info,io.BytesIO(b))
assert all(p.read_bytes()==b and p.stat().st_mtime_ns==stamp for p,(b,stamp,_) in changes.items())
for p,(_,_,value) in changes.items():p.write_text(value)
print('restored matched remedy SI-to-snapshot trait and preview caller',backup)
