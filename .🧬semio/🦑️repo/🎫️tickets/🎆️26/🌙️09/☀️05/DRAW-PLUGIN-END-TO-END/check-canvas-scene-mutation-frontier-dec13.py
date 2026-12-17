from pathlib import Path
from zipfile import ZipFile
import sqlite3, subprocess, sys

ticket = Path(__file__).resolve().parent
out = ticket / '🗑️generated'
with ZipFile(out / 'wgpu-canvas-scene-mutation-frontier-dec13.zip') as archive:
    def get(suffix): return archive.read(next(n for n in archive.namelist() if n.endswith(suffix))).decode()
    node = get('🍃️nodes/🧩️node-model/🦀️.rs')
    reconcile = get('🔀️reconcile/🌳️ui-tree-reconcile/🦀️.rs')
    resource = get('🪟️surfaces/🚚️resource/🦀️.rs')
start = node.index('    pub fn replace_spec_versioned(')
end = node.index('    pub const fn component_generation(', start)
methods = node[start:end]
assert 'existing.replace_spec_versioned(spec)' in reconcile
assert resource.index('node.content_revision == u64::MAX') < resource.index('slot.owner.take_original()') < resource.index('node.edit_scene_versioned(')
with sqlite3.connect(':memory:') as db:
    assert db.execute('select ? + 1, ? = ?', (9, 'same', 'same')).fetchone() == (10, 1)
rust = '''extern crate self as semio_ui_declaration;
pub mod ui {#[derive(PartialEq,Debug)] pub struct UiComponentSceneNode {pub text:&'static str}}
#[derive(PartialEq,Debug)] enum UiNode {ComponentScene(ui::UiComponentSceneNode),Other}
#[derive(PartialEq,Debug)] struct WidgetSpec(UiNode);
struct Node {spec:WidgetSpec,content_revision:u64}
impl Node {
''' + methods + '''}
#[test] fn revision_before_mutation_and_exhaustion_preserves_scene() {
 let mut node=Node{spec:WidgetSpec(UiNode::ComponentScene(ui::UiComponentSceneNode{text:"old"})),content_revision:9};
 assert_eq!(node.edit_scene_versioned(|scene|{scene.text="new";42}),Ok(Some(42))); assert_eq!(node.content_revision,10);
 assert_eq!(node.replace_spec_versioned(WidgetSpec(UiNode::ComponentScene(ui::UiComponentSceneNode{text:"new"}))),Ok(false));assert_eq!(node.content_revision,10);
 node.content_revision=u64::MAX;let mut called=false;assert_eq!(node.edit_scene_versioned(|_|called=true),Err(()));assert!(!called);
 assert_eq!(node.spec,WidgetSpec(UiNode::ComponentScene(ui::UiComponentSceneNode{text:"new"})));
 let mut other=Node{spec:WidgetSpec(UiNode::Other),content_revision:u64::MAX};assert_eq!(other.edit_scene_versioned(|_|()),Ok(None));
}
'''
binary = out / ('mutation-frontier.exe' if sys.platform == 'win32' else 'mutation-frontier')
try:
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-','-o',str(binary)], input=rust, text=True, check=True)
    subprocess.run([str(binary.resolve()), '--nocapture'], check=True)
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'], input='\n'.join('mod input_'+str(i)+' {\n'+s+'\n}' for i,s in enumerate([node,reconcile,resource])), text=True, check=True)
finally: binary.unlink(missing_ok=True)
print('SQLite', sqlite3.sqlite_version, 'matched revision/equality cases')
