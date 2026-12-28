"""🧪️ Compile live Block 3D snapshot, mutation and parent-history queries against canonical references."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess
root=Path.cwd()
editor=(root/"/Users/ueli/Documents/semio/✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧩️play-app/🦀️.rs").read_text()
start=editor.index('    fn snapshot_byte_references('); end=editor.index('    fn document_query(',start); editor_methods=editor[start:end]
source=(root/"/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs").read_text(); start=source.index('    fn archive_parent_byte_references_v1('); history=source[start:source.index('    /// 🗂️ Captures every exact owned member',start)]
helper=(root/"/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/📦️archive-member-byte-references.rs").read_text().split('\n',1)[1];helper=helper[:helper.index('#[cfg(test)]')]
mutation=(root/"/Users/ueli/Documents/semio/✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs").read_text().split('pub enum Block3dMutation {',1)[1].split('\n}',1)[0]
variants=[line.strip().split('(',1)[0] for line in mutation.splitlines() if '(' in line]
enum='enum Block3dMutation {\n'+''.join('    '+v+'('+('Create' if v=='CreateRepresentation' else 'Change' if v=='ChangeRepresentationMeshUrl' else '()')+'),\n' for v in variants)+'}\n'
support=r'''
extern crate semio_os_kernel;
mod protocol {
    pub use semio_os_kernel::{ByteReference, StoredReference};
    pub use semio_framework_replication_codec::read_varint_u64;
    pub struct Diff { pub payload: Vec<u8>, pub schema: u8 }
    pub struct MutationEnvelope { pub diff: Diff, pub inverse: Diff, pub references: Option<String>, pub valid: bool }
    pub fn is_history_transition(value: &MutationEnvelope) -> bool { value.valid }
}
extern crate self as semio_framework_pack_json;
use std::collections::BTreeMap;
type DslValue=serde_json::Value;
pub enum JsonMemberPolicy { Reject }
pub fn from_json_str(text:&str,_:JsonMemberPolicy)->Result<DslValue,serde_json::Error>{serde_json::from_str(text)}
pub trait ToValue { fn text(&self) -> &str; }
impl ToValue for &str { fn text(&self) -> &str { self } }
pub fn to_json_string<T: ToValue + ?Sized>(text: &T) -> String { serde_json::to_string(text.text()).unwrap() }
struct Representation { mesh_url:Option<String> }
struct Block3dSnapshot { representations:Vec<Representation> }
struct Create { representation:Representation }
struct Change { new_mesh_url:Option<String> }
struct Block3dPlayApp;
struct Edit { forwards:Vec<Block3dMutation>, inverse:Vec<Block3dMutation> }
struct Facts { snapshot:Block3dSnapshot }
impl Facts { fn snapshot(&self)->&Block3dSnapshot { &self.snapshot } }
struct Genesis { facts:Facts }
impl Genesis { fn facts(&self)->&Facts { &self.facts } }
struct Vcs { genesis:Genesis, edits:Vec<Edit> }
struct Envelope { vcs:Vcs, transitions:Vec<protocol::MutationEnvelope> }
struct Store { envelope:Envelope, snapshot:Block3dSnapshot }
impl Store { fn envelope(&self)->&Envelope{&self.envelope} fn content_revision_now(&self)->[u8;32]{[0;32]} fn snapshot_ref(&self)->&Block3dSnapshot{&self.snapshot} }
struct Stores { store:Store }
struct App { stores:Stores }
fn archive_byte_reference_dispatch(mut query:impl FnMut(&str,&[u8],&mut[u8],&mut dyn FnMut(u64)->bool)->Option<usize>)->Option<Vec<u8>>{let mut out=vec![0;65536];let n=query("archive-byte-references-v1",&[],&mut out,&mut |_|true)?;out.truncate(n);Some(out)}
'''
checks=r'''
impl Block3dPlayApp {
    fn document_query(_: &Block3dSnapshot, _:u64, _: &str, _: &[u8], output:&mut[u8],_:&mut dyn FnMut(u64)->bool)->Option<usize>{let bytes=br#"{"version":1,"references":[]}"#; output[..bytes.len()].copy_from_slice(bytes);Some(bytes.len())}
}
fn url(c:char,size:u64)->String {format!("semio-blob:{}:{size}b",c.to_string().repeat(64))}
fn snapshot(url:Option<String>)->Block3dSnapshot { Block3dSnapshot { representations:url.into_iter().map(|mesh_url|Representation{mesh_url:Some(mesh_url)}).collect() } }
fn app()->App { App { stores:Stores { store:Store { envelope:Envelope { vcs:Vcs { genesis:Genesis { facts:Facts { snapshot:snapshot(Some(url('a',1))) } }, edits:vec![Edit { forwards:vec![Block3dMutation::CreateRepresentation(Create{representation:Representation{mesh_url:Some(url('c',3))}})], inverse:vec![Block3dMutation::ChangeRepresentationMeshUrl(Change{new_mesh_url:Some(url('d',4))})] }] }, transitions:vec![] }, snapshot:snapshot(Some(url('b',2))) } } } }
#[test] fn genesis_current_forward_and_inverse_are_closed() {
 let a=app();let receipt: DslValue=serde_json::from_slice(&a.archive_parent_byte_references_v1().unwrap()).unwrap();let refs=receipt["references"].as_array().unwrap();
 assert_eq!(refs.len(),4);for(c,size) in [('a',1),('b',2),('c',3),('d',4)] { assert!(refs.contains(&serde_json::Value::String(format!("{}:{size}b",c.to_string().repeat(64))))); }
}
#[test] fn malformed_conflicting_transition_and_capacity_are_refused() {
 let mut a=app();a.stores.store.snapshot=snapshot(Some("semio-blob:broken".into()));assert!(a.archive_parent_byte_references_v1().is_none());
 let mut a=app();a.stores.store.snapshot=snapshot(Some(url('a',9)));assert!(a.archive_parent_byte_references_v1().is_none());
 let mut a=app();a.stores.store.envelope.transitions.push(protocol::MutationEnvelope { diff:protocol::Diff { payload:vec![0,0], schema:1 }, inverse:protocol::Diff { payload:vec![], schema:1 }, references:None, valid:true });assert!(a.archive_parent_byte_references_v1().is_some());
 let mut a=app();a.stores.store.envelope.transitions.push(protocol::MutationEnvelope { diff:protocol::Diff { payload:vec![1,0], schema:1 }, inverse:protocol::Diff { payload:vec![], schema:1 }, references:None, valid:true });assert!(a.archive_parent_byte_references_v1().is_some());
 let mut a=app();a.stores.store.envelope.transitions.push(protocol::MutationEnvelope { diff:protocol::Diff { payload:vec![7,0], schema:1 }, inverse:protocol::Diff { payload:vec![], schema:1 }, references:None, valid:true });assert!(a.archive_parent_byte_references_v1().is_none());
 let mut a=app();a.stores.store.envelope.transitions.push(protocol::MutationEnvelope { diff:protocol::Diff { payload:vec![0,0], schema:1 }, inverse:protocol::Diff { payload:vec![], schema:1 }, references:None, valid:false });assert!(a.archive_parent_byte_references_v1().is_none());
 let mut a=app();a.stores.store.envelope.transitions.push(protocol::MutationEnvelope { diff:protocol::Diff { payload:vec![0,0], schema:1 }, inverse:protocol::Diff { payload:vec![], schema:1 }, references:Some("external".into()), valid:true });assert!(a.archive_parent_byte_references_v1().is_none());
 let mut a=app();a.stores.store.envelope.transitions.push(protocol::MutationEnvelope { diff:protocol::Diff { payload:vec![0,0], schema:1 }, inverse:protocol::Diff { payload:vec![1], schema:1 }, references:None, valid:true });assert!(a.archive_parent_byte_references_v1().is_none());
 let mut a=app();a.stores.store.envelope.transitions.push(protocol::MutationEnvelope { diff:protocol::Diff { payload:vec![0,0], schema:1 }, inverse:protocol::Diff { payload:vec![], schema:2 }, references:None, valid:true });assert!(a.archive_parent_byte_references_v1().is_none());
 let mut a=app();a.stores.store.envelope.vcs.edits[0].forwards=(0..4097).map(|_|Block3dMutation::DeleteRepresentation(())).collect();assert!(a.archive_parent_byte_references_v1().is_none());
}
#[test] fn undo_and_redo_keep_every_historical_root() {
 let mut a=app();let before=a.archive_parent_byte_references_v1().unwrap();
 a.stores.store.envelope.transitions.push(protocol::MutationEnvelope { diff:protocol::Diff { payload:vec![0,1,3,97,98,99], schema:1 }, inverse:protocol::Diff { payload:vec![], schema:1 }, references:None, valid:true });
 assert_eq!(a.archive_parent_byte_references_v1().unwrap(), before);
 a.stores.store.envelope.transitions.push(protocol::MutationEnvelope { diff:protocol::Diff { payload:vec![1,1,3,97,98,99], schema:1 }, inverse:protocol::Diff { payload:vec![], schema:1 }, references:None, valid:true });
 assert_eq!(a.archive_parent_byte_references_v1().unwrap(), before);
}
#[test] fn unsupported_names_and_budget_are_safe() {
 let mut out=[protocol::ByteReference{root:[0;32],byte_size:0}];
 assert_eq!(Block3dPlayApp::mutation_byte_references(&Block3dMutation::DeleteRepresentation(()), &mut out, &mut |_|true), Some(0));
 assert_eq!(Block3dPlayApp::mutation_byte_references(&Block3dMutation::CreateRepresentation(Create{representation:Representation{mesh_url:Some(url('a',1))}}), &mut out, &mut |_|false), None);
}
'''
build=root/'.cache/b/r/m/u/l/pf7885/debug/build';generated=Path(__file__).parent/'🗑️generated';generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix='block3d-history-roots-',dir=generated) as folder:
 work=Path(folder);libs=work/'lib';libs.mkdir()
 for artifact in build.glob('*/*/out/*'):
  if artifact.suffix in {'.rlib','.rmeta','.dylib','.so','.dll','.a'}:
   link=libs/artifact.name
   if not link.exists():link.symlink_to(artifact)
 args=['rustc','--edition=2024','-Awarnings','--test','-L',f'dependency={libs}']
 for folder,name,alias in [('semio-framework-replication-codec','semio_framework_replication_codec','semio_framework_replication_codec'),('semio-framework-value','semio_framework_value','semio_framework_value'),('semio-framework-replication-mutation','semio_framework_replication_mutation','semio_os_kernel'),('serde_json','serde_json','serde_json')]:
  options=sorted((build/folder).glob(f'*/*/lib{name}-*.rlib'),reverse=True);chosen=next(c for c in options if c.with_suffix('.rmeta').exists());args+=['--extern',f'{alias}={chosen}','--extern',f'{alias}={chosen.with_suffix(".rmeta")}']
 text=support+enum+'\nmod archive_member_byte_references {\n'+helper+'\n}\nuse archive_member_byte_references::{archive_safe_transitions,archive_collect_references,archive_parse_reference_receipt,archive_parent_reference_receipt};\nimpl Block3dPlayApp {\n'+editor_methods+'\n}\nimpl App {\n'+history.replace('A::','Block3dPlayApp::')+'\n}\n'+checks
 rust=work/'history.rs';rust.write_text(text);executable=work/'history';subprocess.run([*args,rust,'-o',executable],check=True);subprocess.run([executable],check=True)
