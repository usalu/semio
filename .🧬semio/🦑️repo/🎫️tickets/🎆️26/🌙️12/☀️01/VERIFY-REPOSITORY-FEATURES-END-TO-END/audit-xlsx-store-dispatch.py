"""🧪 Exercise actual retained XLSX dispatch with controlled mutation owners."""
from pathlib import Path
import json
import subprocess
import tempfile

ticket = Path(__file__).parent
mutations = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base") / "🧬️schema/🧬️mutations"
source = mutations / "🧳️retained-store/dispatch.rs"
cases = json.loads((source.parent / "🧪️tests/🧫️fixtures/dispatch.json").read_text())
framework = Path("🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🦀️.rs").read_text()
start = framework.index("pub trait RetainedMutationPreparation")
trait = framework[start:framework.index("/// 🧬️ Retained semantics", start)]
trait = trait.replace("P,M:Mutation<P,Diff:RetainedDiff<P>>", "P,M:Mutation<P>").replace("semio_framework_value::", "crate::")

support = r'''
extern crate self as semio_framework_replication_mutation;
extern crate self as semio_framework_replication_retained;
extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_stdio_xlsx_base_model;

pub mod retained { pub use crate::{Done,Reply,RetainedMutationCloseContext,RetainedMutationDecision,RetainedMutationPreparation}; }
pub mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema {
    pub mod diff { pub use crate::XlsxDiff; }
    pub mod snapshot { pub use crate::XlsxSnapshot; }
}}}}}
#[derive(Clone, Copy, Default)] pub struct RetirementDemand { pub copy_bytes:usize, pub depth:usize }
#[derive(Clone, Copy, Debug, Default)] pub struct RetainedCloneProgress { pub copied_items:usize, pub copied_bytes:usize }
impl RetainedCloneProgress {
    fn checked_add(self, right:Self)->Result<Self,ValueError>{Ok(Self{copied_items:self.copied_items+right.copied_items,copied_bytes:self.copied_bytes+right.copied_bytes})}
}
#[derive(Clone, Copy, Debug)] pub enum RetainedCloneStep { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress) }
#[derive(Clone, Copy, Debug)] pub struct ValueError;
pub enum ValueRefusalKind { UnsupportedOwner }
impl ValueError {
    fn invariant(_: &str)->Self{Self}
    fn literal(_: ValueRefusalKind,_:&str)->Self{Self}
    fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}
}
pub struct RetainedWorkOutcome<T,E=ValueError>{pub result:Result<T,E>,pub work:u128}
pub enum RetainedWorkPoll<T=RetainedCloneStep,E=ValueError>{Complete(RetainedWorkOutcome<T,E>)}
pub type OriginalRetirementPoll=RetainedWorkPoll;
pub struct OriginalRetirementCloseLoan<'a>(pub &'a ());
pub type RetainedCloneGrant=RetirementDemand;
pub struct RetainedAllocationEffect<'a>{ pub grant:RetirementDemand,pub remaining:u64,pub paid:&'a mut u128,pub turn:Turn }
impl RetainedAllocationEffect<'_>{
    fn grant(&self)->RetirementDemand{self.grant}
    fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.remaining)}
    fn work_source_turn(&self)->Option<Turn>{Some(self.turn)}
    fn performed_work(&self)->u128{*self.paid}
    fn performed(&mut self,work:u64)->Result<bool,ValueError>{
        if self.remaining<work{return Ok(false)}
        self.remaining-=work;*self.paid+=u128::from(work);Ok(true)
    }
}
pub mod retained_clone {
    #[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct OriginalSourceTurnIssuerIdentity(pub u8);
    #[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct OriginalSourceTurnIdentity(pub u8,pub u8);
    impl OriginalSourceTurnIdentity {
        pub fn issuer(self)->OriginalSourceTurnIssuerIdentity{OriginalSourceTurnIssuerIdentity(self.0)}
    }
    pub struct RetainedCloneRef<'a,T>{pub value:&'a T,pub id:u64}
    impl<T> Copy for RetainedCloneRef<'_,T>{}
    impl<T> Clone for RetainedCloneRef<'_,T>{fn clone(&self)->Self{*self}}
    impl<'a,T> RetainedCloneRef<'a,T>{
        pub fn get(self)->&'a T{self.value}
        pub fn reference_identity(self)->(u64,usize,usize,usize){(self.id,self.value as *const T as usize,0,0)}
    }
    pub fn retained_clone_grant_admits(grant:crate::RetirementDemand,demand:crate::RetirementDemand)->bool{grant.copy_bytes>=demand.copy_bytes&&grant.depth>=demand.depth}
}
use retained_clone::{OriginalSourceTurnIdentity as Turn,RetainedCloneRef,RetainedCloneRef as Ref};
pub type Done<'r>=Option<Result<RetainedCloneStep,ValueError>>;
pub struct Reply<'r>(pub &'r ());
impl Reply<'_>{pub fn complete(self,value:Result<RetainedCloneStep,ValueError>)->Done<'static>{Some(value)}}
pub trait Mutation<P>{type Diff;}
pub struct XlsxSnapshot;
#[derive(Debug,PartialEq,Eq)] pub struct XlsxDiff(u8);
#[derive(Debug,PartialEq,Eq)] pub struct TestMutation(u8);
impl Mutation<XlsxSnapshot> for TestMutation{type Diff=XlsxDiff;}
pub enum RetainedMutationDecision<D>{Admitted(D,Vec<()>),Refused(Vec<()>)}
pub struct RetainedMutationCloseContext<'a,M>{pub factory:&'a M}
impl<M> Copy for RetainedMutationCloseContext<'_,M>{}
impl<M> Clone for RetainedMutationCloseContext<'_,M>{fn clone(&self)->Self{*self}}
'''

checks = r'''
use routing::{RoutedXlsxPreparation, XlsxMutationDispatch, XlsxPreparationRoute};
type Draft<'a> = Ref<'a,TestMutation>;
type Source<'a> = Ref<'a,XlsxSnapshot>;
type Patch<'a> = Ref<'a,XlsxDiff>;
type Close<'a> = RetainedMutationCloseContext<'a,TestMutation>;

pub struct Child<const ID:u8>{phase:u8,pending:Option<Turn>}
impl<const ID:u8> RetainedMutationPreparation<XlsxSnapshot,TestMutation> for Child<ID>{
    fn new()->Self{Self{phase:0,pending:None}}
    fn birth_work()->Result<u64,ValueError>{Ok(u64::from(ID)+2)}
    fn decision_demand(&self,_:Draft<'_>,_:Source<'_>,_:usize,_:u64)->Result<RetirementDemand,ValueError>{Ok(small())}
    fn decision_work_demand(&self,_:Draft<'_>,_:Source<'_>,_:usize,_:u64)->Result<u64,ValueError>{Ok(1)}
    fn decide_reply<'r>(&mut self,m:Draft<'_>,_:Source<'_>,_:usize,_:u64,e:&mut RetainedAllocationEffect<'_>,r:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
        assert_eq!(m.get().0,ID);
        if recover{
            if self.pending!=Some(e.turn){return Err(ValueError)}
            self.pending=None;self.phase=1;return Ok(r.complete(Ok(RetainedCloneStep::Complete(Default::default()))))
        }
        assert!(self.phase==0&&self.pending.is_none());
        assert!(e.performed(1)?);
        self.pending=Some(e.turn);Ok(None)
    }
    fn take_decision(&mut self)->RetainedMutationDecision<XlsxDiff>{
        assert_eq!(self.phase,1);self.phase=2; RetainedMutationDecision::Admitted(XlsxDiff(ID),Vec::new())
    }
    fn inverse_demand(&self,_:Draft<'_>,_:Source<'_>,_:Patch<'_>,_:usize,_:u64)->Result<RetirementDemand,ValueError>{Ok(small())}
    fn inverse_work_demand(&self,_:Draft<'_>,_:Source<'_>,_:Patch<'_>,_:usize,_:u64)->Result<u64,ValueError>{Ok(1)}
    fn inverse_reply<'r>(&mut self,_:Draft<'_>,_:Source<'_>,diff:Patch<'_>,_:usize,_:u64,e:&mut RetainedAllocationEffect<'_>,r:Reply<'r>,_:bool)->Result<Done<'r>,ValueError>{
        assert_eq!(diff.get().0,ID);assert_eq!(self.phase,2);assert!(e.performed(1)?);
        self.phase=3;Ok(r.complete(Ok(RetainedCloneStep::Complete(Default::default()))))
    }
    fn take_inverse(&mut self)->Vec<TestMutation>{assert_eq!(self.phase,3);self.phase=4;vec![TestMutation(10+ID)]}
    fn begin_close(&mut self){assert!(self.pending.is_none());self.phase=5;}
    fn close_started(&self)->bool{self.phase>=5}
    fn begin_close_demand(&self)->RetirementDemand{small()}
    fn begin_close_work_demand(&self)->u64{1}
    fn begin_close_paid(&mut self,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
        let before=e.performed_work();
        let result=if self.pending.is_some(){Err(ValueError)}else{self.begin_close();assert!(e.performed(1).unwrap());Ok(Default::default())};
        RetainedWorkOutcome{result,work:e.performed_work()-before}
    }
    fn close_demand(&self,_:Close<'_>,_:usize)->Result<RetirementDemand,ValueError>{Ok(small())}
    fn close_work_demand(&self,_:Close<'_>,_:usize)->Result<u64,ValueError>{Ok(1)}
    fn requires_original_birth(&self)->bool{self.phase==5}
    fn requires_original_control(&self)->bool{self.phase==6}
    fn close_original_birth_step(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:RetainedCloneGrant)->OriginalRetirementPoll{
        assert_eq!(self.phase,5);self.phase=6;
        RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0})
    }
    fn close_reply<'r>(&mut self,_:Close<'_>,loan:Option<&mut OriginalRetirementCloseLoan<'_>>,_:usize,e:&mut RetainedAllocationEffect<'_>,r:Reply<'r>,_:bool)->Result<Done<'r>,ValueError>{
        assert!(loan.is_some()&&self.phase==6);assert!(e.performed(1)?);self.phase=7;
        Ok(r.complete(Ok(RetainedCloneStep::Complete(Default::default()))))
    }
    fn terminal_is_empty(&self)->bool{self.phase==7}
}

impl XlsxMutationDispatch for TestMutation{
    type Insertion=Child<1>;type Replacement=Child<2>;type Removal=Child<3>;
    type ContentType=Child<5>;type Relationship=Child<6>;
    fn retained_route(&self)->Result<XlsxPreparationRoute,ValueError>{
        match self.0{1=>Ok(XlsxPreparationRoute::Insertion),2=>Ok(XlsxPreparationRoute::Replacement),
            3=>Ok(XlsxPreparationRoute::Removal),
            5=>Ok(XlsxPreparationRoute::ContentType),6=>Ok(XlsxPreparationRoute::Relationship),_=>Err(ValueError)}
    }
}

fn small()->RetirementDemand{RetirementDemand{copy_bytes:2,depth:1}}
fn effect(paid:&mut u128,grant:RetirementDemand,remaining:u64,turn:Turn)->RetainedAllocationEffect<'_>{RetainedAllocationEffect{grant,remaining,paid,turn}}
fn case(id:u8, birth_work:u64){
    for cut in 0..=4{
        let mut routed=RoutedXlsxPreparation::<TestMutation>::new();
        let original=XlsxSnapshot;
        let draft=TestMutation(id);
        let source=Ref{value:&original,id:40};
        let mutation=Ref{value:&draft,id:20};
        let context=RetainedMutationCloseContext{factory:&draft};
        let reply=|| Reply(&());
        let mut paid=0;
        let demand=routed.decision_demand(mutation,source,4096,birth_work).unwrap();
        assert_eq!(routed.decision_work_demand(mutation,source,4096,birth_work).unwrap(),birth_work);
        assert!(routed.decide_reply(mutation,source,4096,birth_work,&mut effect(&mut paid,demand,birth_work,Turn(1,1)),reply(),true).is_err());
        let denied=routed.decide_reply(mutation,source,4096,birth_work,&mut effect(&mut paid,small(),birth_work,Turn(1,1)),reply(),false).unwrap();
        assert!(matches!(denied,Some(Ok(RetainedCloneStep::Progress(_))))&&paid==0);
        if cut>0{
            assert!(matches!(routed.decide_reply(mutation,source,4096,birth_work,&mut effect(&mut paid,demand,birth_work,Turn(1,1)),reply(),false).unwrap(),Some(Ok(RetainedCloneStep::Progress(_)))));
            assert_eq!(paid,u128::from(birth_work));
            let other_mutation=Ref{value:&draft,id:99};
            assert!(routed.decision_demand(other_mutation,source,4096,1).is_err());
            assert!(routed.decide_reply(mutation,source,4096,1,&mut effect(&mut paid,small(),1,Turn(2,2)),reply(),false).is_err());
        }
        if cut>1{
            let pending=routed.decide_reply(mutation,source,4096,1,&mut effect(&mut paid,small(),1,Turn(1,2)),reply(),false).unwrap();
            assert!(pending.is_none());
            let short_close=routed.begin_close_paid(&mut effect(&mut paid,demand,2,Turn(1,9)));
            assert!(short_close.result.is_err()&&!routed.close_started());
            assert!(routed.decide_reply(mutation,source,4096,1,&mut effect(&mut paid,small(),0,Turn(1,3)),reply(),true).is_err());
            let recovered=routed.decide_reply(mutation,source,4096,1,&mut effect(&mut paid,small(),0,Turn(1,2)),reply(),true).unwrap();
            assert!(matches!(recovered,Some(Ok(RetainedCloneStep::Complete(_)))));
        }
        if cut>2{
            let RetainedMutationDecision::Admitted(diff,rows)=routed.take_decision() else {panic!()};
            assert_eq!(diff,XlsxDiff(id));assert!(rows.is_empty());
            let applied=routed.inverse_reply(mutation,source,Ref{value:&diff,id:55},4096,1,&mut effect(&mut paid,small(),1,Turn(1,4)),reply(),false).unwrap();
            assert!(matches!(applied,Some(Ok(RetainedCloneStep::Complete(_)))));
        }
        if cut>3{assert_eq!(routed.take_inverse(),vec![TestMutation(10+id)]);}
        let grant=routed.begin_close_demand();let required=routed.begin_close_work_demand();
        let denied=routed.begin_close_paid(&mut effect(&mut paid,grant,required-1,Turn(1,5)));
        assert_eq!(denied.work,0);
        assert!(!routed.close_started());
        let closing=routed.begin_close_paid(&mut effect(&mut paid,grant,required,Turn(1,5)));
        assert_eq!(closing.work,u128::from(required));assert!(closing.result.is_ok());
        let mut loan=OriginalRetirementCloseLoan(&());
        if cut>0{
            assert!(routed.requires_original_birth());
            let RetainedWorkPoll::Complete(birth)=routed.close_original_birth_step(&mut loan,small());
            birth.result.unwrap();assert!(routed.requires_original_control());
            assert!(routed.close_reply(context,Some(&mut loan),4096,&mut effect(&mut paid,small(),1,Turn(2,6)),reply(),false).is_err());
            routed.close_reply(context,Some(&mut loan),4096,&mut effect(&mut paid,small(),1,Turn(1,6)),reply(),false).unwrap().unwrap().unwrap();
        }
        assert!(routed.terminal_is_empty());
    }
}
'''
with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as directory:
    main = Path(directory) / "law.rs"
    binary = main.with_suffix("")
    tests = "".join(f'case({row["testOwner"]},{row["birthWork"]});' for row in cases)
    main.write_text(support + trait + f'\n#[path="{source.resolve()}"] mod routing;\n' + checks + "fn main(){" + tests + "}")
    subprocess.run(["rustc", "--edition=2021", "-Awarnings", str(main), "-o", str(binary)], check=True, timeout=30)
    subprocess.run([binary], check=True, timeout=30)
print(f"Actual XLSX route custody passed four stages and five cancellation cuts across {len(cases)} owners")
