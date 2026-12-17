"""🪪 Build guarded mounted source-stamp propagation patch."""
from pathlib import Path
from difflib import unified_diff
from hashlib import sha256
from zipfile import ZipFile
import json
ticket = Path(__file__).resolve().parent
parent = ticket / '🗑️generated/wgpu-mounted-canvas-managed-loan-candidate-dec13.zip'
assert sha256(parent.read_bytes()).hexdigest() == '8f2ca02bc89f823d3cd784f903bbc0794c11ebdb7fd27c79cd3a5c731a45c7d6'
items = [["tree/🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/📨️scene_slots/🦀️.rs","canvas-claim-propagation-0.rs","c2bc6a11c4c8d84c951261431399ff4867641ddbca76316abce5dc5f9b1971af"],["tree/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/📥️source-acquire/🦀️.rs","canvas-claim-propagation-1.rs","f3569f56f8d051aed3f68a896d963c5c02d5b520719051a953168a38285ab6c8"],["tree/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/📥️source-acquire/📤️custody/🦀️.rs","canvas-claim-propagation-2.rs","96a4a00e14ecfe9ec5729802dfee09eef30538d853ad569ad67ec5a243736dc7"],["tree/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/📥️source-acquire/🪪️pointer/🦀️.rs","canvas-claim-propagation-3.rs","baf7bc78b5d139d297e2cc0ebf56f4ad10f6e7fc77ccc47e52ce91283ca88207"],["tree/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🏗️producer/🦀️.rs","canvas-claim-propagation-4.rs","ffbfda19ed162469a44845fd8f49954f12fc41943d464b457263c3e654f319b4"],["tree/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🤝️handoff/🦀️.rs","canvas-claim-propagation-5.rs","00558196f47c9af0dbe6ea7f089024b30cff66ea1716427b8d8275e7482224d9"],["tree/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎭️scene-state/🎬️canvas-frame-acceptance/🧰️preparation/🦀️.rs","canvas-claim-propagation-6.rs","b930480fd03c3f3562c7bf074f51e837fcc16c7d64fe3ca53e52986e1fbde391"],["tree/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/📥️source-acquire/🪪️pointer/📷️camera/🦀️.rs","canvas-claim-propagation-7.rs","3afadd63aae61a4a61290a29f8343fec97fa69fe882dd12a9eb88d220bdc4827"],["tree/🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🏁️ui-state-and-presented-input/🦀️.rs","canvas-claim-propagation-8.rs","ab92572faf2b48d8a39cac07b6f17fcbdedaeef3c2771d44efcb4eb32e45a08d"],["tree/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🦀️.rs","canvas-claim-propagation-9.rs","544fb3e9f98f0521c280219ac9626e238d6167d515a963b5a071bceb03a15c57"]]
parts = []
bases = {}
with ZipFile(parent) as archive:
    for key, candidate_file, expected in items:
        before = archive.read(key)
        assert sha256(before).hexdigest() == expected
        after = (ticket / '🗑️generated' / candidate_file).read_bytes()
        source = key.removeprefix('tree/')
        bases[source] = expected
        parts.extend(unified_diff(before.decode().splitlines(keepends=True), after.decode().splitlines(keepends=True), fromfile='a/' + source, tofile='b/' + source))
(ticket / 'canvas-source-stamp-propagation-dec13.guarded.patch').write_text(''.join(parts))
(ticket / 'canvas-source-stamp-propagation-dec13.guard.json').write_text(json.dumps({'parent_sha256':'8f2ca02bc89f823d3cd784f903bbc0794c11ebdb7fd27c79cd3a5c731a45c7d6','requires_field_patch_sha256':'6500d36ee23c852395f06d20ed1906ed9ce12f816817f8d3514ada295bc06690','parent_paths':bases,'status':'experimental; tree incarnation required'},ensure_ascii=False,indent=2)+'\n')
