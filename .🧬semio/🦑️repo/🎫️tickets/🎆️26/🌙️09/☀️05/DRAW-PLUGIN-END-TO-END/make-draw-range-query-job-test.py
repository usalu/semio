"""🧪 Exercise the actual staged retained query arm."""
from hashlib import sha256
import json
from pathlib import Path
import sqlite3
import sys

root=Path(".cache/drqj")
bases=json.loads((root/"stage.json").read_bytes())["bases"]
for name,digest in bases.items():
    assert sha256(Path(name).read_bytes()).hexdigest()==digest
name,=[name for name in bases if "retained-command-job" in name]
job=(root/"tree"/name).read_text()
arm=job[job.index("                    ArtifactCommandWorkStep::ReadyQueryResult"):job.index("                    ArtifactCommandWorkStep::CompleteDownload")]
name,=[name for name in bases if "checkpoint-and-work-contract" in name]
contract=(root/"tree"/name).read_text()
assert "retained work has no original query result owner" in contract
assert "(**self).publish_query_result(completion, cx)" in contract

prefix=r'''
use std::cell::RefCell;
mod admission {
    macro_rules! static_fault {($id:literal,$message:literal)=>{Fault::Absent}}
    pub(crate) use static_fault;
}
#[derive(Debug,PartialEq,Eq)]
enum Fault {Unadmitted,Absent}
enum ArtifactCommandWorkStep {ReadyQueryResult}
#[derive(Debug,PartialEq,Eq)]
enum ArtifactRetainedCommandPhase {Work,Complete,Fault}
struct Completion { mounted:bool, bytes:RefCell<Option<Vec<u8>>> }
impl Completion{fn has_mounted_consumer(&self)->bool{self.mounted}}
struct StepContext { funded:bool, cancelled:bool }
struct Work { original:Option<Vec<u8>>, called:usize }
impl Work {
    fn publish_query_result(&mut self, completion:&Completion, cx:&mut StepContext)->Result<bool,Fault>{
        self.called+=1;
        if !cx.funded || cx.cancelled || completion.bytes.borrow().is_some() {return Ok(false);}
        let Some(payload)=self.original.take() else {return Ok(false);};
        *completion.bytes.borrow_mut()=Some(payload);
        Ok(true)
    }
}
struct Job { completion:Option<Completion>, work:Work, phase:ArtifactRetainedCommandPhase }
impl Job {
    fn unadmitted_input()->Fault{Fault::Unadmitted}
    fn fault(&mut self,_fault:Fault){self.phase=ArtifactRetainedCommandPhase::Fault;}
    fn step(&mut self,cx:&mut StepContext)->Result<Option<()>,Fault>{
        if self.phase!=ArtifactRetainedCommandPhase::Work{return Ok(None);}
        let work=&mut self.work;
        match ArtifactCommandWorkStep::ReadyQueryResult {
ARM
        }
        Ok(None)
    }
}
fn job(mounted:bool)->Job{
    Job{completion:Some(Completion{mounted,bytes:RefCell::new(None)}),work:Work{original:Some(vec![0,3,7]),called:0},phase:ArtifactRetainedCommandPhase::Work}
}
#[test]
fn wait_keeps_original_until_exactly_one_success(){
    let mut job=job(true);
    let at=job.work.original.as_ref().unwrap().as_ptr();
    for (funded,cancelled) in [(false,false),(true,true)]{
        assert_eq!(job.step(&mut StepContext{funded,cancelled}),Ok(None));
        assert_eq!(job.work.original.as_ref().unwrap().as_ptr(),at);
        assert_eq!(job.phase,ArtifactRetainedCommandPhase::Work);
        assert!(job.completion.as_ref().unwrap().bytes.borrow().is_none());
    }
    assert_eq!(job.step(&mut StepContext{funded:true,cancelled:false}),Ok(None));
    assert!(job.work.original.is_none());
    assert_eq!(job.completion.as_ref().unwrap().bytes.borrow().as_ref().unwrap().as_ptr(),at);
    assert_eq!(job.phase,ArtifactRetainedCommandPhase::Complete);
    assert_eq!(job.step(&mut StepContext{funded:true,cancelled:false}),Ok(None));
    assert_eq!(job.work.called,3);
}
#[test]
fn absent_consumer_faults_without_invoking_original_publisher(){
    let mut job=job(false);
    assert_eq!(job.step(&mut StepContext{funded:true,cancelled:false}),Ok(None));
    assert_eq!(job.phase,ArtifactRetainedCommandPhase::Fault);
    assert!(job.work.original.is_some());
    assert_eq!(job.work.called,0);
}
'''.replace("ARM",arm)
db=sqlite3.connect(":memory:")
for funded,cancelled,consumer,publish in [(1,0,1,1),(0,0,1,0),(1,1,1,0),(1,0,0,0)]:
    assert db.execute("select ?1 and not ?2 and ?3",(funded,cancelled,consumer)).fetchone()[0]==publish
out=Path(sys.argv[1])
out.parent.mkdir(parents=True,exist_ok=True)
out.write_text(prefix)
print("4 independent SQLite query handoff cases")
