from pathlib import Path
from zipfile import ZipFile,ZipInfo,ZIP_DEFLATED
from hashlib import sha256
import json
import runpy
import subprocess

ticket=Path(__file__).parent
out=ticket/'🗑️generated'
parent='wgpu-mounted-canvas-current-owner-candidate-dec13'
checksum='89fd39e82aff5a2052b7f0d7abd7cff3797fd154cbad0f71636454d72e5d00dc'
name='wgpu-canvas-native-raster-retry-dec13'
archive=out/(parent+'.zip')
assert sha256(archive.read_bytes()).hexdigest()==checksum
with ZipFile(archive) as base:
 m=json.loads(base.read('stage.json'))
 worker,=(n for n in m['bases'] if n.endswith('🪢️native-raster/🦀️.rs'))
 binary,=(n for n in m['bases'] if '🔢️binary/📥️source/' in n and n.endswith('📥️source/🦀️.rs'))
 original={n:base.read('tree/'+n) for n in (worker,binary)}
 assert all(sha256(data).hexdigest()==m['outputs'][n] for n,data in original.items())
transform=runpy.run_path(str(ticket/'transform-native-raster-worker-retry-dec13.py'))['retry_worker']
storage=original[binary].decode()
marker='    pub fn backing_ptr(&self) -> *const u8 { self.buffer.as_ptr() }\n'
assert storage.count(marker)==1
storage=storage.replace(marker,marker+(ticket/'native-raster-binary-request-reissue-dec13.rs').read_text())
data={worker:transform(original[worker].decode()).encode(),binary:storage.encode()}
parse='\n'.join(f'mod stage_{i} {{\n{text.decode()}\n}}' for i,text in enumerate(data.values()))
subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'],
               input=parse,text=True,check=True)
index=dict(id=name,version=1,lane='agent',parent=dict(name=parent+'.zip',sha256=checksum),
 bases={n:m['bases'][n] for n in data},dependencies={n:m['outputs'][n] for n in data},
 requires=['native mounted dispatch and real source retry under original turn'])
file=out/(name+'.zip')
with ZipFile(file,'w') as archive:
 for n,body in sorted({'stage.json':json.dumps(index,ensure_ascii=False,sort_keys=True).encode(),**{'tree/'+n:body for n,body in data.items()}}.items()):
  archive.writestr(ZipInfo(n),body,compress_type=ZIP_DEFLATED)
with ZipFile(file) as archive:
 assert archive.testzip() is None
print(name,sha256(file.read_bytes()).hexdigest())
