#![allow(dead_code)]
use std::cell::{Cell, RefCell};
use std::marker::PhantomData;

mod semio_framework_job {
    use crate::semio_framework::Fault;
    pub type OriginalTurnFailure = Fault;
    pub struct StepContext<'a> { pub receipt: &'a mut u64 }
}
mod semio_framework {
    #[derive(Debug)]
    pub enum FaultOrigin { Framework }
    pub struct FaultCode;
    impl FaultCode { pub fn new(_: &str) -> Self { Self } }
    #[derive(Debug)]
    pub struct Fault(pub &'static str);
    impl Fault {
        pub fn new(_: FaultOrigin, _: FaultCode, reason: &'static str) -> Self { Self(reason) }
        pub fn with_retryable(self, _: bool) -> Self { self }
    }

    pub mod kernel {
        pub enum UiTurnPatchTransfer { Refused, Empty, Transferred }
        pub struct Patches(pub Vec<Box<u64>>);
        impl Patches {
            pub fn iter(&self) -> impl Iterator<Item=&Box<u64>> { self.0.iter() }
            pub fn try_transfer_one(&mut self, receive: impl FnOnce(Box<u64>)) -> UiTurnPatchTransfer {
                match self.0.pop() {
                    Some(patch) => { receive(patch); UiTurnPatchTransfer::Transferred }
                    None => UiTurnPatchTransfer::Empty,
                }
            }
        }
        pub struct TurnResult {
            pub ui_patch_receipt: Option<u64>,
            pub ui_patches: Patches,
            pub retained_receipt: u64,
        }
        impl TurnResult {
            pub fn validate_ui_patch_receipt(&self) -> Result<(), &'static str> { Ok(()) }
        }
    }
}
mod instance_lifetime { pub const GUEST_LIFECYCLE_TURN_DEADLINE: &str = "finish"; }
use semio_framework::{Fault, kernel::{Patches, TurnResult}};
use semio_framework_job::StepContext;

trait PluginApp {}
struct App;
impl PluginApp for App {}
struct PluginRuntime<A> { guest_lifetimes: RefCell<Lifetime>, app: PhantomData<A> }
struct Lifetime;
impl Lifetime {
    fn finish_turn(&mut self, _: u32, _: u64) -> Result<(), &'static str> { outcome("finish") }
}
fn guest_turn_executing_us() -> u64 { 0 }
fn reactor_close_fault(reason: &'static str) -> Fault { Fault(reason) }
fn trace_turn_phase_retention(_: &str) {}

#[derive(Default)]
struct Pending { owned: Vec<Box<u64>>, committed: bool }
impl Pending {
    fn stage_emission<'a>(&mut self, _: u64, _: impl Iterator<Item=&'a Box<u64>>) -> Result<(), &'static str> { outcome("stage") }
    fn commit_emission(&mut self) { self.committed = true; record("commit"); }
    fn hand_back_turn(&mut self, patch: Box<u64>) { self.owned.push(patch); record("handback"); }
}
thread_local! {
    static AUDIT: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    static REFUSAL: Cell<&'static str> = const { Cell::new("") };
    static PENDING: RefCell<Pending> = RefCell::new(Pending::default());
}
fn with_pending_patches<T>(run: impl FnOnce(&RefCell<Pending>) -> T) -> T { PENDING.with(run) }
fn record(phase: &'static str) { AUDIT.with_borrow_mut(|events| events.push(phase)); }
fn outcome(phase: &'static str) -> Result<(), &'static str> {
    record(phase);
    if REFUSAL.get() == phase { Err(phase) } else { Ok(()) }
}

/*IMPLEMENTATION*/

fn main() {
    let cases: &[(&str,u64,u64,Option<u64>,&str,bool)] = &[/*FIXTURES*/];
    for (refuse, initial, work, final_receipt, expected_events, handed_back) in cases {
        AUDIT.with_borrow_mut(Vec::clear);
        REFUSAL.set(refuse);
        PENDING.replace(Pending::default());
        let runtime = PluginRuntime::<App> { guest_lifetimes: RefCell::new(Lifetime), app: PhantomData };
        let mut measured = *initial;
        let mut cx = StepContext { receipt: &mut measured };
        let patch = Box::new(72);
        let id = patch.as_ref() as *const u64;
        let input = TurnResult { ui_patch_receipt: Some(1), ui_patches: Patches(vec![patch]), retained_receipt: 0 };
        let published = publish_turn_result(&runtime, input, Some(41), true,
            |original, cx| {
                outcome("prepare").map_err(Fault)?;
                assert_eq!(original.retained_receipt,0);
                assert_eq!(original.ui_patches.0[0].as_ref() as *const u64,id);
                *cx.receipt += *work;
                Ok(())
            },
            |result, cx| {
                outcome("seal").map_err(Fault)?;
                result.retained_receipt = *cx.receipt;
                Ok(())
            },
            |result, ()| {
                record("publish");
                assert_eq!(result.ui_patches.0[0].as_ref() as *const u64,id);
                result.retained_receipt
            },
            &mut cx
        );
        assert_eq!(published.ok(),*final_receipt);
        assert_eq!(AUDIT.with_borrow(|events| events.join(",")),*expected_events);
        PENDING.with_borrow(|pending| {
            assert_eq!(pending.committed,final_receipt.is_some());
            assert_eq!(pending.owned.first().map(|patch| patch.as_ref() as *const u64),handed_back.then_some(id));
        });
    }
    println!("{} original publication ordering controls passed",cases.len());
}
