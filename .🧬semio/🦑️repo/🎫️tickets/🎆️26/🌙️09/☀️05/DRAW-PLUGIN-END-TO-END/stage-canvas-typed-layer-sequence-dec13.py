"""🧩 Stage the typed dual-source owner over the immutable record-sequence peer."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZipFile,ZipInfo,ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent;generated=ticket/'🗑️generated'
parent=generated/'wgpu-canvas-immutable-record-sequence-dec13.zip'
reuse=generated/'wgpu-canvas-reuse-record-parser-dec13.zip'
projection=ticket/'canvas-layer-projection-subset-guard-dec13.json'
with ZipFile(parent) as z:
    old=json.loads(z.read('stage.json'));root,=[p for p in old['bases'] if p.endswith('🖱️ui-engine/🦀️.rs')];root_text=z.read('tree/'+root).decode()
assert sha256(Path(root).read_bytes()).hexdigest()==old['bases'][root]
new='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🧺️typed-layers/🦀️.rs'
assert len(str(Path.cwd()/new))<=256 and not Path(new).exists()
anchor='pub mod canvas_record_sequence;\n'
assert root_text.count(anchor)==1
root_next=root_text.replace(anchor,anchor+'\n#[path = "../../../🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🧺️typed-layers/🦀️.rs"]\npub mod canvas_typed_layers;\n')
source=(ticket/'canvas-typed-layer-sequence-dec13.rs').read_text()
guard=json.loads(projection.read_text());name='wgpu-canvas-typed-layers-dec13'
stage={'version':1,'id':name,'lane':'agent','title':'Build Private Typed Canvas Layers','bases':{root:old['bases'][root],new:None},'dependencies':{root:{'stage':parent.stem,'sha256':sha256(root_text.encode()).hexdigest()}},'requires':{'record_parser_reuse':sha256(reuse.read_bytes()).hexdigest(),'typed_projection_patch':guard['patch_sha256']}}
entries={'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),'tree/'+root:root_next.encode(),'tree/'+new:source.encode()}
destination=generated/(name+'.zip')
with ZipFile(destination,'w') as z:
    for key,value in sorted(entries.items()):z.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
with ZipFile(destination) as z:assert z.testzip() is None
print('stage',sha256(destination.read_bytes()).hexdigest(),'source',sha256(source.encode()).hexdigest())
