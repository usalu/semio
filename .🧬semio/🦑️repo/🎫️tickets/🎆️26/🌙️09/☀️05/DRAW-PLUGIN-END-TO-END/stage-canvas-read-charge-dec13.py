"""🎟️ Stage the mounted read charge without copying its stationary sequence."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated=Path(__file__).resolve().parent/'🗑️generated'
parent=generated/'wgpu-mounted-canvas-presented-held-candidate-dec13.zip'
parent_sha=sha256(parent.read_bytes()).hexdigest()
assert parent_sha=='7026f515336effab082878bfe4f85d33fbe4ab157daee4105dfc2aad72565711'
with ZipFile(parent) as archive:
    manifest=json.loads(archive.read('stage.json'))
    entry,=(n for n in archive.namelist() if n.startswith('tree/') and n.endswith('/🧺️typed-layers/🦀️.rs'))
    original=archive.read(entry).decode()

before='let overhead=size_of::<CanvasRecordSequence>()+size_of::<Option<ControlledRetirement<DslValue>>>()+size_of::<Phase>();'
after='let overhead=size_of::<Option<ControlledRetirement<DslValue>>>()+size_of::<Phase>();'
assert original.count(before)==1
source=original.replace(before,after,1)
path=entry.removeprefix('tree/')
name='wgpu-canvas-read-charge-dec13'
stage=dict(version=1,id=name,lane='agent',parent=dict(name=parent.name,sha256=parent_sha),
    bases={path:manifest['bases'][path]},dependencies={path:sha256(original.encode()).hexdigest()},
    requires=['verify the reduced stationary read charge with the linked capture and tight clock'])
output=generated/(name+'.zip')
with ZipFile(output,'x') as archive:
    for key,value in sorted({'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),entry:source.encode()}.items()):
        archive.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print(output.name,sha256(output.read_bytes()).hexdigest())
