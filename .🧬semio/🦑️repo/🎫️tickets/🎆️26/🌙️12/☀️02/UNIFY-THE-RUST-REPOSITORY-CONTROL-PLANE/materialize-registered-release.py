"""📸️ Materialize authenticated ordinary files for an independent registered release checkout."""
import collections
import concurrent.futures
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import time

ticket=Path(__file__).resolve().parent
proof=ticket/'🗑️generated/routes'
source=json.loads((proof/'current-source-capture.json').read_text())
cut=Path(source['root'])
rows=(cut/'.snapshot.rows').read_bytes()
assert hashlib.sha256(rows).hexdigest()==source['digest']
volume=Path('/Volumes/semio-exec-proof')
root=volume/'q'
assert len(str(root))<30 and volume.is_mount() and not os.path.lexists(root)
expected_windows_path_units=lambda p: len(str(p).encode('utf-16-le'))//2
by_directory=collections.defaultdict(list)
external=[]
for line in rows.decode().splitlines():
    kind,name,value,*rest=line.split('\t')
    relative=Path(name)
    assert not relative.is_absolute() and '..' not in relative.parts and expected_windows_path_units(root/relative)<=256
    if kind=='l':
        target=Path(value); origin=Path(source['origin'])
        assert target.name=='node_modules' and (target.is_relative_to(origin/'.cache/b/d') or target==origin/relative)
        external.append(name)
    else:
        assert kind=='f'
        by_directory[relative.parent].append((relative,value))
started=time.monotonic()
root.mkdir()
def materialize(group):
    folder,entries=group
    (root/folder).mkdir(exist_ok=True,parents=True)
    total=0
    for name,digest in entries:
        original=cut/name
        mode=original.lstat().st_mode
        assert stat.S_ISREG(mode)
        target=root/name
        shutil.copyfile(original,target)
        target.chmod(stat.S_IMODE(mode))
        data=target.read_bytes()
        assert hashlib.sha256(data).hexdigest()==digest,name
        total+=len(data)
    return total
with concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:
    size=sum(pool.map(materialize,by_directory.items()))
assert size==source['bytes']
(proof/'private-release-source.json').write_text(json.dumps(dict(root=str(root),source=source['digest'],bytes=size,files=source['files'],externalDependencyLinks=external,seconds=time.monotonic()-started)))
print(root,source['files'],size,len(external),flush=True)
