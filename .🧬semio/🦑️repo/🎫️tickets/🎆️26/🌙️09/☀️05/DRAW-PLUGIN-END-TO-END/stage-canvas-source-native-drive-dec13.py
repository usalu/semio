"""🔁 Stage the paired-sequence drive under the exact Source receiver."""
from pathlib import Path
from zipfile import ZipFile,ZipInfo,ZIP_DEFLATED
from hashlib import sha256
import json
import subprocess
ticket=Path(__file__).parent
out=ticket/'🗑️generated'
parent='wgpu-mounted-canvas-private-painter-candidate-dec13'
checksum='faf63439c212c7946f84cbb44ecfe0c0f3c484fa8bab06eb3ab01216ede7957a'
name='wgpu-canvas-source-native-drive-dec13'
archive=out/(parent+'.zip')
assert sha256(archive.read_bytes()).hexdigest()==checksum
with ZipFile(archive) as base:
 m=json.loads(base.read('stage.json'))
 root,=(n for n in m['bases'] if n.endswith('🌉️source-bridge/🦀️.rs'))
 original=base.read('tree/'+root)
 assert sha256(original).hexdigest()==m['outputs'][root]
module=root.removesuffix('🦀️.rs')+'🔁️native-drive/🦀️.rs'
assert len(str(Path(module).absolute()).encode('utf-16-le'))//2<=256 and module not in m['bases']
body={root:original+'\n#[path = "🔁️native-drive/🦀️.rs"]\nmod native_drive;\npub use native_drive::{CanvasDecodedSource,CanvasSourceNativeRefusals,CanvasSourceNativeStep};\n'.encode(),
      module:(ticket/'canvas-source-native-drive-dec13.rs').read_bytes()}
parse='\n'.join(f'mod stage_{i} {{\n{text.decode()}\n}}' for i,text in enumerate(body.values()))
subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'],
               input=parse,text=True,check=True)
index=dict(id=name,version=1,lane='agent',parent=dict(name=parent+'.zip',sha256=checksum),
 bases={root:m['bases'][root],module:None},dependencies={root:m['outputs'][root]},
 requires=['persistent native receiver and owned failure custody in normal Canvas mounting'])
file=out/(name+'.zip')
with ZipFile(file,'w') as archive:
 for n,data in sorted({'stage.json':json.dumps(index,ensure_ascii=False,sort_keys=True).encode(),**{'tree/'+n:data for n,data in body.items()}}.items()):
  archive.writestr(ZipInfo(n),data,compress_type=ZIP_DEFLATED)
with ZipFile(file) as archive:
 assert archive.testzip() is None
print(name,sha256(file.read_bytes()).hexdigest())
