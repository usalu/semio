"""🪟 Stage bounded overlay origin snapshots."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json
ticket=Path(__file__).resolve().parent
out=ticket/'🗑️generated'
parent_name='wgpu-mounted-canvas-reserved-retirement-candidate-dec13.zip'
parent_hash='e6c644be019e0226796c9d36eb7900ee7348cfc3dc0e48ba353a5ccb4753958f'
digest=lambda x:sha256(x).hexdigest()
assert digest((out/parent_name).read_bytes())==parent_hash
items=[["🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🌿️ui-tree-core-and-layout/🦀️.rs","canvas-overlay-witness-0.rs","070b884a6ebf97bfa077f4d88af3b3a561bc8e5d3e36fd6c0ff4ddbe41bdb3b2","26b83f3f24fa4065f48e73f5b1029b400fed079d270d75ae4ee90c70f113b2a3"],["🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🦀️.rs","canvas-overlay-witness-1.rs","462c538bd3e3a088ce122a2cc7f5de35bf7f390ecd1eb26a3216d1ce8abaed54","94ef7e1d363d5de91e6c184895859d89f08f5016b366e2c8e2eee74f3eab5c18"],["🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🪟️surfaces/🚶️retained-paint-walk-and-hits/🦀️.rs","canvas-overlay-witness-2.rs","47bda812568c35f5fe83233f5e29b4475bbfc8a71fd40c86c948b07986b10154","48ae00563dafe276fc098ec6116a3f59c44adebece47848cc976e1b04f98da69"],["🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🎞️frame-step/🦀️.rs","canvas-overlay-witness-3.rs","d08f0fe58d28ec39fc99cb4ba15129e1a965894d1ed1f0e884bd1906581bee13","a4f3aaa31192966dc78fbb5493184d2473c4d4a903adbd12aaa78ab45dcf60f0"],["🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🖥️frame-into-step-and-frame/🦀️.rs","canvas-overlay-witness-4.rs","db6f5760ccaaa14e74c638efbccbc717c454afadf2a8e2e74dfd34077f80ba30","5d94c5823d8ba3a478f50cd1b5107393e026d70295781f683c256d5925f93917"],["🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/📨️scene_slots/🦀️.rs","canvas-overlay-witness-5.rs","9f67c8cf2513408ed23adb1883e735684ddde16e582e9af7038e17f77ecb3310","f8b0532cd3dd0b89a508a5da0699805e408f2c0c79e0e1822c5bdf99c9b945b1"],["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/📥️source-acquire/🦀️.rs","canvas-overlay-witness-6.rs","9a3f297f1f8cd6a82ee0585530f34c86703d26f2ff1a7b8dc93a275140361454","b3f8f0d0549573f29420a3e04d8d730f90e2f49c53f8497a8d6e53c784582bdc"],["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/📥️source-acquire/📤️custody/🦀️.rs","canvas-overlay-witness-7.rs","5874ea77795b0ef62ddfde74a77055ed84ae7ef0b05f973d33bbd27488ddb6a4","e6fbecf46518517cdb0bef8c9f55a968a415b50684a8ed565aecbd0e1e9d0ac3"],["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/📥️source-acquire/🪪️pointer/🦀️.rs","canvas-overlay-witness-8.rs","e25eaadd4642717f9fc71fb9824dde1fa0a0812c4095186a75d607026d9eedd3","b5a6b3c50f1180fc1bc7a312375ac5525c6bc8ed809614870ddb68eb9bc5f521"],["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🏗️producer/🦀️.rs","canvas-overlay-witness-9.rs","c04cd0af443ee42dc0f10a072a2f563882076a9874cf4fe18c355f2304649141","5993f4ad160dce7fb1862d12fab770b9aa2de3f2d589f962456b72bf48d46347"],["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🤝️handoff/🦀️.rs","canvas-overlay-witness-10.rs","6e24bce37f33bc9c158b83ac1833257ba3edfb95f1e8b7e831e40826ec74209d","508f60401f6250ff7f5098916ba6a8a4be6a798d9335bec94b773fa51a887a15"],["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎭️scene-state/🎬️canvas-frame-acceptance/🧰️preparation/🦀️.rs","canvas-overlay-witness-11.rs","be6f9c537314b7dc72e3b1287456c283eb70bd476a29528e428ab4631e6d4e19","fa6eabbf4cff48d029c0b058bd703bc11124d9c56568425538b176e1df5b35b7"],["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/📥️source-acquire/🪪️pointer/📷️camera/🦀️.rs","canvas-overlay-witness-12.rs","8d08c9bd1a65323aaffe20a8a120848ee398048e11f9bde2ee9ee01698f12cf3","8816b0a86881578a1f0462749fbb21ba3afde40b576e779243fea0e1ffc70681"],["🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🏁️ui-state-and-presented-input/🦀️.rs","canvas-overlay-witness-13.rs","e8fab3ddac2442312444414750d430f25121d21397a92430d6e10c5408867bad","099906af4a6e55589d03deb17474f5006256f60c0014d473a4c620d69b1f08b1"],["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🦀️.rs","canvas-overlay-witness-14.rs","30c879b33a2d21c42b405a0a88fe6c7f365f364592085cdc6d0fadc08825b313","2646e2cc5337461fb1e5586cc73f1ddc42ab87f1cb62783c3baaa8e8958a896f"]]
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
manifest={'version':1,'id':'canvas-overlay-origin-witness-dec13','lane':'agent','title':'Witness Bounded Overlay Origins','parent':{'name':parent_name,'sha256':parent_hash},'bases':bases,'dependencies':dependencies,'requires':['prove overlay router publication, ancestor scroll and viewport authority before enabling Canvas presentation','account bounded overlay snapshot work and explicit over-limit refusal']}
entries['stage.json']=json.dumps(manifest,ensure_ascii=False,sort_keys=True).encode()
dest=out/(manifest['id']+'.zip')
with ZipFile(dest,'w') as archive:
    for name,data in sorted(entries.items()):archive.writestr(ZipInfo(name),data,compress_type=ZIP_DEFLATED)
with ZipFile(dest) as archive:
    assert archive.testzip() is None
    assert all(archive.read(k)==v for k,v in entries.items())
print('paths',len(bases),'sha256',digest(dest.read_bytes()))
