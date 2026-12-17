"""⏱️ Carry the measured native sequence bound into the actual shell policy."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
generated=ticket/'🗑️generated'
parent=generated/'wgpu-mounted-canvas-reserved-retirement-candidate-dec13.zip'
parent_sha=sha256(parent.read_bytes()).hexdigest()
assert parent_sha=='e6c644be019e0226796c9d36eb7900ee7348cfc3dc0e48ba353a5ccb4753958f'
with ZipFile(parent) as archive:
    manifest=json.loads(archive.read('stage.json'))
    entry,=(n for n in archive.namelist() if n.startswith('tree/') and n.endswith('🪀️view-panels/🖼️chrome-frame-and-main-window/🦀️.rs'))
    original=archive.read(entry).decode()
path=entry.removeprefix('tree/')
anchor='    let items=grant.maximum_items.min(4096);'
assert original.count(anchor)==1 and original.count('layer_batch:items.min(8)')==1
source=original.replace(anchor,'    const MAX_LAYER_ACTIONS_PER_TURN:usize=64;\n'+anchor,1)
source=source.replace('layer_batch:items.min(8)','layer_batch:items.min(MAX_LAYER_ACTIONS_PER_TURN)',1)
assert source.count('fn certified_canvas_settings(')==1
name='wgpu-canvas-shell-layer-budget-dec13'
stage=dict(version=1,id=name,lane='agent',parent=dict(name=parent.name,sha256=parent_sha),
    bases={path:manifest['bases'][path]},dependencies={path:sha256(original.encode()).hexdigest()},
    requires=['prove monotonic deadline and stable prefunded teardown before production activation'])
output=generated/(name+'.zip')
with ZipFile(output,'x') as archive:
    for key,value in sorted({'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),entry:source.encode()}.items()):
        archive.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print(output.name,sha256(output.read_bytes()).hexdigest())
