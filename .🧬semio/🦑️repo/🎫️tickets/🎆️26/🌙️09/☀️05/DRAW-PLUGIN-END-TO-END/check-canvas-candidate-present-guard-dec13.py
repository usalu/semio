from pathlib import Path
from zipfile import ZipFile
import sqlite3, subprocess, sys

ticket = Path(__file__).resolve().parent
out = ticket / '🗑️generated'
with ZipFile(out / 'wgpu-canvas-candidate-present-guard-dec13.zip') as archive:
    def get(suffix): return archive.read(next(n for n in archive.namelist() if n.endswith(suffix))).decode()
    ui = get('🏁️ui-state-and-presented-input/🦀️.rs')
    ledger = get('🎯️chrome-ledger/🦀️.rs')
    panels = get('🪀️view-panels/🖱️pointer-input/🦀️.rs')
    scene = get('🖱️scene-interaction/🦀️.rs')
    presenter = get('🎬️present-step-inner/🦀️.rs')
start = ui.index('    pub fn candidate_component_scene_content_matches(')
end = ui.index('\n    /// 📄 Returns the revision', start)
method = ui[start:end]
checked = ui.index('    pub fn acknowledge_presented_input_after_checked')
present = ui.index('        present(context)?;', checked)
guard = ui[checked:present + len('        present(context)?;')]
assert guard.index('!validate(self, context)') < guard.index('present(context)?')
assert 'acknowledge_presented_input_after_checked(witness, context, validate, present)' in ledger
assert 'acknowledge_presented_input_after_checked(witness.0, context, validate, present)' in panels
assert 'candidate_canvas_frame_matches(outputs, engine, input_candidate.0)' in presenter
assert 'slot.content_revision == self.source_claim.content_revision' in scene
assert presenter.index('Ok(false) if canvas_superseded.get()') < presenter.index('Ok(false) | Err(CanvasFrameCommitError::Pending)')
with sqlite3.connect(':memory:') as db:
    for candidate, source, expected in [(7, 7, 1), (7, 8, 0), (0, 0, 1)]:
        assert db.execute('select ? = ?', (candidate, source)).fetchone()[0] == expected
stub = '''use std::collections::HashMap;
type NodeId=u64; type UiNodeId=u64;
struct Key(&'static str); impl Key {fn borrowed(&self)->&str{self.0}}
struct Scene {host_id:&'static str, component_kind:u8, surface_id:u64}
enum UiNode {ComponentScene(Scene), Other} struct Spec(UiNode);
struct Node {key:Key,component:u64,content_revision:u64,spec:Spec}
impl Node {fn component_generation(&self)->u64{self.component}}
struct Tree {id:UiNodeId,node_id:NodeId,node:Node}
impl Tree {fn document_node(&self,id:UiNodeId)->Option<NodeId>{(id==self.id).then_some(self.node_id)} fn node(&self,id:NodeId)->Option<&Node>{(id==self.node_id).then_some(&self.node)}}
struct Window {closing:Option<()>,accessibility_generation:u64,revision:u64,sealed_input_candidate:Option<(u64,u64)>,presented_interaction_epoch:u64,tree:Tree,presented_source:Option<()>}
struct Ui {windows:HashMap<&'static str,Window>}
struct UiComponentSceneWitness<'a>{window_id:&'a str,window_generation:u64,document_id:UiNodeId,key:&'a str,component_generation:u64,host_id:&'a str,kind:u8,surface_id:u64}
impl Ui {fn presented_input_candidate_matches(&self,_:u64)->bool{true}
''' + method + '\n' + guard + ''' Ok(true) } }
#[test] fn exact_candidate_and_present_guard(){
 let scene=Scene{host_id:"host",component_kind:1,surface_id:2};let node=Node{key:Key("key"),component:4,content_revision:9,spec:Spec(UiNode::ComponentScene(scene))};
 let window=Window{closing:None,accessibility_generation:3,revision:8,sealed_input_candidate:Some((10,11)),presented_interaction_epoch:11,tree:Tree{id:5,node_id:6,node},presented_source:None};
 let mut ui=Ui{windows:HashMap::from([("window",window)])};let claim=UiComponentSceneWitness{window_id:"window",window_generation:3,document_id:5,key:"key",component_generation:4,host_id:"host",kind:1,surface_id:2};
 assert!(ui.candidate_component_scene_content_matches(10,&claim,6,8,9));
 for (node,doc,content) in [(7,8,9),(6,7,9),(6,8,10)] {assert!(!ui.candidate_component_scene_content_matches(10,&claim,node,doc,content));}
 let mut calls=0;let accepted=ui.acknowledge_presented_input_after_checked(10,&mut calls,|u,_|u.candidate_component_scene_content_matches(10,&claim,6,8,10),|n|{*n+=1;Ok::<(),()>(())}).unwrap();assert!(!accepted);assert_eq!(calls,0);
 let accepted=ui.acknowledge_presented_input_after_checked(10,&mut calls,|u,_|u.candidate_component_scene_content_matches(10,&claim,6,8,9),|n|{*n+=1;Ok::<(),()>(())}).unwrap();assert!(accepted);assert_eq!(calls,1);
}
'''
binary = out / ('candidate-guard.exe' if sys.platform == 'win32' else 'candidate-guard')
try:
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-','-o',str(binary)], input=stub, text=True, check=True)
    subprocess.run([str(binary.resolve()), '--nocapture'], check=True)
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'], input='\n'.join('mod input_'+str(i)+' {\n'+s+'\n}' for i,s in enumerate([ui, ledger, panels, scene, presenter])), text=True, check=True)
finally: binary.unlink(missing_ok=True)
print('SQLite', sqlite3.sqlite_version, 'matched revision equality cases; exact guard extracted from staged source')
