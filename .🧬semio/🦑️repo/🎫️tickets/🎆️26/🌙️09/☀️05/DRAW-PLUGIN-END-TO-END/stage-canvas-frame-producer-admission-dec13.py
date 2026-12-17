from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
out=ticket/'🗑️generated'
parent=out/'wgpu-mounted-canvas-producer-candidate-dec13.zip'
receipt=out/'wgpu-canvas-frame-receipt-dec13.zip'
assert sha256(parent.read_bytes()).hexdigest()=='816492fdc5e3820fbfe237f420b77a0b41b0a73fd611c8cc6d951e4b2ea07ea6'
assert sha256(receipt.read_bytes()).hexdigest()=='7a5268819c13b95b657d17f560bab8845e448389d7ba0d0cf76525ce1c07eb36'
with ZipFile(parent) as z, ZipFile(receipt) as r:
    manifest=json.loads(z.read('stage.json'))
    name=next(n for n in z.namelist() if n.endswith('📄️retained-document-consumer/🦀️.rs'))
    path=name.removeprefix('tree/')
    old=z.read(name).decode()
    new=r.read(name).decode()
    old_receipt=json.loads(r.read('stage.json'))
    assert old_receipt['dependencies'][path]==sha256(old.encode()).hexdigest()
new+='\n'+(ticket/'canvas-frame-producer-admission-dec13.rs').read_text()
stage={'version':1,'id':'wgpu-canvas-frame-producer-admission-dec13','lane':'agent','parent':{'name':parent.name,'sha256':sha256(parent.read_bytes()).hexdigest()},'bases':{path:manifest['bases'][path]},'dependencies':{path:sha256(old.encode()).hexdigest()},'requires':['scheduler owns limits and pending producer until installation or paid cancellation','producer and frame receipt errors must be retained by their calling owner','managed scene paint remains gated until disjoint original loans and recovery are composed']}
dest=out/(stage['id']+'.zip')
with ZipFile(dest,'w') as z:
    for key,value in sorted({'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),'tree/'+path:new.encode()}.items()):
        z.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print('stage',sha256(dest.read_bytes()).hexdigest())
