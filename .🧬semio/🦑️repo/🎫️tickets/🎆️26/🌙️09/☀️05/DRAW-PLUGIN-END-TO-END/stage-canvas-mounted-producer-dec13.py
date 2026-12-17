"""🏗️ Stage the concrete mounted Canvas producer on the converged renderer candidate."""
from pathlib import Path
from zipfile import ZipFile,ZipInfo,ZIP_DEFLATED
from hashlib import sha256
import json
import subprocess
ticket=Path(__file__).parent
out=ticket/'🗑️generated'
parent='wgpu-mounted-canvas-candidate-reconciled-dec13'
checksum='11393ce285686acdbe3fbbac69d66d11ec18be35c6122290b30e4a8c1eb6eb36'
name='wgpu-canvas-mounted-producer-dec13'
archive=out/(parent+'.zip')
assert sha256(archive.read_bytes()).hexdigest()==checksum
with ZipFile(archive) as base:
 m=json.loads(base.read('stage.json'))
 root,=(n for n in m['bases'] if n.endswith('🖱️scene-interaction/🦀️.rs'))
 original=base.read('tree/'+root)
 assert sha256(original).hexdigest()==m['outputs'][root]
module=root.removesuffix('🦀️.rs')+'🏗️producer/🦀️.rs'
assert len(str(Path(module).absolute()).encode('utf-16-le'))//2<=256 and module not in m['bases']
access='''
#[cfg(all(not(target_arch="wasm32"),not(target_os="wasi")))]
#[path = "🏗️producer/🦀️.rs"]
mod producer;
#[cfg(all(not(target_arch="wasm32"),not(target_os="wasi")))]
pub use producer::{CanvasMountedProducer,CanvasMountedProducerLimits};
'''
body={root:original+access.encode(),module:(ticket/'canvas-mounted-producer-dec13.rs').read_bytes()}
parse='\n'.join(f'mod stage_{i} {{\n{text.decode()}\n}}' for i,text in enumerate(body.values()))
subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'],
               input=parse,text=True,check=True)
index=dict(id=name,version=1,lane='agent',parent=dict(name=parent+'.zip',sha256=checksum),
 bases={root:m['bases'][root],module:None},dependencies={root:m['outputs'][root]},
 requires=['frame cursor paid producer admission, full renderer typecheck and mounted browser acceptance'])
file=out/(name+'.zip')
with ZipFile(file,'w') as archive:
 for n,data in sorted({'stage.json':json.dumps(index,ensure_ascii=False,sort_keys=True).encode(),**{'tree/'+n:data for n,data in body.items()}}.items()):
  archive.writestr(ZipInfo(n),data,compress_type=ZIP_DEFLATED)
with ZipFile(file) as archive:
 assert archive.testzip() is None
print(name,sha256(file.read_bytes()).hexdigest())
