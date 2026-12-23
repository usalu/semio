"""🫙️ Mounts the blob port and the raster image tile commands in a frozen copy of the sources. Also applies `tiles-image-tiles-retry.patch` (retry while blobs are missing) and the lock file lines.
The two image tile commands get a crate of their own (`tiles-image-tile-commands.patch`): `editor-commands`, which holds the
command enum, has no room for their sources.
The blob port and request registry tests become test targets of the actor host crate (`tiles-actor-host-test-targets.patch`):
with the blob port mounted, its unit test build has more lines than a crate may have.
Usage: tiles-overlay.py <copy root>"""
import os, sys
R=os.path.abspath(sys.argv[1])+'/'
assert R.startswith('/private/tmp/'), 'the mounts go into a frozen copy only'
M=R+'🧰️framework/🛍️products/💻️os/🔨️modules/'
H=M+'🔌️plugin/🌐host/'
W=R+'✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/'
E=W+'🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/'
def edit(path, anchor, add, before=False, once=True):
    s=open(path).read()
    assert s.count(anchor)==1,(path,anchor,s.count(anchor))
    open(path,'w').write(s.replace(anchor, add+anchor if before else anchor+add))
edit(H+'🦀️.rs','pub use body::BodyReader;\n','#[path = "🫙️blob-port/🦀️.rs"]\npub mod blob_port;\n')
edit(H+'📮️requests/🦀️.rs','mod retained;\n','#[path = "🫙️abandon/🦀️.rs"]\nmod abandon;\n')
edit(M+'🔌️plugin/🪝️mounts/⚛️wp4-reactor/🦀️.rs','    pub use semio_plugin_reactor_turn::turn_close_step::*;\n','    pub use semio_plugin_reactor_tasks::tasks_extension_continuation::host_for_instance;\n')
C=E+'🎮️commands/🦀️.rs'
edit(C,'    #[path="🖼️pixel-edit/🦀️.rs"]\n','    pub use semio_s_artifact_raster_raster_editor_commands_image_tiles::commands::{load_image_tiles, store_image_tiles};\n',before=True)
edit(C,'        "cancelTextEdit" as "cancel-text-edit" => cancel_text_edit::CancelTextEdit,\n','        "storeImageTiles" as "store-image-tiles" => store_image_tiles::StoreImageTiles,\n        "loadImageTiles" as "load-image-tiles" => load_image_tiles::LoadImageTiles,\n')
edit(C,'use crate::commands::import_png;\n','use crate::commands::{load_image_tiles, store_image_tiles};\n')
edit(E+'🔁️action-bridge/🦀️.rs','        "deselectPixels" => RasterCommand::DeselectPixels(decode(action, plain())?),\n','        "storeImageTiles" => RasterCommand::StoreImageTiles(decode(action, plain())?),\n        "loadImageTiles" => RasterCommand::LoadImageTiles(decode(action, plain())?),\n')
P=E+'🔌️app-assembly/🦀️.rs'
s=open(P).read().split('\n')
rows={'.command(semio_plugin::CommandDefinition::bounded_catalog("deselectPixels"':[('storeImageTiles','Store Image Tiles','Bildkacheln speichern'),('loadImageTiles','Load Image Tiles','Bildkacheln laden')],
 '.action_describe("deselectPixels"':[('storeImageTiles',"Stores the document's images as content tiles.","Speichert die Bilder des Dokuments als Inhaltskacheln."),('loadImageTiles',"Loads the document's image tiles.","Lädt die Bildkacheln des Dokuments.")],
 '.action_interactive_job("deselectPixels"':[('storeImageTiles',),('loadImageTiles',)]}
for key,new in rows.items():
    at=[i for i,l in enumerate(s) if key in l]; assert len(at)==1,(key,at)
    i=at[0]; line=s[i]; ind=line[:len(line)-len(line.lstrip())]; add=[]
    for n in new:
        if key.startswith('.command'): add.append(f'{ind}.command(semio_plugin::CommandDefinition::bounded_catalog("{n[0]}", LocalizedLabel::native("{n[1]}", "{n[2]}"), "document", ActionKind::View))')
        elif key.startswith('.action_describe'): add.append(f'{ind}.action_describe("{n[0]}", LocalizedLabel::native("{n[1]}", "{n[2]}"))')
        else: add.append(f'{ind}.action_interactive_job("{n[0]}", InteractiveJobClassification::Migrated)')
    s[i+1:i+1]=add
open(P,'w').write('\n'.join(s))
A=E+'🖥️app/🦀️.rs'
edit(A,'pub(super) struct RasterPixelEditProofs;\n','''use semio_s_artifact_raster_raster_editor_image_tiles::{load_effect, raster_image_tiles_contract, ImageTilesWork, RasterImageTilesJobFactory, RASTER_IMAGE_TILES_RAW_BYTES};
pub(super) struct RasterImageTilesProofs;
impl RasterImageTilesProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner:EditorApp<RasterPlayApp>,
        owner_file:"✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller:"s.raster.raster@1/*#editor",
        artifact_schema:"raster.document",
        factory:"RasterImageTilesJobFactory",
        factory_type:RasterImageTilesJobFactory<EditorApp<RasterPlayApp>>,
        tools:{"storeImageTiles"=>raster_image_tiles_contract(),"loadImageTiles"=>raster_image_tiles_contract()}
    }
}
''')
edit(A,'RasterCommandProofs::bounded_first_step_tool_proofs().into_iter()','.chain(RasterImageTilesProofs::bounded_first_step_tool_proofs())')
edit(A,'        registry.register(RasterGeometryJobFactory::new(&controller_id))?;\n','        registry.register(RasterImageTilesJobFactory::<EditorApp<Self>>::new(&controller_id))?;\n',before=True)
s=open(A).read()
i=s.index('if original.tool_id=="selectPixels"{'); i=s.rfind('\n',0,i)+1
branch=''.join(f'''        if original.tool_id == "{t}" {{
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, RasterCommand::command_id, RASTER_IMAGE_TILES_RAW_BYTES, RASTER_RETAINED_WORK_ITEMS, false, |_| ImageTilesWork::<{v}>::default());
        }}
''' for t,v in [('storeImageTiles','false'),('loadImageTiles','true')])
open(A,'w').write(s[:i]+branch+s[i:])
edit(A,'    fn bounded_first_step_tool_proofs()->Vec<semio_plugin::ArtifactBoundedFirstStepProof> {','''    fn pending_effects(_owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, doc: &semio_plugin::ArtifactPendingView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>, _view: Option<&semio_plugin::ViewModel>) -> Vec<semio_plugin::Effect> {
        let operation = doc.render_operation();
        load_effect(operation.app_instance_id, operation.canonical_base_revision, !doc.snapshot.assets.is_empty()).into_iter().collect()
    }
''',before=True)
edit(E+'📦️packages/🦀️rust/Cargo.toml','semio-s-artifact-raster-raster-editor-geometry-work = { workspace = true }\n','semio-s-artifact-raster-raster-editor-image-tiles = { workspace = true }\n')
s=open(W+'Cargo.toml').read()
assert 'dependencies.semio-s-artifact-raster-raster-editor-image-tiles]' not in s
edit(W+'Cargo.toml','[workspace.dependencies.semio-s-artifact-raster-raster-editor-draft-preview]\n','[workspace.dependencies.semio-s-artifact-raster-raster-editor-image-tiles]\npath = "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫙️image-tiles/📦️packages/🦀️rust"\n\n',before=True)
import subprocess
for name in ['tiles-image-tiles-retry', 'tiles-image-tile-commands', 'tiles-actor-host-test-targets']:
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), name + '.patch'), 'rb') as patch:
        subprocess.run(['patch', '-p1', '--forward', '-d', R], stdin=patch, check=True)
commands = 'semio-s-artifact-raster-raster-editor-commands-image-tiles'
folder = '🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🫙️image-tile-commands/📦️packages/🦀️rust'
edit(E+'🎮️commands/📦️packages/🦀️rust/Cargo.toml','semio-s-artifact-raster-raster-editor-commands-2 = { workspace = true }\n','semio-s-artifact-raster-raster-editor-commands-image-tiles = { workspace = true }\n')
edit(W+'Cargo.toml','    "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧭️view-aids/📦️packages/🦀️rust",\n',f'    "{folder}",\n')
edit(W+'Cargo.toml','[workspace.dependencies.semio-s-artifact-raster-raster-editor-view-aids]\n',f'[workspace.dependencies.{commands}]\npath = "{folder}"\n\n',before=True)
owned = 'semio-s-artifact-raster-raster-editor-view-aids'
def owner(name, path):
    root = '✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/' + path
    return f'    {{\n      "name": "{name}",\n      "root": "{root}",\n      "manifest": "{root}/Cargo.toml",\n      "packages": []\n    }},\n'
edit(R+'📋️build-owners.json', f'    {{\n      "name": "{owned}",\n', owner(commands, folder) + owner('semio-s-artifact-raster-raster-editor-image-tiles', '🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫙️image-tiles/📦️packages/🦀️rust'), before=True)
package = 'semio-s-artifact-raster-raster-editor-image-tiles'
lock = open(W+'Cargo.lock').read()
blocks = lock.split('[[package]]')
for i, block in enumerate(blocks):
    if '\nname = "semio-s-artifact-raster-raster-editor"\n' in block and package not in block:
        blocks[i] = block.replace(' "semio-s-artifact-raster-raster-editor-geometry-work",\n', ' "semio-s-artifact-raster-raster-editor-geometry-work",\n "' + package + '",\n')
lock = '[[package]]'.join(blocks)
blocks = lock.split('[[package]]')
head = '\nname = "semio-s-artifact-raster-raster-editor-commands"\n'
assert commands not in lock and sum(head in block for block in blocks) == 1
for i, block in enumerate(blocks):
    if head in block:
        blocks[i] = block.replace(' "semio-s-artifact-raster-raster-editor-commands-2",\n', f' "semio-s-artifact-raster-raster-editor-commands-2",\n "{commands}",\n')
needs = ['semio-framework-dsl-record', 'semio-framework-dsl-record-derive', 'semio-framework-pack-json', 'semio-framework-value', 'semio-framework-value-derive', 'semio-os-kernel', 'semio-plugin', 'semio-s-artifact-raster-raster-editor-session', 'semio-s-artifact-raster-raster-model', 'semio-s-artifact-raster-raster-mutations', 'serde_json']
block = f'\nname = "{commands}"\nversion = "0.1.0"\ndependencies = [\n' + ''.join(f' "{need}",\n' for need in needs) + ']\n\n'
after = next(i for i, b in enumerate(blocks) if '\nname = "' in b and b.split('\n')[1] > f'name = "{commands}"')
blocks.insert(after, block)
open(W+'Cargo.lock', 'w').write('[[package]]'.join(blocks))
print('ok')
