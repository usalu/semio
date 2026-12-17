"""🛰️ Bind the direct path solver through the actual Dock crate module."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated=Path(__file__).resolve().parent/'🗑️generated'
parent_name='wgpu-mounted-canvas-dock-pointer-candidate-dec13'
parent=generated/(parent_name+'.zip')
parent_sha=sha256(parent.read_bytes()).hexdigest()
assert parent_sha=='57919b42b928ecb051e4827dad81e3220268d4ee310cce5917f46d3ff9e98047'
with ZipFile(generated/(parent_name+'-import-base-dependencies-peer.zip')) as archive:
    capture=json.loads(archive.read('manifest.json'))
    assert not capture['guardFailures']
    path,=(p for p in capture['supplemental'] if p.endswith('/🧱️elements/🛰️Dock/🎯️targets/🧊️wgpu/🦀️.rs'))
    base=capture['effective'][path]['sha256']
    source=archive.read('peer/'+base)
    assert sha256(source).hexdigest()==base
text=source.decode()
assert text.count('render_stack, solve_node_bounds,')==1
fixed=text.replace('render_stack, solve_node_bounds,','render_stack, solve_dock_path,',1)

name='wgpu-canvas-dock-path-import-dec13'
stage=dict(version=1,id=name,lane='agent',parent=dict(name=parent.name,sha256=parent_sha),
    bases={path:base},dependencies={},
    requires=['prove bounded and authoritative resolved Dock view at actual Canvas presentation'])
output=generated/(name+'.zip')
with ZipFile(output,'x') as archive:
    for key,value in sorted({'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),'tree/'+path:fixed.encode()}.items()):
        archive.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print(output.name,sha256(output.read_bytes()).hexdigest())
