"""🎨 Stage paid compact-scope preparation and its ownership return."""
from pathlib import Path
from zipfile import ZipFile,ZipInfo,ZIP_DEFLATED
from hashlib import sha256
import json
import subprocess
ticket=Path(__file__).parent
out=ticket/'🗑️generated'
parent='wgpu-mounted-canvas-current-owner-candidate-dec13'
checksum='89fd39e82aff5a2052b7f0d7abd7cff3797fd154cbad0f71636454d72e5d00dc'
name='wgpu-canvas-mounted-painter-prepare-dec13'
archive=out/(parent+'.zip')
assert sha256(archive.read_bytes()).hexdigest()==checksum
with ZipFile(archive) as base:
 m=json.loads(base.read('stage.json'))
 endings=('🖱️scene-interaction/🦀️.rs','🖱️scene-interaction/🤝️handoff/🦀️.rs','🧰️compact-scope-build/🦀️.rs')
 scene,handoff,build=[next(n for n in m['bases'] if n.endswith(e)) for e in endings]
 original={n:base.read('tree/'+n) for n in (scene,handoff,build)}
 assert all(sha256(data).hexdigest()==m['outputs'][n] for n,data in original.items())
new=scene.removesuffix('🦀️.rs')+'🎨️painter-prepare/🦀️.rs'
assert len(new.encode('utf-16-le'))//2<=256 and new not in m['bases']
b=original[build]
a='impl CanvasCompactScopeBuild {\n    /// 📏'.encode()
assert b.count(a)==1
h=original[handoff]
assert h.count(b'fn original<T: Copy>(')==1
body={scene:original[scene]+'\n#[path = "🎨️painter-prepare/🦀️.rs"]\nmod painter_prepare;\npub use painter_prepare::*;\n'.encode(),
      handoff:h.replace(b'fn original<T: Copy>(',b'pub(super) fn original<T: Copy>('),
      build:b.replace(a,'impl CanvasCompactScopeBuild {\n    /// 🌟 Reports a sealed scope before a separate paid takeover.\n    pub fn is_ready(&self) -> bool { self.phase == BuildPhase::Ready }\n\n    /// 📏'.encode()),
      new:(ticket/'canvas-mounted-painter-prepare-dec13.rs').read_bytes()}
parse='\n'.join(f'mod stage_{i} {{\n{text.decode()}\n}}' for i,text in enumerate(body.values()))
subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'],
               input=parse,text=True,check=True)
index=dict(id=name,version=1,lane='agent',parent=dict(name=parent+'.zip',sha256=checksum),
 bases={**{n:m['bases'][n] for n in original},new:None},dependencies={n:m['outputs'][n] for n in original},
 requires=['concrete original-source producer installed on the retained cursor'])
file=out/(name+'.zip')
with ZipFile(file,'w') as archive:
 for n,data in sorted({'stage.json':json.dumps(index,ensure_ascii=False,sort_keys=True).encode(),**{'tree/'+n:data for n,data in body.items()}}.items()):
  archive.writestr(ZipInfo(n),data,compress_type=ZIP_DEFLATED)
with ZipFile(file) as archive:
 assert archive.testzip() is None
print(name,sha256(file.read_bytes()).hexdigest())
