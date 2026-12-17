"""🤝 Stage the last original-turn Canvas frame transfer and its cancellation."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json
import subprocess

ticket=Path(__file__).parent
generated=ticket/'🗑️generated'
name='wgpu-canvas-mounted-handoff-dec13'
parent='wgpu-mounted-canvas-native-frame-current-dec13'
checksum='ad9b370cc42868345b72caa223bd65d9df059a28b5fe27f8dec90591df1fbaf9'
archive=generated/(parent+'.zip')
assert sha256(archive.read_bytes()).hexdigest()==checksum
with ZipFile(archive) as base:
    manifest=json.loads(base.read('stage.json'))
    path,=(p for p in manifest['bases'] if p.endswith('🖱️scene-interaction/🦀️.rs'))
    original=base.read('tree/'+path)
    assert sha256(original).hexdigest()==manifest['outputs'][path]
module=path.removesuffix('🦀️.rs')+'🤝️handoff/🦀️.rs'
assert module not in manifest['bases'] and len(module.encode('utf-16-le'))//2<=256
access='\n#[path = "🤝️handoff/🦀️.rs"]\nmod handoff;\npub use handoff::{CanvasMountedHandoff,CanvasMountedHandoffTarget};\n'
body={path:original+access.encode(),module:(ticket/'canvas-mounted-handoff-dec13.rs').read_bytes()}
parse='\n'.join(f'mod stage_{idx} {{\n{text.decode()}\n}}' for idx,text in enumerate(body.values()))
subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'],
               input=parse,text=True,check=True)
index=dict(version=1,id=name,lane='agent',parent=dict(name=parent+'.zip',sha256=checksum),
    bases={path:manifest['bases'][path],module:None},dependencies={path:manifest['outputs'][path]},
    requires=['concrete original-source producer installed on the retained cursor'])
entries={'stage.json':json.dumps(index,ensure_ascii=False,sort_keys=True).encode(),
         **{'tree/'+p:data for p,data in body.items()}}
out=generated/(name+'.zip')
with ZipFile(out,'w') as staged:
    for key,data in sorted(entries.items()):
        staged.writestr(ZipInfo(key),data,compress_type=ZIP_DEFLATED)
with ZipFile(out) as staged:
    assert staged.testzip() is None
print(name,sha256(out.read_bytes()).hexdigest())
