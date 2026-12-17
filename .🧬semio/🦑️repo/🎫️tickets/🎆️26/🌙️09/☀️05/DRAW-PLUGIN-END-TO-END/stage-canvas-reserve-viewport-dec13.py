"""🪢 Rebase the reviewed stable reserve suffix across the viewport owner changes."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated=Path(__file__).resolve().parent/'🗑️generated'
origin=generated/'wgpu-mounted-canvas-read-charge-candidate-dec13.zip'
stable=generated/'wgpu-canvas-stable-reserve-carrier-child-dec13.zip'
parent=generated/'wgpu-mounted-canvas-viewport-admission-candidate-dec13.zip'
parent_sha=sha256(parent.read_bytes()).hexdigest()
assert parent_sha=='6da641baca47996f002ae817deefcd9b7d41a4b7782e8d4e50d72eeb586f0a0d'
staged_sha=sha256(stable.read_bytes()).hexdigest()
assert staged_sha=='703cb92f7f9b95b4629c68c3c5d6d81b5e46f7fc1d367f7e0b7674830f83b853'
with ZipFile(origin) as old, ZipFile(stable) as child, ZipFile(parent) as selected:
    guard=json.loads(child.read('stage.json'))
    assert guard['parent']==dict(name=origin.name,sha256=sha256(origin.read_bytes()).hexdigest())
    path,=guard['bases']
    entry='tree/'+path
    predecessor=old.read(entry)
    assert sha256(predecessor).hexdigest()==guard['dependencies'][path]
    payload=child.read(entry)
    assert payload.startswith(predecessor)
    addition=payload[len(predecessor):]
    assert addition.count(b'pub mod canvas_stable_retirement_reserve {')==1
    current=selected.read(entry)
    assert b'pub mod canvas_stable_retirement_reserve {' not in current
    assert json.loads(selected.read('stage.json'))['bases'][path]==guard['bases'][path]

name='wgpu-canvas-stable-reserve-viewport-dec13'
guard.update(id=name,parent=dict(name=parent.name,sha256=parent_sha),dependencies={path:sha256(current).hexdigest()})
output=generated/(name+'.zip')
with ZipFile(output,'x') as archive:
    for key,value in sorted({'stage.json':json.dumps(guard,ensure_ascii=False,sort_keys=True).encode(),entry:current+addition}.items()):
        archive.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print(output.name,sha256(output.read_bytes()).hexdigest())
