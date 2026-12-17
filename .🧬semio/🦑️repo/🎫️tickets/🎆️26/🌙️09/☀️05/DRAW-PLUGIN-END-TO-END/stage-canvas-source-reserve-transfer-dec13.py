"""📦 Guard the original Source hold's resident handoff."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
generated=ticket/'🗑️generated'
parent=generated/'wgpu-mounted-canvas-held-close-v2-candidate-dec13.zip'
parent_sha=sha256(parent.read_bytes()).hexdigest()
assert parent_sha=='cc4a6e73dda43bb4daa3f4deffef6c56e3d4787771b3d9a8facb81f41d01856a'
with ZipFile(parent) as archive:
    manifest=json.loads(archive.read('stage.json'))
    entry,=(n for n in archive.namelist() if n.startswith('tree/') and n.endswith('/🛟️retirement-reserve/🦀️.rs'))
    original=archive.read(entry).decode()
path=entry.removeprefix('tree/')
name='wgpu-canvas-source-reserve-transfer-dec13'
source=original+'\n'+(ticket/'original-source-reserve-transfer-dec13.rs').read_text()
stage=dict(version=1,id=name,lane='agent',parent=dict(name=parent.name,sha256=parent_sha),
    bases={path:manifest['bases'][path]},dependencies={path:sha256(original.encode()).hexdigest()},
    requires=['route the stable reserve destination through the actual mounted handoff'])
output=generated/(name+'.zip')
with ZipFile(output,'x') as archive:
    for key,value in sorted({'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),entry:source.encode()}.items()):
        archive.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print(output.name,sha256(output.read_bytes()).hexdigest())
