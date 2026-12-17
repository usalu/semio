from pathlib import Path
from zipfile import ZipFile,ZipInfo,ZIP_DEFLATED
from hashlib import sha256
import json
p=Path(__file__).parent/'🗑️generated'
parent='wgpu-mounted-canvas-original-owner-candidate-dec13'
name='wgpu-mounted-canvas-current-owner-candidate-dec13'
decoder='wgpu-canvas-same-turn-decoder-dec13'
old='8ae9fb3de3717094c0a0ee93f6375a640b6f3dc92234b23eb6df6f598236610a'
new='c9b92cd938c88d37c92d53d02b14263aa005073da07f2c872ed993c4a4aa8444'
def load(name,expected):
 f=p/(name+'.zip')
 assert sha256(f.read_bytes()).hexdigest()==expected
 with ZipFile(f) as z:
  m=json.loads(z.read('stage.json'))
  return m,{n:z.read('tree/'+n) for n in m['bases']}
m,files=load(parent,old)
d,decoder_files=load(decoder,new)
for path,data in decoder_files.items():
 assert m['bases'][path]==d['bases'][path]
 files[path]=data
path,=(n for n in files if n.endswith('🎯️targets/🧊️wgpu/🎭️scene-state/🦀️.rs'))
text=files[path].decode()
before='CanvasSceneBase, CanvasScenePrepareBegin, CanvasScenePrepareStamp,\n    CanvasScenePrepareStep, CanvasSceneUpdate, CanvasSceneUpdatePrepare, CanvasSceneUpdates'
prior='pub use canvas_frame_acceptance::{CanvasScenePrepareBegin,CanvasScenePrepareStep,CanvasSceneUpdatePrepare};'
assert text.count(before)==text.count(prior)==1
text=text.replace(before,'CanvasSceneBase, CanvasSceneUpdate, CanvasSceneUpdates')
text=text.replace(prior,prior.replace('CanvasScenePrepareBegin,','CanvasScenePrepareBegin,CanvasScenePrepareStamp,'))
files[path]=text.encode()
m.update(id=name,parent=dict(id=parent,sha256=old),outputs={n:sha256(data).hexdigest() for n,data in files.items()})
m['components'][decoder]=new
archive=p/(name+'.zip')
with ZipFile(archive,'w') as z:
 for n,data in sorted({'stage.json':json.dumps(m,ensure_ascii=False,sort_keys=True).encode(),**{'tree/'+n:data for n,data in files.items()}}.items()):
  z.writestr(ZipInfo(n),data,compress_type=ZIP_DEFLATED)
with ZipFile(archive) as z:
 assert z.testzip() is None
print(name,sha256(archive.read_bytes()).hexdigest(),len(files))
