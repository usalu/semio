"""🧭 Stage a frame-bound accepted layout witness."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json
ticket=Path(__file__).resolve().parent
out=ticket/'🗑️generated'
parent_name='wgpu-mounted-canvas-layout-budget-candidate-dec13.zip'
parent_hash='52f666e8f64a935b21db12afb13233d823d554e96f7b96ee7c7a4b92f2ae878a'
digest=lambda x:sha256(x).hexdigest()
assert digest((out/parent_name).read_bytes())==parent_hash
items=[["🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🌿️ui-tree-core-and-layout/🦀️.rs","canvas-frame-layout-stage-0.rs","9cba163e529f4c57ecfbb66ec4c57733db7aedd275a9f53c566ee892cec9958d","070b884a6ebf97bfa077f4d88af3b3a561bc8e5d3e36fd6c0ff4ddbe41bdb3b2"],["🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🪟️surfaces/🚶️retained-paint-walk-and-hits/🦀️.rs","canvas-frame-layout-stage-1.rs","fa18cac84e3ce92d4fda9ea44c8174976b48da2c1c926f013148e71142997529","47bda812568c35f5fe83233f5e29b4475bbfc8a71fd40c86c948b07986b10154"],["🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🎞️frame-step/🦀️.rs","canvas-frame-layout-stage-2.rs","93cd35c14fed2a72ccfd161af11539f4032750e02a1b67b7365eaf40dcc2a501","d08f0fe58d28ec39fc99cb4ba15129e1a965894d1ed1f0e884bd1906581bee13"],["🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🖥️frame-into-step-and-frame/🦀️.rs","canvas-frame-layout-stage-3.rs","d4229c7516bf7d76f71d8ed8ba5e9db9b71b27a110b99377c0c704f6ce26aba1","db6f5760ccaaa14e74c638efbccbc717c454afadf2a8e2e74dfd34077f80ba30"]]
with ZipFile(out/parent_name) as parent:
    p=json.loads(parent.read('stage.json'))
    bases,dependencies,entries={},{},{}
    for path,filename,before_hash,after_hash in items:
        assert len(path.encode('utf-16-le'))//2<=256
        before=parent.read('tree/'+path)
        assert digest(before)==before_hash and p['outputs'][path]==before_hash, path
        after=(out/filename).read_bytes()
        assert digest(after)==after_hash, path
        bases[path]=p['bases'][path]
        dependencies[path]=before_hash
        entries['tree/'+path]=after
manifest={'version':1,'id':'canvas-frame-layout-witness-dec13','lane':'agent','title':'Bind Frame Walk To Accepted Layout','parent':{'name':parent_name,'sha256':parent_hash},'bases':bases,'dependencies':dependencies,'requires':['prove scroll, overlay, viewport and all geometry authority through frame publication before enabling Canvas presentation']}
entries['stage.json']=json.dumps(manifest,ensure_ascii=False,sort_keys=True).encode()
dest=out/(manifest['id']+'.zip')
with ZipFile(dest,'w') as archive:
    for name,data in sorted(entries.items()):archive.writestr(ZipInfo(name),data,compress_type=ZIP_DEFLATED)
with ZipFile(dest) as archive:
    assert archive.testzip() is None
    assert all(archive.read(k)==v for k,v in entries.items())
print('paths',len(bases),'sha256',digest(dest.read_bytes()))
