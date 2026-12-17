"""🌉 Retain a mounted source bridge before source-authorized effect settlement."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json
import subprocess

ticket=Path(__file__).parent
generated=ticket/'🗑️generated'
name='wgpu-canvas-source-bridge-custody-dec13'
parent='wgpu-mounted-canvas-native-frame-current-dec13'
checksum='ad9b370cc42868345b72caa223bd65d9df059a28b5fe27f8dec90591df1fbaf9'
archive=generated/(parent+'.zip')
assert sha256(archive.read_bytes()).hexdigest()==checksum
with ZipFile(archive) as base:
    manifest=json.loads(base.read('stage.json'))
    path,=(p for p in manifest['bases'] if p.endswith('🌉️source-bridge/🦀️.rs'))
    original=base.read('tree/'+path)
    assert sha256(original).hexdigest()==manifest['outputs'][path]
marker=b'pub fn begin_bridge_on_step('
assert original.count(marker)==1
boundary=original.rindex(b'\n///',0,original.index(marker))
assert original[boundary:].count(b'pub fn ')==2
body=original[:boundary]+b'\n'+(ticket/'canvas-source-bridge-custody-dec13.rs').read_bytes()
subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'],
               input=body.decode(),text=True,check=True)
index=dict(version=1,id=name,lane='agent',parent=dict(name=parent+'.zip',sha256=checksum),
    bases={path:manifest['bases'][path]},dependencies={path:manifest['outputs'][path]},
    requires=['same-turn native receiver installed by the persistent frame scheduler'])
out=generated/(name+'.zip')
with ZipFile(out,'w') as staged:
    for key,data in sorted({'stage.json':json.dumps(index,ensure_ascii=False,sort_keys=True).encode(),'tree/'+path:body}.items()):
        staged.writestr(ZipInfo(key),data,compress_type=ZIP_DEFLATED)
with ZipFile(out) as staged:
    assert staged.testzip() is None
print(name,sha256(out.read_bytes()).hexdigest())
