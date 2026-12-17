"""♻️ Stage bounded retirement for unattached Canvas pointer parts."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json
import subprocess
import sys

ticket=Path(__file__).parent
generated=ticket/'🗑️generated'
name='wgpu-canvas-pointer-parts-close-dec13'
parent,checksum=sys.argv[1:]
base_path=generated/(parent+'.zip')
assert sha256(base_path.read_bytes()).hexdigest()==checksum
with ZipFile(base_path) as base:
    manifest=json.loads(base.read('stage.json'))
    path,=(p for p in manifest['bases'] if p.endswith('🪪️pointer/🦀️.rs') and 'source-acquire' in p)
    original=base.read('tree/'+path)
    assert sha256(original).hexdigest()==manifest['outputs'][path]
data=original+(ticket/'canvas-pointer-parts-close-dec13.rs').read_bytes()
index=dict(version=1,id=name,lane='agent',parent=dict(name=parent+'.zip',sha256=checksum),
    bases={path:manifest['bases'][path]},dependencies={path:manifest['outputs'][path]},
    requires=['private pointer output stays with the original frame until independent handoff'])
subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'],
               input=data.decode(),text=True,check=True)
out=generated/(name+'.zip')
with ZipFile(out,'w') as archive:
    for key,body in sorted({'stage.json':json.dumps(index,ensure_ascii=False,sort_keys=True).encode(),'tree/'+path:data}.items()):
        archive.writestr(ZipInfo(key),body,compress_type=ZIP_DEFLATED)
with ZipFile(out) as archive:
    assert archive.testzip() is None
print(name,sha256(out.read_bytes()).hexdigest())
