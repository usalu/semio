"""🧪 Exercise actual worksheet physical commit scheduling with shaped native children."""
import json
import shutil
import subprocess
import tempfile
from pathlib import Path

ticket = Path(__file__).parent
live = next(Path.cwd().glob("✏️s/**/🪡️worksheet-edit/physical-commit.rs"))
fixture = r'''
#![allow(dead_code)]
extern crate self as semio_framework_value;
use std::marker::PhantomData;
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
struct RetirementDemand { copy_bytes: usize }
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
struct RetainedCloneProgress { copied_bytes: usize }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RetainedCloneStep { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress) }
#[derive(Debug)]
struct ValueError;
impl ValueError {
    fn invariant(_: &str) -> Self { Self }
    fn with_retained_progress(self, _: RetainedCloneProgress) -> Self { self }
}
#[derive(Clone, Copy)]
struct RetainedCloneGrant { maximum_copy_bytes: usize }
fn retained_clone_grant_admits(grant: RetainedCloneGrant, demand: RetirementDemand) -> bool {
    grant.maximum_copy_bytes >= demand.copy_bytes
}
struct RetainedAllocationEffect<'a> { grant: RetainedCloneGrant, remaining: u64, lifetime: PhantomData<&'a ()> }
impl RetainedAllocationEffect<'_> {
    fn grant(&self) -> RetainedCloneGrant { self.grant }
    fn remaining_work_units(&self) -> Result<u64, ValueError> { Ok(self.remaining) }
}
struct RetainedWorkOutcome<T> { result: Result<T, ValueError>, work: u128 }
enum RetainedWorkPoll { Complete(RetainedWorkOutcome<RetainedCloneStep>) }
type OriginalRetirementPoll = RetainedWorkPoll;
struct OriginalRetirementCloseLoan<'a>(PhantomData<&'a ()>);
#[derive(Clone, Copy)]
struct RetainedCloneRef<'a,S>(&'a S);
trait WorksheetChildrenStorage {}
impl WorksheetChildrenStorage for Vec<u8> {}
struct Reply<'a> { answer: &'a mut Option<Result<RetainedCloneStep, ValueError>>, progress: bool }
type Done<'a> = PhantomData<&'a ()>;
impl<'a> Reply<'a> {
    fn progress(mut self) -> Self { self.progress = true; self }
    fn pending(self) -> Done<'a> { PhantomData }
    fn complete(self, value: Result<RetainedCloneStep, ValueError>) -> Done<'a> {
        *self.answer=Some(value.map(|step|match step {
            RetainedCloneStep::Complete(p) if self.progress => RetainedCloneStep::Progress(p),
            _=>step
        }));
        PhantomData
    }
}
enum NativePost { Empty, Pending, Accepted, Refused }
struct WorksheetSwapTransaction(NativePost);
impl WorksheetSwapTransaction {
    fn post_is_unissued(&self)->bool{matches!(self.0,NativePost::Empty)}
    fn settle_demand()->RetirementDemand{RetirementDemand{copy_bytes:12}}
}
struct WorksheetCommitSources;
struct Insertion { pending: bool, complete: bool, closed: bool, retired: bool, birth: bool }
impl Insertion {
    fn commit_pending(&self)->bool{self.pending}
    fn commit_complete(&self)->bool{self.complete}
    fn retirement_started(&self)->bool{self.closed}
    fn edit_retired(&self)->bool{self.retired}
    fn retirement_control(&self)->Result<(bool,bool),ValueError>{Ok((self.birth,true))}
    fn retirement_original_birth(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:RetainedCloneGrant)->OriginalRetirementPoll{
        self.birth=false;
        RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:1})
    }
    fn close_into<'a>(&mut self,_:usize,_:&mut RetainedAllocationEffect<'_>,reply:Reply<'a>,recover:bool,original:Option<&mut OriginalRetirementCloseLoan<'_>>)->Result<Done<'a>,ValueError>{
        assert!(!recover&&!self.birth&&original.is_some());self.retired=true;Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))
    }
}
struct WorksheetCandidateFrontier { insertion: Option<Insertion>, swap: Option<WorksheetSwapTransaction> }
fn fault()->ValueError{ValueError}
fn paid(n:usize,w:u128)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
    RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_bytes:n})),work:w}
}
impl WorksheetCandidateFrontier {
    fn commit_demand(&self,_:&WorksheetCommitSources,_:usize,_:u64)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:4})}
    fn commit_work(&self,_:&WorksheetCommitSources,_:usize,_:u64)->Result<u64,ValueError>{Ok(1)}
    fn commit_requires_original_birth(&self)->bool{false}
    fn commit_requires_original_control(&self)->bool{false}
    fn commit_original_birth_step(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:RetainedCloneGrant)->OriginalRetirementPoll{panic!("no indexed birth")}
    fn commit_into<'a>(&mut self,_:&WorksheetCommitSources,_:usize,_:u64,_:&mut RetainedAllocationEffect<'_>,reply:Reply<'a>,recover:bool,_:Option<&mut OriginalRetirementCloseLoan<'_>>)->Result<Done<'a>,ValueError>{
        let i=self.insertion.as_mut().unwrap();assert_eq!(i.pending,recover);
        if !recover {i.pending=true;return Ok(reply.pending())}
        i.pending=false;i.complete=true;Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))
    }
    fn insertion_begin_close_demand()->RetirementDemand{RetirementDemand{copy_bytes:6}}
    fn insertion_begin_close(&mut self,_:&WorksheetCommitSources,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{self.insertion.as_mut().unwrap().closed=true;paid(6,2)}
    fn insertion_retirement_demands(&self,_:usize)->Result<Option<(RetirementDemand,u64)>,ValueError>{Ok(Some((RetirementDemand{copy_bytes:7},1)))}
    fn insertion_retirement(&mut self,_:&WorksheetCommitSources,_:&RetainedAllocationEffect<'_>)->Result<Option<&mut Insertion>,ValueError>{Ok(self.insertion.as_mut())}
    fn swap_birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:8}}
    fn swap_birth_work()->u64{4}
    fn stage_swap<S:WorksheetChildrenStorage>(&mut self,_:&WorksheetCommitSources,_:RetainedCloneRef<'_,S>,_:&mut S,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{assert!(self.insertion.as_ref().unwrap().retired);self.swap=Some(WorksheetSwapTransaction(NativePost::Empty));paid(8,4)}
    fn swap_application_demand(&self,_:bool)->Result<(RetirementDemand,u64),ValueError>{Ok((RetirementDemand{copy_bytes:9},3))}
    fn set_swap_applied<S:WorksheetChildrenStorage>(&mut self,_:&WorksheetCommitSources,apply:bool,_:RetainedCloneRef<'_,S>,_:&mut S,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{assert!(apply);self.swap.as_mut().unwrap().0=NativePost::Pending;paid(9,3)}
    fn commit_post_pending(&self)->bool{self.swap.as_ref().is_some_and(|s|matches!(s.0,NativePost::Pending))}
}
#[path=LIVE]
mod physical;

fn advance(candidate:&mut WorksheetCandidateFrontier,source:&Vec<u8>,post:&mut Vec<u8>,body:usize,copy:usize,maximum:u64,recover:bool,loan:bool)->Result<Option<RetainedCloneStep>,ValueError>{
    let mut slot=None;let mut original=OriginalRetirementCloseLoan(PhantomData);
    let mut effect=RetainedAllocationEffect{grant:RetainedCloneGrant{maximum_copy_bytes:copy},remaining:maximum,lifetime:PhantomData};
    candidate.advance_physical_commit_into(&WorksheetCommitSources,RetainedCloneRef(source),post,body,maximum,&mut effect,Reply{answer:&mut slot,progress:false},recover,loan.then_some(&mut original))?;
    slot.transpose()
}

fn main(){
    let original=vec![1];let mut post=original.clone();
    let mut c=WorksheetCandidateFrontier{insertion:Some(Insertion{pending:false,complete:false,closed:false,retired:false,birth:true}),swap:None};
    assert!(c.commit_post_demand().is_none());
    assert_eq!(advance(&mut c,&original,&mut post,4,4,1,false,false).unwrap(),None);
    assert_eq!(advance(&mut c,&original,&mut post,4,4,0,true,false).unwrap(),Some(RetainedCloneStep::Progress(Default::default())));
    assert_eq!(advance(&mut c,&original,&mut post,1,5,2,false,false).unwrap(),Some(RetainedCloneStep::Progress(Default::default())));
    assert!(!c.insertion.as_ref().unwrap().closed);
    assert_eq!(advance(&mut c,&original,&mut post,1,6,2,false,false).unwrap(),Some(RetainedCloneStep::Progress(RetainedCloneProgress{copied_bytes:6})));
    assert_eq!(c.physical_commit_control().unwrap(),(true,true));
    let mut loan=OriginalRetirementCloseLoan(PhantomData);
    c.physical_commit_original_birth(&mut loan,RetainedCloneGrant{maximum_copy_bytes:7});
    assert_eq!(c.physical_commit_control().unwrap(),(false,true));
    assert!(advance(&mut c,&original,&mut post,1,7,1,false,false).is_err());
    assert!(matches!(advance(&mut c,&original,&mut post,1,7,1,false,true).unwrap(),Some(RetainedCloneStep::Progress(_))));
    assert!(matches!(advance(&mut c,&original,&mut post,1,8,4,false,false).unwrap(),Some(RetainedCloneStep::Progress(_))));
    assert_eq!(c.commit_post_demand(),Some((RetirementDemand{copy_bytes:12},2)));
    assert_eq!(advance(&mut c,&original,&mut post,1,9,2,false,false).unwrap(),Some(RetainedCloneStep::Progress(Default::default())));
    assert!(!c.commit_post_pending());
    assert!(matches!(advance(&mut c,&original,&mut post,1,9,3,false,false).unwrap(),Some(RetainedCloneStep::Complete(_))));
    assert!(c.commit_post_pending()&&c.commit_post_demand().is_none());
    assert!(advance(&mut c,&original,&mut post,1,9,3,false,false).is_err());
    for status in [NativePost::Accepted,NativePost::Refused]{
        c.swap.as_mut().unwrap().0=status;
        assert!(c.commit_post_demand().is_none());
        assert!(advance(&mut c,&original,&mut post,1,9,3,false,false).is_err());
    }
}
'''
with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as directory:
    work = Path(directory)
    source = work / "physical.rs"
    source.write_text(fixture.replace("LIVE", json.dumps(str(live.resolve()), ensure_ascii=False)))
    binary = work / "physical"
    subprocess.run([shutil.which("rustc"), "--edition=2021", "-A", "warnings", str(source), "-o", str(binary)], check=True, timeout=30)
    subprocess.run([str(binary)], check=True, timeout=10)
print("Actual physical commit selected indexed recovery, retirement loan, swap and prospective Post only once.")
