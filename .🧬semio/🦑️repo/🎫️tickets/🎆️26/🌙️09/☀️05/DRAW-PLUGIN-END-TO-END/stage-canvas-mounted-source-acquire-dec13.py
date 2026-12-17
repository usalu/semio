"""🧩 Stage mounted source acquisition over the guarded content-revision peer."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile,ZipInfo,ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent;out=ticket/'🗑️generated';parent=out/'wgpu-mounted-canvas-stable-preparation-dec13.zip';revision=out/'wgpu-canvas-scene-content-revision-dec13.zip'
assert sha256(parent.read_bytes()).hexdigest()=='897e09b45e9dfec104a5a2913e3b99e14eb06f092f364dd32e9a279c3743065b'
with ZipFile(parent) as z:
    manifest=json.loads(z.read('stage.json'));name=next(n for n in z.namelist() if n.endswith('🖱️ui-engine/🦀️.rs'));root=Path(name.removeprefix('tree/'));root_text=z.read(name).decode()
assert sha256(root.read_bytes()).hexdigest()==manifest['bases'][str(root)]
path='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/📥️source-acquire/🦀️.rs'
assert len(str(Path.cwd()/path))<=256 and not Path(path).exists()
anchor='pub mod canvas_record_sequence;\n';assert root_text.count(anchor)==1
root_next=root_text.replace(anchor,anchor+'\n#[path = "../../../🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/📥️source-acquire/🦀️.rs"]\npub mod canvas_mounted_source_acquire;\n')
source=(ticket/'canvas-mounted-source-acquire-dec13.rs').read_text();name='wgpu-canvas-mounted-source-acquire-dec13'
stage={'version':1,'id':name,'lane':'agent','title':'Acquire Witnessed Mounted Canvas Sources','bases':{str(root):manifest['bases'][str(root)],path:None},'dependencies':{str(root):{'stage':parent.stem,'sha256':sha256(root_text.encode()).hexdigest()}},'requires':{'mounted_preparation':sha256(parent.read_bytes()).hexdigest(),'scene_content_revision':sha256(revision.read_bytes()).hexdigest(),'overlay_schema':'required before activation','final_revision_check':'required before activation'}}
entries={'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),'tree/'+str(root):root_next.encode(),'tree/'+path:source.encode()};dest=out/(name+'.zip')
with ZipFile(dest,'w') as z:
    for key,value in sorted(entries.items()):z.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
with ZipFile(dest) as z:assert z.testzip() is None
print('stage',sha256(dest.read_bytes()).hexdigest(),'source',sha256(source.encode()).hexdigest())
