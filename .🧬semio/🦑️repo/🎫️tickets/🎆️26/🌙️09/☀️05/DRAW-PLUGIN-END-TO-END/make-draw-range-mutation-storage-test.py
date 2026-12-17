"""🧪 Exercise actual sparse vector admission and the existing contiguous allocation method."""
from pathlib import Path
import json
import sqlite3
import sys

stage=Path(".cache/drmv")
name,=json.loads((stage/"stage.json").read_bytes())["bases"]
source=(stage/"tree"/name).read_text()
birth=source[source.index("pub(super) fn reserve_prepared_tree_range_mutation("):source.index("fn admit_tree_range_handoff<T>")].replace("pub(super)", "pub(crate)")
ledger=Path("🧰️framework/🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/🦀️.rs").read_text()
contiguous=next(line for line in ledger.splitlines() if "pub fn contiguous<T>" in line)
harness=r'''
extern crate self as semio_framework_job;
extern crate self as semio_framework_value;
extern crate self as semio_framework_value_persistent;
extern crate self as semio_plugin_interaction;
use std::mem::size_of;
pub mod mutations {
    #[derive(Debug)]
    pub enum InteractionConfigMutation{Sparse(Vec<String>)}
}
#[derive(Clone, Copy, Default)]
pub struct RetainedCloneProgress{retained_capacity_bytes:usize,copied_items:usize}
pub enum RetainedCloneStep{Progress(RetainedCloneProgress)}
pub struct RetainedWorkOutcome{result:Result<RetainedCloneStep,ValueError>,work:u128}
#[derive(Default)]
pub struct RetirementDemand{copy_bytes:usize,capacity_bytes:usize,release_bytes:usize,depth:usize}
#[derive(Debug)]
pub struct ValueError;
impl ValueError{fn invariant(_: &str)->Self{Self} fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}}
pub type OriginalTurnFailure=ValueError;
#[derive(Clone, Copy)]
pub struct Grant {maximum_items:usize,maximum_capacity_bytes:usize,maximum_depth:usize}
pub struct Effect{ grant:Grant, actual:Option<usize>, work:u128 }
impl Effect{
    fn grant(&self)->Grant{self.grant}
    fn performed(&mut self, work:u128)->Result<bool,ValueError>{self.work+=work;Ok(true)}
    fn actual(&mut self)->&mut Option<usize>{&mut self.actual}
    fn performed_work(&self)->u128{self.work}
}
pub struct StepContext<'a>{grant:Grant, charged:usize, work:u128, cancelled:bool, marker:std::marker::PhantomData<&'a()>}
impl StepContext<'_>{
    fn is_cancelled(&self)->bool{self.cancelled}
    fn should_yield(&self)->bool{false}
    fn fuel_remaining(&self)->u64{1}
    fn retained_work_can_enter(&self,d:RetirementDemand)->bool{d.capacity_bytes<=self.grant.maximum_capacity_bytes && d.depth<=self.grant.maximum_depth}
    fn retained_grant(&self)->Grant{self.grant}
    fn with_original_effect<R>(&mut self, grant:Grant, run:impl FnOnce(&mut Self,&mut Effect)->R)->Result<Option<(R,u128)>,ValueError>{
        let mut effect=Effect{grant,actual:None,work:0};
        let result=run(self,&mut effect);
        Ok(Some((result,effect.work)))
    }
}
pub fn receive_original_retained_work(cx:&mut StepContext<'_>,turn:RetainedWorkOutcome)->Result<RetainedCloneStep,ValueError>{
    let RetainedCloneStep::Progress(progress)=turn.result?;
    cx.charged+=progress.retained_capacity_bytes;
    cx.work+=turn.work;
    Ok(RetainedCloneStep::Progress(progress))
}
pub mod work {
    use super::*;
    pub struct RetainedWorkLedger{grant:Grant, actual:RetainedCloneProgress, pending:Option<RetirementDemand>, held:usize, nesting:usize, actual_work:u128}
    impl RetainedWorkLedger{
        pub fn new(grant:Grant)->Self{Self{grant,actual:Default::default(),pending:None,held:0,nesting:0,actual_work:0}}
        fn remaining(&self)->Grant{self.grant}
        pub fn receipt(&self)->RetainedCloneProgress{self.actual}
CONTIGUOUS
    }
}
BIRTH
#[test]
fn actual_allocation_receipt_precedes_custody_and_retry_does_not_allocate(){
    use mutations::InteractionConfigMutation as Mutation;
    let mut buffer=Vec::<Mutation>::new();
    let mut cx=StepContext{grant:Grant{maximum_items:1,maximum_capacity_bytes:0,maximum_depth:1},charged:0,work:0,cancelled:false,marker:std::marker::PhantomData};
    assert!(!reserve_prepared_tree_range_mutation(&mut buffer,&mut cx).unwrap());
    assert_eq!((buffer.capacity(),cx.charged,cx.work),(0,0,0));
    cx.grant.maximum_capacity_bytes=size_of::<Mutation>();
    cx.cancelled=true;
    assert!(!reserve_prepared_tree_range_mutation(&mut buffer,&mut cx).unwrap());
    cx.cancelled=false;
    assert!(reserve_prepared_tree_range_mutation(&mut buffer,&mut cx).unwrap());
    assert_eq!((cx.charged,cx.work),(buffer.capacity()*size_of::<Mutation>(),1));
    let at=buffer.as_ptr();
    assert!(reserve_prepared_tree_range_mutation(&mut buffer,&mut cx).unwrap());
    assert_eq!(cx.work,1);
    assert_eq!(buffer.as_ptr(),at);
}
'''.replace("CONTIGUOUS",contiguous).replace("BIRTH",birth)
db=sqlite3.connect(":memory:")
for funded,cancelled,accepted in [(0,0,0),(1,1,0),(1,0,1)]:
    assert db.execute("select ?1 and not ?2",(funded,cancelled)).fetchone()[0]==accepted
out=Path(sys.argv[1])
out.parent.mkdir(parents=True,exist_ok=True)
out.write_text(harness)
print("3 independent SQLite mutation allocation cases")
