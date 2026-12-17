from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
out=ticket/'🗑️generated'
parent=out/'wgpu-mounted-canvas-pointer-contract-dec13.zip'
assert sha256(parent.read_bytes()).hexdigest()=='35f1da6018cca6537a5c625e95d8793a23e6adbb24e34dde0ce14f9c6e1f9cc9'
with ZipFile(parent) as z:
    manifest=json.loads(z.read('stage.json'))
    name=next(n for n in z.namelist() if n.endswith('🖱️ui-engine/🦀️.rs'))
    root=Path(name.removeprefix('tree/')); old=z.read(name).decode()
path='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🌉️source-bridge/🦀️.rs'
assert len(str(Path.cwd()/path))<=256 and not Path(path).exists()
anchor='pub mod canvas_mounted_source_acquire;\n';assert old.count(anchor)==1
new=old.replace(anchor,anchor+'\n#[path = "../../../🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🌉️source-bridge/🦀️.rs"]\npub mod canvas_source_sequence_bridge;\n')
source=(ticket/'canvas-source-sequence-bridge-dec13.rs').read_text()
stage={'version':1,'id':'wgpu-canvas-source-sequence-bridge-dec13','lane':'agent','parent':{'name':parent.name,'sha256':sha256(parent.read_bytes()).hexdigest()},'bases':{str(root):manifest['bases'][str(root)],path:None},'dependencies':{str(root):sha256(old.encode()).hexdigest()},'requires':['actual paired-owner processing and native UI integration']}
entries={'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),'tree/'+str(root):new.encode(),'tree/'+path:source.encode()}
dest=out/(stage['id']+'.zip')
with ZipFile(dest,'w') as z:
    for key,value in sorted(entries.items()):z.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print('stage',sha256(dest.read_bytes()).hexdigest(),'source',sha256(source.encode()).hexdigest())
