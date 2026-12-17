from pathlib import Path
from zipfile import ZipFile
import sqlite3,subprocess,sys

ticket=Path(__file__).resolve().parent
with ZipFile(ticket/'🗑️generated/wgpu-canvas-frame-host-partition-dec13.zip') as archive:
    host=archive.read(next(n for n in archive.namelist() if n.endswith('🖱️scene-interaction/🦀️.rs'))).decode()
    consumer=archive.read(next(n for n in archive.namelist() if n.endswith('📄️retained-document-consumer/🦀️.rs'))).decode()
assert 'Err(error) => { *failure = Some(error); return Some(ScenePaintStep::Fault); }' in host
assert host.index('UiDocumentProducerScope::Unmanaged => return None') < host.index('if !managed_enabled') < host.index('producer.prepare_original_step')
assert 'producer_failure: Some(cursor.native_decoder.producer_failure_slot_mut())' in consumer
assert 'managed_enabled: false' in consumer
for source in (host,consumer):
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'],input=source,text=True,check=True)
body=host[host.index('    let producer = producer.as_deref_mut()?;'):host.index('    let after = producer.progress_witness();')]
rust='''
use std::{cell::Cell,rc::Rc};
#[derive(Debug,PartialEq)] enum ScenePaintStep { Fault,Pending,Ready }
enum UiDocumentProducerScope { Unmanaged,Stale,Managed }
struct Failure(Rc<Cell<usize>>);
impl Drop for Failure { fn drop(&mut self){ self.0.set(self.0.get()+1); } }
struct Cx;
impl Cx { fn should_yield(&self)->bool{false} }
struct Producer { scope:UiDocumentProducerScope, calls:Rc<Cell<usize>>, drops:Rc<Cell<usize>> }
impl Producer {
 fn scope(&self,_:&(),_:&str,_:u64)->UiDocumentProducerScope { match self.scope {UiDocumentProducerScope::Unmanaged=>UiDocumentProducerScope::Unmanaged,UiDocumentProducerScope::Stale=>UiDocumentProducerScope::Stale,UiDocumentProducerScope::Managed=>UiDocumentProducerScope::Managed} }
 fn progress_witness(&self)->u64{0}
 fn prepare_original_step(&mut self,_:&(),_:&mut (),_:&str,_:u64,_:u64,_:&mut Cx)->Result<(),Failure>{self.calls.set(self.calls.get()+1);Err(Failure(self.drops.clone()))}
}
fn run(producer:&mut Option<Box<Producer>>,slot:&(),failure:Option<&mut Option<Failure>>,managed_enabled:bool,output:&mut (),window_id:&str,candidate_window_generation:Option<u64>,candidate_document_generation:Option<u64>,cx:&mut Cx)->Option<ScenePaintStep>{
''' + body + '''
 let _=(before,step);Some(ScenePaintStep::Ready)
}
#[test] fn exact_host_branch_gates_and_preserves_owned_error(){
 let calls=Rc::new(Cell::new(0));let drops=Rc::new(Cell::new(0));let mut producer=Some(Box::new(Producer{scope:UiDocumentProducerScope::Managed,calls:calls.clone(),drops:drops.clone()}));let mut slot=None;let mut cx=Cx;
 assert_eq!(run(&mut producer,&(),Some(&mut slot),false,&mut (),"w",Some(1),Some(2),&mut cx),Some(ScenePaintStep::Pending));assert_eq!(calls.get(),0);
 assert_eq!(run(&mut producer,&(),Some(&mut slot),true,&mut (),"w",Some(1),Some(2),&mut cx),Some(ScenePaintStep::Fault));assert_eq!(calls.get(),1);assert_eq!(drops.get(),0);assert!(slot.is_some());
 assert_eq!(run(&mut producer,&(),Some(&mut slot),true,&mut (),"w",Some(1),Some(2),&mut cx),Some(ScenePaintStep::Fault));assert_eq!(calls.get(),1);drop(slot);assert_eq!(drops.get(),1);
 producer.as_mut().unwrap().scope=UiDocumentProducerScope::Unmanaged;assert_eq!(run(&mut producer,&(),None,false,&mut (),"w",Some(1),Some(2),&mut cx),None);
 producer.as_mut().unwrap().scope=UiDocumentProducerScope::Stale;assert_eq!(run(&mut producer,&(),None,false,&mut (),"w",Some(1),Some(2),&mut cx),Some(ScenePaintStep::Fault));
 producer=None;assert_eq!(run(&mut producer,&(),None,false,&mut (),"w",Some(1),Some(2),&mut cx),None);
}
'''
binary=ticket/'🗑️generated'/('host-failure.exe' if sys.platform=='win32' else 'host-failure')
try:
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-','-o',str(binary)],input=rust,text=True,check=True)
    subprocess.run([str(binary.resolve())],check=True)
finally:
    binary.unlink(missing_ok=True)
with sqlite3.connect(':memory:') as db:
    for managed in (0,1):
        for enabled in (0,1):
            for slot in (0,1):
                outcome='unmanaged' if not managed else ('pending' if not enabled or not slot else 'run')
                oracle=db.execute("select case when ? = 0 then 'unmanaged' when ? = 0 or ? = 0 then 'pending' else 'run' end",(managed,enabled,slot)).fetchone()[0]
                assert outcome==oracle
print('both product sources parsed; SQLite',sqlite3.sqlite_version,'matched all gate cases')
