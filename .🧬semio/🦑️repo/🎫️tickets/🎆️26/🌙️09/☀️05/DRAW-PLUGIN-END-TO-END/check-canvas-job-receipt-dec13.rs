use semio_framework_job::{Generation, OperationId, OriginalSourceTurnIdentity, RetainedCloneGrant, RetainedCloneProgress};
use semio_framework_job_return_budget::OriginalReturnBudgetSnapshot;
use semio_framework_value::ValueError;
use semio_framework_value::native_decoding::owned::OriginalSourceTurnIssuer;
use std::panic::{AssertUnwindSafe,catch_unwind};
type P=RetainedCloneProgress;

fn refused(text:&'static str)->ValueError{ValueError::invariant(text)}

const STOCK:RetainedCloneGrant=RetainedCloneGrant{
    maximum_items:32,maximum_copy_bytes:65536,maximum_capacity_bytes:8192,maximum_release_bytes:8192,maximum_depth:8,
};
const RECEIPT:P=P{copied_items:2,copied_bytes:39,retained_capacity_bytes:128,released_bytes:7};

struct Budget {state:OriginalReturnBudgetSnapshot,bound:bool,refused:bool}

impl Budget {
    fn get_mut(&mut self)->&mut Self{self}
    fn is_bound(&self)->bool{self.bound}
    fn refusal(&self)->Option<ValueError>{self.refused.then(||refused("fixture Source refusal"))}
    fn snapshot(&self)->OriginalReturnBudgetSnapshot{self.state}
}

struct Parent(OriginalSourceTurnIssuer);
impl Parent {
    fn dispatch(&self)->OriginalSourceTurnIdentity{self.0.issue().unwrap().identity()}
    fn validate_borrowed_context(&self,cx:&StepContext<'_>)->Result<(),ValueError>{
        if self.0.identity()!=cx.turn.issuer(){return Err(refused("fixture foreign turn"));} Ok(())
    }
}

struct StepContext<'a> {
    parent:&'a Parent,
    turn:OriginalSourceTurnIdentity,
    operation:OperationId,
    generation:Generation,
    grant:RetainedCloneGrant,
    return_budget:Option<&'a mut Budget>,
    retained_progress:&'a mut P,
}
impl StepContext<'_> {
    fn original_source_parent(&self)->Result<&Parent,ValueError>{Ok(self.parent)}
    fn original_source_turn_identity(&self)->Option<OriginalSourceTurnIdentity>{Some(self.turn)}
    fn operation(&self)->OperationId{self.operation}
    fn generation(&self)->Generation{self.generation}
    fn retained_recipient_is_admitted(&self)->bool{true}
    fn retained_grant(&self)->RetainedCloneGrant{self.grant}
    fn charge_retained_item(&mut self,copy:usize,_:usize,_:usize)->Result<bool,ValueError>{
        let p=P{copied_items:1,copied_bytes:copy,..P::default()};
        if !p.fits(self.grant){return Ok(false);}
        let total=self.retained_progress.checked_add(p)?;
        if let Some(budget)=self.return_budget.as_mut(){
            if budget.bound{budget.post_conserved_retained_receipt(p)?;}
        }
        *self.retained_progress=total;
        Ok(true)
    }
    fn charge_retirement_retained_item(&mut self,copy:usize,cap:usize,release:usize)->Result<bool,ValueError>{
        self.charge_retained_item(copy,cap,release)
    }
}

fn budget()->Budget {
    Budget{state:OriginalReturnBudgetSnapshot{granted:STOCK,fuel:100,spent:P::default(),work:0,
        held_items:0,held_copy_bytes:0,held_release_bytes:0,held_capacity_bytes:0,held_fuel:0,claims:0,serial:1},bound:true,refused:false}
}
fn turn<'a>(parent:&'a Parent,ledger:&'a mut Budget,total:&'a mut P)->StepContext<'a>{
    StepContext{parent,turn:parent.dispatch(),operation:OperationId(41),generation:Generation(9),
        grant:STOCK,return_budget:Some(ledger),retained_progress:total}
}

#[test]
fn posts_once_after_turn_unwind_and_retires_on_original_source(){
    let source=Parent(OriginalSourceTurnIssuer::new());
    let mut budget=budget();let mut total=P::default();let mut owner=None;
    let before=catch_unwind(AssertUnwindSafe(||{
        let mut cx=turn(&source,&mut budget,&mut total);
        assert!(cx.reserve_original_retained_receipt(&mut owner,STOCK).unwrap());
        owner.as_mut().unwrap().record(RECEIPT).unwrap();
        panic!("frame interrupted before settlement");
    }));
    assert!(before.is_err());
    let baseline=total;
    assert_eq!(baseline,budget.state.spent);
    assert!(!owner.as_ref().unwrap().is_settled());
    let after=catch_unwind(AssertUnwindSafe(||{
        let mut cx=turn(&source,&mut budget,&mut total);
        assert!(cx.settle_original_retained_receipt(owner.as_mut().unwrap()).unwrap());
        panic!("frame interrupted after settlement");
    }));
    assert!(after.is_err());
    let expected=baseline.checked_add(RECEIPT).unwrap();
    assert_eq!(total,expected);
    assert_eq!(budget.state.spent,expected);
    {
        let mut cx=turn(&source,&mut budget,&mut total);
        assert!(cx.settle_original_retained_receipt(owner.as_mut().unwrap()).unwrap());
        assert_eq!(*cx.retained_progress,expected);
        assert!(cx.close_original_retained_receipt(&mut owner).unwrap());
        assert!(owner.is_none());
    }
    println!("receipt once {} {} {} {}",RECEIPT.copied_items,RECEIPT.copied_bytes,RECEIPT.retained_capacity_bytes,RECEIPT.released_bytes);
}

#[test]
fn short_grant_and_foreign_source_leave_both_ledgers_and_action_unchanged(){
    let source=Parent(OriginalSourceTurnIssuer::new());
    let foreign=Parent(OriginalSourceTurnIssuer::new());
    let mut budget=budget();let mut total=P::default();let mut owner=None;
    assert!(turn(&source,&mut budget,&mut total).reserve_original_retained_receipt(&mut owner,STOCK).unwrap());
    owner.as_mut().unwrap().record(RECEIPT).unwrap();
    let baseline=total;
    let mut cx=turn(&foreign,&mut budget,&mut total);
    assert!(cx.settle_original_retained_receipt(owner.as_mut().unwrap()).is_err());
    assert!(cx.close_original_retained_receipt(&mut owner).is_err());
    let mut cx=turn(&source,&mut budget,&mut total);
    cx.generation=Generation(10);
    assert!(cx.settle_original_retained_receipt(owner.as_mut().unwrap()).is_err());
    cx.generation=Generation(9);
    cx.grant.maximum_copy_bytes=0;
    assert!(!cx.settle_original_retained_receipt(owner.as_mut().unwrap()).unwrap());
    assert!(!cx.close_original_retained_receipt(&mut owner).unwrap());
    assert_eq!(*cx.retained_progress,baseline);
    assert_eq!(budget.state.spent,baseline);
    assert!(!owner.as_ref().unwrap().is_settled());
}

#[test]
fn refused_or_unbound_source_does_not_post_recipient_or_mark_receipt(){
    let source=Parent(OriginalSourceTurnIssuer::new());
    let mut budget=budget();let mut total=P::default();let mut owner=None;
    assert!(turn(&source,&mut budget,&mut total).reserve_original_retained_receipt(&mut owner,STOCK).unwrap());
    owner.as_mut().unwrap().record(RECEIPT).unwrap();
    let baseline=total;
    budget.bound=false;
    assert!(turn(&source,&mut budget,&mut total).settle_original_retained_receipt(owner.as_mut().unwrap()).is_err());
    budget.bound=true;
    budget.state.held_copy_bytes=STOCK.maximum_copy_bytes-baseline.copied_bytes;
    assert!(turn(&source,&mut budget,&mut total).settle_original_retained_receipt(owner.as_mut().unwrap()).is_err());
    assert_eq!(total,baseline);
    assert_eq!(budget.state.spent,baseline);
    assert!(!owner.as_ref().unwrap().is_settled());
    budget.state.held_copy_bytes=0;
    assert!(turn(&source,&mut budget,&mut total).settle_original_retained_receipt(owner.as_mut().unwrap()).unwrap());
}

#[test]
fn unfilled_cancelled_action_and_overquote_record_preserve_ownership(){
    let source=Parent(OriginalSourceTurnIssuer::new());
    let mut budget=budget();let mut total=P::default();let mut owner=None;
    let mut cx=turn(&source,&mut budget,&mut total);
    cx.grant.maximum_copy_bytes=0;
    assert!(!cx.reserve_original_retained_receipt(&mut owner,STOCK).unwrap());
    assert!(owner.is_none());
    cx.grant=STOCK;
    let quote=RetainedCloneGrant{maximum_copy_bytes:10,..STOCK};
    assert!(cx.reserve_original_retained_receipt(&mut owner,quote).unwrap());
    assert!(cx.close_original_retained_receipt(&mut owner).unwrap());
    assert!(cx.reserve_original_retained_receipt(&mut owner,quote).unwrap());
    let receipt=owner.as_mut().unwrap();
    assert!(!receipt.has_actual());
    receipt.record(RECEIPT).unwrap();
    assert!(receipt.record(P::default()).is_err());
    assert!(cx.settle_original_retained_receipt(receipt).is_err());
    assert!(receipt.has_actual()&&!receipt.is_settled());
    assert!(!cx.close_original_retained_receipt(&mut owner).unwrap());
}
