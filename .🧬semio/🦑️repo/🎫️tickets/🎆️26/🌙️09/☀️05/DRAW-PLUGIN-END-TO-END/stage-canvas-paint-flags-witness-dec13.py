"""🚩 Stage field-scoped paint and layout flag completion."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json
ticket = Path(__file__).resolve().parent
root = Path.cwd()
out = ticket / '🗑️generated'
parent_name = 'wgpu-mounted-canvas-receipt-witness-candidate-dec13.zip'
parent_sha = 'fdaa9f55b742d32de15fe6ec7362d0c8e1c374bafcf9fed18305db02dde332e4'
digest = lambda data:sha256(data).hexdigest()
assert digest((out/parent_name).read_bytes()) == parent_sha
items = [["🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🎞️frame-step/🦀️.rs","canvas-paint-flags-0.rs","7639fbdb76b92838a0054f766d08d055d833df292c0b609d35f793b20a563f08",True,"93cd35c14fed2a72ccfd161af11539f4032750e02a1b67b7365eaf40dcc2a501"],["🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🖥️frame-into-step-and-frame/🦀️.rs","canvas-paint-flags-1.rs","d35a7666e94e6db6d04d3c4acd7c3352df0d27d00762b9887fd9239dad47363d",True,"d4229c7516bf7d76f71d8ed8ba5e9db9b71b27a110b99377c0c704f6ce26aba1"],["🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/📌️mounted_layout/🏁️collect-publish-and-close/🦀️.rs","canvas-paint-flags-2.rs","55b9b99cda197326430d085fdcc0bbdcab51fa99e2a21c507c1b7998e52899f8",False,"ef3354097ed00cee512afcdeb89249324c6d33e382a7ab2f0bab2fa0a48c8298"]]
with ZipFile(out/parent_name) as parent:
    p = json.loads(parent.read('stage.json'))
    bases, dependencies, entries = {}, {}, {}
    for path,filename,prior,is_parent,after_hash in items:
        assert len(path.encode('utf-16-le'))//2 <= 256
        before = parent.read('tree/'+path) if is_parent else (root/path).read_bytes()
        assert digest(before) == prior, path
        after = (out/filename).read_bytes()
        assert digest(after) == after_hash, path
        bases[path] = p['bases'][path] if is_parent else prior
        if is_parent:
            assert p['outputs'][path] == prior
            dependencies[path] = prior
        entries['tree/'+path] = after
manifest = {'version':1,'id':'canvas-paint-flags-witness-dec13','lane':'agent','title':'Preserve Scene Source Stamp During Flag Updates','parent':{'name':parent_name,'sha256':parent_sha},'bases':bases,'dependencies':dependencies,'requires':['real WGPU source stamp and geometry witness integration']}
entries['stage.json'] = json.dumps(manifest,ensure_ascii=False,sort_keys=True).encode()
dest=out/(manifest['id']+'.zip')
with ZipFile(dest,'w') as archive:
    for name,data in sorted(entries.items()):
        archive.writestr(ZipInfo(name),data,compress_type=ZIP_DEFLATED)
with ZipFile(dest) as archive:
    assert archive.testzip() is None
    assert all(archive.read(k)==v for k,v in entries.items())
print('paths',len(bases),'sha256',digest(dest.read_bytes()))
