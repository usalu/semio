"""🧪 Exercise actual numeric Store preparation dispatch with controlled child owners."""
from pathlib import Path
import subprocess
import tempfile

root = Path(__file__).parent
mutations = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base") / "🧬️schema/🧬️mutations"
source = mutations / "🧳️retained-store/numeric-insert.rs"
canonical = (mutations / "➕️insert-cell/🦀️.rs").read_text()
start = canonical.index("impl semio_s_artifact_stdio_xlsx_base_retained_store::NumericInsertionInverse")
canonical = canonical[start:canonical.index("impl protocol::ColdMutationKind", start)]
framework = Path("🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🦀️.rs").read_text()
start = framework.index("pub trait RetainedMutationPreparation")
trait = framework[start:framework.index("/// 🧬️ Retained semantics", start)]
trait = trait.replace("P,M:Mutation<P,Diff:RetainedDiff<P>>", "P,M:Mutation<P>").replace("semio_framework_value::", "crate::")
trait = "type Reply<'r> = RetainedReply<'r>; type Done<'r> = RetainedDone<'r>;\n" + trait
stubs = r'''
extern crate self as semio_framework_replication_retained;
pub mod retained { pub use crate::{RetainedDone as Done, RetainedFlight as Flight, RetainedReply as Reply, RetainedMutationCloseContext, RetainedMutationDecision, RetainedMutationPreparation, retained_conclude as conclude, retained_polled as polled}; }
extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_stdio_xlsx_base_retained_inverse;
extern crate self as semio_s_artifact_stdio_xlsx_base_retained_insert;
extern crate self as semio_s_artifact_stdio_xlsx_base_retained_store;
pub use adapter::NumericInsertionInverse;
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_framework_replication_mutation;
pub mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema {
    pub mod diff { pub use crate::XlsxDiff; }
    pub mod snapshot { pub use crate::XlsxSnapshot; }
}}}}}
pub use retained_insert::ScalarNumericPreparation;
pub trait ScalarNumericMutationSource { fn fixture_value(&self) -> u8; }
pub type ScalarInverseRevision = ();
pub struct ScalarInverseParts<M>(std::marker::PhantomData<M>);
pub struct ScalarNumericInverseSources<'a,'b,'c>{ pub root:u8, pub inserted:u8, marker:std::marker::PhantomData<(&'a (), &'b (), &'c ())> }
type Factory<M> = std::sync::Arc<dyn ArtifactOwnedValueRetirementFactory<M>>;
#[derive(Clone, Copy, Default)] pub struct RetirementDemand { pub copy_bytes: usize, pub depth: usize }
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)] pub struct RetainedCloneProgress { pub copied_items: usize, pub copied_bytes: usize }
#[derive(Clone, Copy, Debug)] pub enum RetainedCloneStep { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress) }
impl RetainedCloneStep { pub fn progress(&self) -> RetainedCloneProgress { match self { Self::Progress(p) | Self::Complete(p) => *p } } }
#[derive(Clone, Copy, Debug)] pub struct ValueError;
pub enum ValueRefusalKind { UnsupportedOwner }
impl ValueError { pub fn invariant(_: &str) -> Self { Self } pub fn literal(_: ValueRefusalKind, _: &str) -> Self { Self } }
pub struct RetainedWorkOutcome<T,E=ValueError> { pub result: Result<T,E>, pub work: u128 }
pub enum RetainedWorkPoll<T=RetainedCloneStep,E=ValueError> { Complete(RetainedWorkOutcome<T,E>), Pending { work: u128 } }
pub type OriginalRetirementPoll = RetainedWorkPoll;
pub struct OriginalRetirementCloseLoan<'a>(pub &'a ());
pub type RetainedCloneGrant = RetirementDemand;
pub struct RetainedAllocationEffect<'a> { pub grant: RetainedCloneGrant, pub remaining: u64, pub paid: &'a mut u128 }
impl RetainedAllocationEffect<'_> {
    pub fn grant(&self) -> RetainedCloneGrant { self.grant }
    pub fn remaining_work_units(&self) -> Result<u64,ValueError> { Ok(self.remaining) }
    pub fn performed_work(&self) -> u128 { *self.paid }
    pub fn performed(&mut self, work: u64) -> Result<bool,ValueError> {
        if work > self.remaining { return Ok(false); }
        self.remaining -= work; *self.paid += u128::from(work); Ok(true)
    }
}
pub mod retained_clone {
    pub fn retained_clone_grant_admits(grant: crate::RetainedCloneGrant, quote: crate::RetirementDemand) -> bool { grant.copy_bytes >= quote.copy_bytes }
    pub type RetainedCloneRef<'a,T> = &'a T;
}
pub use retained_clone::RetainedCloneRef;
pub type RetainedDone<'a> = Result<RetainedCloneStep,ValueError>;
pub struct RetainedReply<'a>(pub &'a ());
impl RetainedReply<'_> { pub fn complete(self, step: Result<RetainedCloneStep,ValueError>) -> RetainedDone<'static> { step } }
#[derive(Default)] pub struct RetainedFlight;
impl RetainedFlight { pub fn idle(&self) -> bool { true } }
pub struct RetirementPollExit;
impl From<ValueError> for RetirementPollExit { fn from(_: ValueError) -> Self { Self } }
pub fn retained_polled(
    _: &mut RetainedFlight, e: &mut RetainedAllocationEffect<'_>, _: bool, _: u8, _: usize, work: &mut u128,
    child: impl FnOnce(&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll
) -> Result<Result<RetainedCloneStep, ValueError>,RetirementPollExit> {
    match child(e) {
        RetainedWorkPoll::Complete(turn) => { *work += turn.work; Ok(turn.result) }
        RetainedWorkPoll::Pending { .. } => Err(RetirementPollExit)
    }
}
pub fn retained_conclude<'r>(
    effect: &mut RetainedAllocationEffect<'_>, base: u128, turn: Result<RetainedCloneStep, RetirementPollExit>, work: u128,
    _: impl FnOnce(&RetainedCloneStep)->RetainedCloneProgress, reply: RetainedReply<'r>
) -> Result<RetainedDone<'r>,ValueError> {
    assert_eq!(effect.performed_work()-base, work);
    Ok(reply.complete(turn.map_err(|_| ValueError)))
}
pub trait Mutation<P> { type Diff; }
pub struct XlsxSnapshot;
#[derive(Debug,PartialEq,Eq)] pub struct XlsxDiff(u8);
#[derive(Debug,PartialEq,Eq)] pub struct XlsxMutation(u8);
impl Mutation<XlsxSnapshot> for XlsxMutation { type Diff = XlsxDiff; }
impl ScalarNumericMutationSource for XlsxMutation { fn fixture_value(&self) -> u8 { self.0 } }
pub enum RetainedMutationDecision<D> { Admitted(D,Vec<()>), Refused(Vec<()>) }
pub struct RetainedMutationCloseContext<'a,M> { pub mutations: &'a Factory<M> }
impl<M> Copy for RetainedMutationCloseContext<'_,M> {}
impl<M> Clone for RetainedMutationCloseContext<'_,M> { fn clone(&self)->Self{*self} }
fn quote() -> RetirementDemand { RetirementDemand { copy_bytes: 300, depth: 1 } }
fn paid(e: &mut RetainedAllocationEffect<'_>) -> RetainedCloneProgress { assert!(e.performed(1).unwrap()); RetainedCloneProgress { copied_items: 1, copied_bytes: 1 } }
mod retained_inverse {
    use super::*;
    pub fn scalar_inverse_frame_demand() -> RetirementDemand { quote() }
    pub fn frame_scalar_inverse(
        _: &ScalarInverseRevision, root:u8, inserted:u8, _: &mut ScalarInverseParts<XlsxMutation>,
        rows:&mut Option<Vec<XlsxMutation>>, effect:&mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep,ValueError> {
        assert_eq!((root, inserted), (31, 48));
        *rows=Some(vec![XlsxMutation(11)]); Ok(RetainedCloneStep::Complete(paid(effect)))
    }
}
mod retained_insert {
    pub use crate::{ScalarInverseParts,ScalarInverseRevision,ScalarNumericInverseSources};
    use super::*;
    pub struct ScalarNumericPreparation { closed: bool, closing: bool }
    impl ScalarNumericPreparation {
        pub fn receive_demand()->RetirementDemand { quote() }
        pub fn next_demand<M:ScalarNumericMutationSource>(&self,_:&M,_:&XlsxSnapshot,_:&Option<XlsxDiff>)->Result<(RetirementDemand,u64),ValueError> { Ok((quote(),1)) }
        pub fn receive<M:ScalarNumericMutationSource>(_:&M,_:&XlsxSnapshot,out:&mut Option<Self>,e:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError> {
            *out=Some(Self{closed:false,closing:false}); Ok(RetainedCloneStep::Complete(paid(e)))
        }
        pub fn advance<M:ScalarNumericMutationSource>(&mut self,m:&M,_:&XlsxSnapshot,out:&mut Option<XlsxDiff>,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep> {
            *out=Some(XlsxDiff(m.fixture_value())); RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(paid(e))),work:1}
        }
        pub fn published(&self, out:&Option<XlsxDiff>)->bool { out.is_some() }
        pub fn close_started(&self)->bool { self.closing }
        pub fn terminal_is_empty(&self)->bool { self.closed }
        pub fn begin_close_demand()->RetirementDemand { quote() }
        pub fn begin_close(&mut self,e:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError> {
            self.closing=true; Ok(RetainedCloneStep::Complete(paid(e)))
        }
        pub fn close_demand(&self,_:&Option<XlsxDiff>,_:usize)->Result<(RetirementDemand,u64),ValueError>{Ok((quote(),1))}
        pub fn requires_original_birth(&self)->bool { false }
        pub fn requires_original_control(&self)->bool { false }
        pub fn close_original_birth_step(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:RetainedCloneGrant)->OriginalRetirementPoll { unreachable!() }
        pub fn close_into<'r>(&mut self,out:&mut Option<XlsxDiff>,_:Option<&mut OriginalRetirementCloseLoan<'_>>,_:usize,e:&mut RetainedAllocationEffect<'_>,r:RetainedReply<'r>,_:bool)->Result<RetainedDone<'r>,ValueError> {
            assert!(self.closing); *out=None; self.closed=true; Ok(r.complete(Ok(RetainedCloneStep::Complete(paid(e)))))
        }
    }
}
pub struct Drive<M> { ready:bool, closed:bool, marker:std::marker::PhantomData<M> }
impl<M> Default for Drive<M> { fn default()->Self {Self{ready:false,closed:false,marker:std::marker::PhantomData}} }
impl<M> Drive<M> {
    pub fn demand<N:ScalarNumericMutationSource>(&self,_:&N,_:RetirementDemand)->Result<(RetirementDemand,u64),ValueError>{Ok((quote(),1))}
    pub fn ready(&self)->bool {self.ready}
    pub fn terminal_is_empty(&self)->bool{self.closed}
    pub fn close_demand(&self)->Result<RetirementDemand,ValueError>{Ok(quote())}
    pub fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{self.closed=true;Ok(RetainedCloneStep::Complete(paid(effect)))}
    pub fn advance<N:ScalarNumericMutationSource>(&mut self,_:&retained_insert::ScalarNumericPreparation,_:&N,_:&XlsxSnapshot,_:&XlsxDiff,_:RetirementDemand,e:&mut RetainedAllocationEffect<'_>,frame:impl FnOnce(&ScalarInverseRevision,&ScalarNumericInverseSources<'_,'_,'_>,&mut ScalarInverseParts<M>,&mut RetainedAllocationEffect<'_>)->RetainedDone<'static>)->RetainedWorkOutcome<RetainedCloneStep> {
        self.ready=true; RetainedWorkOutcome{result:frame(&(),&ScalarNumericInverseSources{root:31,inserted:48,marker:std::marker::PhantomData},&mut ScalarInverseParts(std::marker::PhantomData),e),work:1}
    }
}
extern crate self as semio_framework_value_factory;
pub trait ArtifactOwnedValueRetirementFactory<M> {}
pub struct TestFactory;
impl ArtifactOwnedValueRetirementFactory<XlsxMutation> for TestFactory {}
pub mod vector {
    use super::*;
    pub struct FactoryVectorRetirement<T> { rows: Option<Vec<T>>, bound: Option<usize>, birth: bool, active: bool }
    impl<T: Send + 'static> FactoryVectorRetirement<T> {
        pub fn constructor_demand()->RetirementDemand { quote() }
        pub fn admit(rows:&mut Option<Vec<T>>, output:&mut Option<Self>, effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll {
            *output=Some(Self{rows:rows.take(),bound:None,birth:false,active:true});
            RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(paid(effect))),work:1})
        }
        pub fn demands(&self,factory:&Factory<T>,_:usize)->Result<RetirementDemand,ValueError>{
            if self.bound.is_some_and(|id| id != std::sync::Arc::as_ptr(factory).cast::<()>() as usize) { return Err(ValueError); }
            Ok(quote())
        }
        pub fn close_work_demand(&self,factory:&Factory<T>,body:usize)->Result<u64,ValueError>{ self.demands(factory,body)?;Ok(1) }
        pub fn terminal_is_empty(&self)->bool { self.rows.is_none() }
        pub fn requires_original_birth(&self)->bool { self.active && !self.birth }
        pub fn requires_original_control(&self)->bool { self.active && self.birth }
        pub fn close_original_birth_step(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:RetainedCloneGrant)->OriginalRetirementPoll {
            assert!(self.active && !self.birth);
            self.birth = true; RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0})
        }
        pub fn close_original_step(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll {
            assert!(self.active && self.birth);
            self.active=false; self.rows.take();
            RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(paid(effect))),work:1})
        }
        pub fn close_step(&mut self,factory:&Factory<T>,body:usize,_effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll {
            assert!(self.demands(factory,body).is_ok());
            panic!("published rows require their original control")
        }
    }
}
mod drive {
    pub use super::Drive as ScalarInverseDrive;
    pub fn fixed(copy_bytes: usize)->super::RetirementDemand {super::RetirementDemand{copy_bytes,depth:1}}
    pub fn progress(d:super::RetirementDemand,_:usize)->super::RetainedCloneProgress{super::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes}}
}

'''
checks = r'''
fn main() {
    use adapter::RetainedNumericInsert;
    for cut in 0..=4 {
        let (draft, base, mut paid_work) = (XlsxMutation(9), XlsxSnapshot, 0);
        let factory: Factory<XlsxMutation> = std::sync::Arc::new(TestFactory);
        let context = RetainedMutationCloseContext { mutations: &factory };
        let mut effect = RetainedAllocationEffect { grant: quote(), remaining: 100, paid: &mut paid_work };
        let mut owner=RetainedNumericInsert::new();
        let reply=|| RetainedReply(&());
        assert_eq!(owner.decision_work_demand(&draft,&base,300,0).unwrap(),0);
        if cut > 0 {
            assert!(matches!(owner.decide_reply(&draft,&base,300,1,&mut effect,reply(),false).unwrap().unwrap(),RetainedCloneStep::Progress(_)));
        }
        if cut > 1 {
            assert!(matches!(owner.decide_reply(&draft,&base,300,1,&mut effect,reply(),false).unwrap().unwrap(),RetainedCloneStep::Complete(_)));
        }
        if cut > 2 {
            let RetainedMutationDecision::Admitted(diff, rows) = owner.take_decision() else { panic!() };
            assert_eq!(diff,XlsxDiff(9));
            assert!(rows.is_empty());
            assert!(matches!(owner.inverse_reply(&draft,&base,&diff,300,1,&mut effect,reply(),false).unwrap().unwrap(),RetainedCloneStep::Complete(_)));
        }
        if cut > 3 { assert_eq!(owner.take_inverse(),vec![XlsxMutation(11)]); }
        owner.begin_close_paid(&mut effect).result.unwrap();
        for _ in 0..10 {
            if owner.terminal_is_empty() { break; }
            let mut loan=OriginalRetirementCloseLoan(&());
            if owner.requires_original_birth(){
                let RetainedWorkPoll::Complete(turn)=owner.close_original_birth_step(&mut loan,quote()) else { panic!() };
                turn.result.unwrap();
            }
            let original=owner.requires_original_control().then_some(&mut loan);
            let step=owner.close_reply(context,original,300,&mut effect,reply(),false).unwrap().unwrap();
            assert_eq!(owner.terminal_is_empty(),matches!(step,RetainedCloneStep::Complete(_)));
        }
        assert!(owner.terminal_is_empty());
    }
}
'''
with tempfile.TemporaryDirectory(dir=root / "🗑️generated") as d:
    code = Path(d) / "law.rs"
    binary = Path(d) / "law"
    custody = mutations / "↩️retained-inverse/custody.rs"
    code.write_text(stubs + f'\n#[path = "{custody.resolve()}"] mod custody; use custody::ScalarInverseCustody;\n' + trait + f'\n#[path = "{source.resolve()}"] mod adapter;\n' + canonical + checks)
    subprocess.run(["rustc", "--edition=2021", str(code), "-o", str(binary)], check=True, timeout=30)
    subprocess.run([binary], check=True, timeout=10)
print("Actual generic scalar preparation and canonical inverse hook close across five shaped interruption cuts")
