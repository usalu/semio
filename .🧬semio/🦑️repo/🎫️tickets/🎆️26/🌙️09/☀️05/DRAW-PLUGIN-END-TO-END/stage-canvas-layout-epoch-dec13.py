"""📐 Stage a checked accepted-layout epoch over the exact Canvas parent."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json
ticket=Path(__file__).resolve().parent
out=ticket/'🗑️generated'
parent_name='wgpu-mounted-canvas-paint-route-candidate-dec13.zip'
parent_hash='bd96b77d0e2901836f98e2091067251281e8e2b93106ea5e3093fdf83388b459'
digest=lambda x:sha256(x).hexdigest()
assert digest((out/parent_name).read_bytes())==parent_hash
items=[["🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🌿️ui-tree-core-and-layout/🦀️.rs","canvas-layout-epoch-stage-0.rs","c6a46be3540b77db25d13d4739266a379fa5336acaff2252f185bd081a51e2bd","9cba163e529f4c57ecfbb66ec4c57733db7aedd275a9f53c566ee892cec9958d"],["🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/📌️mounted_layout/🏁️collect-publish-and-close/🦀️.rs","canvas-layout-epoch-stage-1.rs","ef3354097ed00cee512afcdeb89249324c6d33e382a7ab2f0bab2fa0a48c8298","4c47cdae40b4fe6274926269498280bf22fc405bf706ab742322440c4a72245d"],["🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/📨️scene_slots/🦀️.rs","canvas-layout-epoch-stage-2.rs","32a700d203d0bdb2d7fc4576622e92cc2f66543bfeaa8225188745bb72a0dc53","9f67c8cf2513408ed23adb1883e735684ddde16e582e9af7038e17f77ecb3310"],["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/📥️source-acquire/🦀️.rs","canvas-layout-epoch-stage-3.rs","cfd93654ec07ea3cd7493f54dcdfd017fa7abf019f7f586446adb7dc30a3c4ec","9a3f297f1f8cd6a82ee0585530f34c86703d26f2ff1a7b8dc93a275140361454"],["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/📥️source-acquire/📤️custody/🦀️.rs","canvas-layout-epoch-stage-4.rs","e1cf6540319cceda3c45e1e9b9ef1484b7918f89d97e2cca021a7569ded51bdd","5874ea77795b0ef62ddfde74a77055ed84ae7ef0b05f973d33bbd27488ddb6a4"],["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/📥️source-acquire/🪪️pointer/🦀️.rs","canvas-layout-epoch-stage-5.rs","28085a4d34be688924cb658343caaef64f43cce412b0c79bf65dee8249db287a","e25eaadd4642717f9fc71fb9824dde1fa0a0812c4095186a75d607026d9eedd3"],["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🏗️producer/🦀️.rs","canvas-layout-epoch-stage-6.rs","70f9069b837edccd3edb3b96704084b7334efb19cb7e76e7dfc9d89861870544","c04cd0af443ee42dc0f10a072a2f563882076a9874cf4fe18c355f2304649141"],["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🤝️handoff/🦀️.rs","canvas-layout-epoch-stage-7.rs","299392b3a4778a927603e8e027b262f8616bfb4b6149d6d2996184fb132977a0","6e24bce37f33bc9c158b83ac1833257ba3edfb95f1e8b7e831e40826ec74209d"],["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎭️scene-state/🎬️canvas-frame-acceptance/🧰️preparation/🦀️.rs","canvas-layout-epoch-stage-8.rs","7cbf8a80f00abb91cddd5308eb0d306be885f2c5d114dd2b612e2752ed377b09","be6f9c537314b7dc72e3b1287456c283eb70bd476a29528e428ab4631e6d4e19"],["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/📥️source-acquire/🪪️pointer/📷️camera/🦀️.rs","canvas-layout-epoch-stage-9.rs","d0c2efbc5d45d8996fedca69ba94253ab0b80fb3f42974d3c4e9ee0418424468","8d08c9bd1a65323aaffe20a8a120848ee398048e11f9bde2ee9ee01698f12cf3"],["🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🏁️ui-state-and-presented-input/🦀️.rs","canvas-layout-epoch-stage-10.rs","11c80e5f6c8bec7cdca17b1b28253b2f4581df2e1bd7ef9594ee7c140531685a","e8fab3ddac2442312444414750d430f25121d21397a92430d6e10c5408867bad"],["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🦀️.rs","canvas-layout-epoch-stage-11.rs","d5e6d42e64741298c246789681b751b95cc6d73d5129805963c9db327b0e776c","30c879b33a2d21c42b405a0a88fe6c7f365f364592085cdc6d0fadc08825b313"]]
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
manifest={'version':1,'id':'canvas-layout-publication-epoch-dec13','lane':'agent','title':'Witness Accepted Canvas Layout Publications','parent':{'name':parent_name,'sha256':parent_hash},'bases':bases,'dependencies':dependencies,'requires':['prove ancestor, scroll, overlay, viewport and presentation geometry authority before enabling Canvas presentation']}
entries['stage.json']=json.dumps(manifest,ensure_ascii=False,sort_keys=True).encode()
dest=out/(manifest['id']+'.zip')
with ZipFile(dest,'w') as archive:
    for name,data in sorted(entries.items()):archive.writestr(ZipInfo(name),data,compress_type=ZIP_DEFLATED)
with ZipFile(dest) as archive:
    assert archive.testzip() is None
    assert all(archive.read(k)==v for k,v in entries.items())
print('paths',len(bases),'sha256',digest(dest.read_bytes()))
