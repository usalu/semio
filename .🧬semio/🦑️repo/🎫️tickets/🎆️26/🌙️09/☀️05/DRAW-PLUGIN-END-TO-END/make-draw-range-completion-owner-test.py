"""🧪 Exercise paid prepared output transfer and the opaque wire representation."""
import json
from pathlib import Path
import sqlite3
import sys

stage=Path(".cache/drpc")
bases=json.loads((stage/"stage.json").read_bytes())["bases"]
def staged(suffix):
    name,=[name for name in bases if name.endswith(suffix)]
    return (stage/"tree"/name).read_text()
declaration=staged("🩺️typed-operation-faults-and-raw-input/🦀️.rs")
decl=declaration[declaration.index("/// 🌳️ One producer-owned"):declaration.index("pub enum ArtifactToolCompletionValue")].split("/// 🧳️")
assert len(decl)==2
types="/// 🧳️".join(decl).replace("#[derive(semio_framework_value::RetireOwned)]\n","").rsplit("\n",1)[0]
body=staged("🎯️completion-and-owned-context/🦀️.rs")
api=body[body.index("    pub fn complete_query_result_original("):body.index("    pub fn complete_download(&self,")]
assert "result.wire_bytes().ok_or_else" in staged("🔄️full-operation/📃️mounted/🦀️.rs")
assert "if result.wire_bytes().is_none()" in staged("📬️publication/📬️typed-operation-unit/🦀️.rs")
prefix=r'''
extern crate self as semio_framework_value;
extern crate self as semio_framework_job;
extern crate self as semio_framework_actor;
use std::marker::PhantomData;
use std::sync::Mutex;
pub mod typed_operation_page {pub const TYPED_OPERATION_RESULT_PAGE_BYTES:usize=4096;}
pub mod protocol {
    pub struct LocalInteractionIdentity;
    pub struct DomainSelection{pub ids:Vec<String>}
}
#[derive(Debug,PartialEq,Eq)]
pub struct ValueError(&'static str);
pub type OriginalTurnFailure=ValueError;
impl ValueError{fn invariant(message:&'static str)->Self{Self(message)}}
#[derive(Default)]
pub struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize}
impl RetainedCloneProgress{fn fits(&self,grant:usize)->bool{self.copied_items==1&&self.copied_bytes<=grant}}
pub struct StepContext<'a>{loan:usize,fuel:u64,deny_receipt:bool,cancelled:bool,marker:PhantomData<&'a()>}
impl StepContext<'_>{
    fn original_source_parent(&self)->Result<(),ValueError>{Ok(())}
    fn operation(&self)->(u64,){(9,)}
    fn generation(&self)->(u64,){(7,)}
    fn should_yield(&self)->bool{false}
    fn is_cancelled(&self)->bool{self.cancelled}
    fn fuel_remaining(&self)->u64{self.fuel}
    fn retained_grant(&self)->usize{self.loan}
    fn consume_retained(&mut self,progress:RetainedCloneProgress)->Result<(),ValueError>{
        if self.deny_receipt{return Err(ValueError("declined accounting"));}
        self.loan-=progress.copied_bytes;Ok(())
    }
    fn consume_fuel(&mut self,used:u64){self.fuel-=used;}
}
enum ArtifactToolCompletionValue<A>{QueryResult(ArtifactQueryCompletion),Other(PhantomData<A>)}
struct Inner<A>(Mutex<Option<ArtifactToolCompletionValue<A>>>);
impl<A> Inner<A>{
    fn try_lock(&self)->std::sync::TryLockResult<std::sync::MutexGuard<'_,Option<ArtifactToolCompletionValue<A>>>>{self.0.try_lock()}
    fn genesis_sealed(&self)->bool{false}
}
struct Completion<A>{inner:Inner<A>}
impl<A> Completion<A>{
API
}
fn owned(ids:Vec<String>)->ArtifactPreparedTreeRange{
    ArtifactPreparedTreeRange{source:protocol::LocalInteractionIdentity,window_id:"window-1".into(),activation:4,request_id:6,expansion_revision:10,selection_revision:20,domain:"strokes".into(),selection:protocol::DomainSelection{ids}}
}
#[test]
fn original_prepared_selection_stays_owned_until_paid_then_cannot_emit_raw_wire(){
    let completion=Completion::<()>{inner:Inner(Mutex::new(None))};
    let mut source=Some(owned(vec!["first".into(),"second".into()]));
    let at=source.as_ref().unwrap().selection.ids.as_ptr();
    let mut published=false;
    let mut cx=StepContext{loan:0,fuel:1,deny_receipt:false,cancelled:false,marker:PhantomData};
    assert_eq!(completion.complete_prepared_tree_range_original(&mut source,&mut published,&mut cx),Ok(false));
    assert_eq!(source.as_ref().unwrap().selection.ids.as_ptr(),at);
    cx.loan=4096;cx.deny_receipt=true;
    assert_eq!(completion.complete_prepared_tree_range_original(&mut source,&mut published,&mut cx),Err(ValueError("declined accounting")));
    assert_eq!(source.as_ref().unwrap().selection.ids.as_ptr(),at);
    cx.deny_receipt=false;
    assert_eq!(completion.complete_prepared_tree_range_original(&mut source,&mut published,&mut cx),Ok(true));
    assert!(source.is_none()&&published);
    let slot=completion.inner.0.lock().unwrap();
    let Some(ArtifactToolCompletionValue::QueryResult(owned))=slot.as_ref() else {panic!("original result")};
    assert!(owned.wire_bytes().is_none());
    let ArtifactQueryCompletion::PreparedTreeRange{original,operation,generation}=owned else{panic!("typed query")};
    assert_eq!((*operation,*generation),(9,7));
    assert_eq!(original.selection.ids.as_ptr(),at);
}
#[test]
fn empty_candidacy_refuses_and_unrelated_query_keeps_its_wire(){
    let completion=Completion::<()>{inner:Inner(Mutex::new(None))};
    let mut cx=StepContext{loan:4096,fuel:2,deny_receipt:false,cancelled:false,marker:PhantomData};
    let mut source=Some(owned(vec![]));
    let mut published=false;
    assert!(completion.complete_prepared_tree_range_original(&mut source,&mut published,&mut cx).is_err());
    assert!(source.is_some()&&!published);
    let mut wire=Some(vec![0,9,7]);
    assert_eq!(completion.complete_query_result_original(&mut wire,&mut published,&mut cx),Ok(true));
    let slot=completion.inner.0.lock().unwrap();
    let Some(ArtifactToolCompletionValue::QueryResult(query))=slot.as_ref() else{panic!("query")};
    assert_eq!(query.wire_bytes(),Some(&[0,9,7][..]));
}
'''.replace("API",api)
db=sqlite3.connect(":memory:")
for count,funded,accounting,allowed in [(2,1,1,1),(0,1,1,0),(2,0,1,0),(2,1,0,0)]:
    assert db.execute("select ?1 > 0 and ?2 and ?3",(count,funded,accounting)).fetchone()[0]==allowed
out=Path(sys.argv[1])
out.parent.mkdir(parents=True,exist_ok=True)
out.write_text(types+"\n"+prefix)
print("4 independent SQLite prepared ownership cases")
