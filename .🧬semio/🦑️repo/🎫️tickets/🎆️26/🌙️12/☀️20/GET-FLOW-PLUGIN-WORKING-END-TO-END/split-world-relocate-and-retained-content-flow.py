"""✂️ Splits the relocate gesture of the world interaction and the paint and canvas content stores of the retained tree into
their own crates, without behaviour change; run once on the frozen build copy."""
import json
import os

os.chdir('/private/tmp/claude-501/flowapp')
TREE = '🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes'
WORLD = '🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world'
INTERACTION = WORLD + '/🧵️interaction'
RELOCATE = WORLD + '/🚚️relocate'


def read(path):
    with open(path, encoding='utf-8') as handle:
        return handle.read()


def write(path, text):
    os.makedirs(os.path.dirname(path) or '.', exist_ok=True)
    with open(path, 'w', encoding='utf-8') as handle:
        handle.write(text)


def edit(path, old, new):
    text = read(path)
    assert text.count(old) == 1, (path, old, text.count(old))
    write(path, text.replace(old, new))


def cut(text, start, end):
    a = text.index(start)
    b = text.index(end, a)
    return text[:a] + text[b:], text[a:b]


def project(folder, name, tags):
    write(folder + '/📦️packages/🦀️rust/📋️project.json', json.dumps({'name': name, 'tags': tags}, indent=2, ensure_ascii=False) + '\n')


def manifest(folder, up, name, identifier, role, description, dependencies, version='version = "0.1.0"\nedition = "2021"'):
    write(folder + '/📦️packages/🦀️rust/Cargo.toml', f'''[package]
workspace = "{'/'.join(['..'] * up)}"
name = "{name}"
{version}
rust-version.workspace = true
description = "{description}"

[package.metadata.semio]
role = "{role}"
id = "{identifier}"

[package.metadata.semio.rust-source-boundary]
maxSourceBytes = 262144
maxSourceFiles = 32
maxActiveLines = 4000

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

{dependencies}''')


def members(path, anchor, entries):
    edit(path, anchor, anchor + ''.join(f'    "{entry}/📦️packages/🦀️rust",\n' for entry in entries))


# region retained content stores
UI = '../../../../../..'
dependencies = f'''[dependencies]
ui_contract = {{ path = "{UI}/🧬️contract/📦️packages/🦀️rust", package = "semio-ui-contract" }}
ui_scene = {{ path = "{UI}/🎬️scene/📦️packages/🦀️rust", package = "semio-ui-scene" }}
serde = {{ version = "1.0.219", features = ["derive"] }}
serde_json = "1.0.140"
'''
nodes = TREE + '/📦️packages/🦀️rust/Cargo.toml'
declared = ''
for module, folder, short, description in [('paint_content', '🎨️paint-content', 'paint-content', 'Retained UI: the content of each mounted paint surface and what to ask for next'),
                                           ('canvas_content', '🧊️canvas-content', 'canvas-content', 'Retained UI: the canvas picture of each mounted manifest surface')]:
    crate = 'semio-ui-retained-tree-' + short
    manifest(f'{TREE}/{folder}', 8, crate, 'ui-retained-tree-' + short, 'framework', description, dependencies, 'version.workspace = true\nedition.workspace = true')
    project(f'{TREE}/{folder}', f'@semio-tech/framework-ui-retained-tree-{short}-rs', ['scope:framework', 'language:rust'])
    edit(TREE + '/🦀️.rs', f'#[path = "{folder}/🦀️.rs"]\npub mod {module};\n', f'pub use semio_ui_retained_tree_{module} as {module};\n')
    declared += f'{crate} = {{ path = "../../{folder}/📦️packages/🦀️rust" }}\n'
edit(nodes, '[dependencies]\n', '[dependencies]\n' + declared)
members('🧰️framework/Cargo.toml', '    "🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/📦️packages/🦀️rust",\n',
        ['🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🎨️paint-content', '🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🧊️canvas-content'])
# endregion

# region relocate gesture
file = INTERACTION + '/🌪️vortex-relocate-and-terrain/🦀️.rs'
source = read(file)
source, position = cut(source, "/// 📍️ One instance's own world ORIGIN", '#[cfg(any(test, feature = "testkit"))]\npub(super) fn update_dragged_instance_position')
source, gesture = cut(source, '/// 📏️ `GUMBALL_TRANSFORM_EPSILON`', '//#endregion WorldRelocateGesture')
source, snap = cut(source, 'fn snap_world_point_to_grid(', "/// 👻️ Updates the live catalogue-drop ghost")
source = source.replace('//#region WorldRelocateGesture\n', '').replace('//#endregion WorldRelocateGesture\n\n', '').replace('//#endregion WorldRelocateGesture\n', '')
source = source.replace('vortex arrows, relocate drag, catalogue drop preview', 'vortex arrows, catalogue drop preview')
write(file, source)
position = position.replace('pub(super) fn object_world_position', 'pub fn object_world_position')
gesture = gesture.replace('pub(crate) fn plan_world3d_relocate', 'pub fn plan_world3d_relocate')
snap = snap.replace('fn snap_world_point_to_grid(', '/// 🧲️ A world point snapped to the ground grid while grid snapping is on.\npub fn snap_world_point_to_grid(')
write(RELOCATE + '/🦀️.rs', '''//! 🚚️ World3d relocate gesture: which object a press grabs, the ghost that follows the drag and the one plan its release publishes.
//!
//! Crate `semio-os-infinite-world-relocate`; a downward producer of the infinite world family (wasi-excluded except tests).

#![cfg(any(test, not(all(target_arch = "wasm32", target_env = "p2"))))]

use semio_os_infinite_world_components::{World3dRelocatePlane, World3dRelocateSession, WorldCameraState, WorldGumballState, WorldSceneState, WorldSelectionState};
use semio_os_infinite_world_cursors::world3d_axis_plane_pick;
use semio_os_infinite_world_model::{WorldFlatAction, WorldFlatActionKind, WorldInteractionPlan, WorldSessionState};
use ui_scene::math::Mat4;

''' + position + gesture.rstrip() + '\n\n' + snap.rstrip() + '\n')

root = INTERACTION + '/🦀️.rs'
edit(root, '#[path = "🌪️vortex-relocate-and-terrain/🦀️.rs"]\n', '''use semio_os_infinite_world_relocate::{object_world_position, plan_world3d_relocate, snap_world_point_to_grid};
pub use semio_os_infinite_world_relocate::{world3d_begin_relocate_drag, world3d_cancel_relocate_drag, world3d_end_relocate_drag, world3d_relocate_active, world3d_relocate_dispatch_args, world3d_relocate_drag_target, world3d_relocate_mode, world3d_update_relocate_drag};

#[path = "🌪️vortex-relocate-and-terrain/🦀️.rs"]
''')
MODULES = '../../../../../../../../🔨️modules'
manifest(RELOCATE, 9, 'semio-os-infinite-world-relocate', 'os-infinite-world-relocate', 'product', 'World3d relocate gesture: grab target, drag ghost and the plan its release publishes', f'''[dependencies]
semio-os-infinite-world-model = {{ path = "../../../🗃️model/📦️packages/🦀️rust" }}
semio-os-infinite-world-components = {{ path = "../../../🧩️components/📦️packages/🦀️rust" }}
semio-os-infinite-world-cursors = {{ path = "../../../🧲️cursors/📦️packages/🦀️rust" }}
ui_scene = {{ path = "{MODULES}/🖱️ui/🎬️scene/📦️packages/🦀️rust", package = "semio-ui-scene" }}
''')
project(RELOCATE, '@semio-tech/os-infinite-world-relocate-rs', ['language:rust', 'role:product', 'family:infinite'])
handle = 'semio-os-infinite-world-handle-drag = { path = "../../../🧲️handle-drag/📦️packages/🦀️rust" }\n'
edit(INTERACTION + '/📦️packages/🦀️rust/Cargo.toml', handle, handle + 'semio-os-infinite-world-relocate = { path = "../../../🚚️relocate/📦️packages/🦀️rust" }\n')
for path, prefix in [('🧰️framework/Cargo.toml', ''), ('Cargo.toml', '🧰️framework/')]:
    members(path, f'    "{prefix}🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧵️interaction/📦️packages/🦀️rust",\n', [prefix + '🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🚚️relocate'])
# endregion
