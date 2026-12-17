use std::{cell::{Cell, RefCell}, collections::VecDeque, future::Future, pin::pin, task::{Context, Poll, Waker}};

struct Job { remaining: u32, receipt: u32, host_bound: bool }
struct Runtime { jobs: RefCell<VecDeque<Job>>, consumed: Cell<u32> }
struct StepContext { initial: u32, routed: Vec<u32> }
struct Grant { maximum_items: u32 }
impl StepContext {
    fn retained_grant(&self) -> Grant { Grant { maximum_items: self.initial } }
    fn should_yield(&self) -> bool { false }
}

#[derive(Clone, Copy)]
struct Budget;
struct Identity;
struct Fault;
struct Scan { runnable: bool, contended: bool }
struct Output { receipt: u32, host_bound: bool }

mod semio_plugin_runtime_ops {
    pub mod ops_typed_operations {
        use super::super::*;
        pub struct TypedOperationGrant { pub units: u32 }
        impl TypedOperationGrant {
            pub fn turn(_: Budget, cx: &StepContext) -> Self { Self { units: cx.initial } }
        }

        pub async fn plugin_continue_typed_operations(
            runtime: &Runtime, grant: TypedOperationGrant, _: &mut Identity, _: &mut StepContext,
        ) -> Result<__RETURN_TYPE__, Fault> {
            let mut queue = runtime.jobs.borrow_mut();
            let (output, used) = match queue.front_mut() {
                Some(row) if grant.units != 0 => {
                    let used = row.remaining.min(grant.units);
                    row.remaining -= used;
                    let result = if row.remaining == 0 {
                        let done = queue.pop_front().unwrap();
                        Output { receipt: done.receipt, host_bound: done.host_bound }
                    } else { Output { receipt: 0, host_bound: false } };
                    runtime.consumed.set(runtime.consumed.get() + used);
                    (Some((1, result)), used)
                }
                _ => (None, 0),
            };
            let scan = Scan { runnable: !queue.is_empty(), contended: false };
            Ok(__RETURN_VALUE__)
        }
    }
}

fn route_exchange_output(_: u32, output: Output, effects: &mut Vec<u32>, cx: &mut StepContext) -> Result<(), Fault> {
    if output.receipt != 0 { cx.routed.push(output.receipt); }
    if output.host_bound { effects.push(output.receipt); }
    Ok(())
}
fn guest_turn_executing_us() -> Option<u64> { Some(1_000) }
fn quiet_slice_open(host_bound: bool, should_yield: bool, _: Option<u64>) -> bool { !host_bound && !should_yield }

__CANDIDATE_TYPE__

async fn actual_phase(runtime: &Runtime, budget: Budget, identity: &mut Identity, cx: &mut StepContext) -> Result<bool, Fault> {
    let mut effects = Vec::new();
    __EXACT_PHASE__
    Ok(typed_operation_scan.runnable)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let initial: u32 = args.next().unwrap().parse().unwrap();
    let jobs = args.map(|arg| {
        let w: Vec<u32> = arg.split(':').map(|x| x.parse().unwrap()).collect();
        Job { remaining: w[0], receipt: w[1], host_bound: w[2] == 1 }
    }).collect();
    let runtime = Runtime { jobs: RefCell::new(jobs), consumed: Cell::new(0) };
    let mut cx = StepContext { initial, routed: Vec::new() };
    let mut identity = Identity;
    let more = {
        let mut future = pin!(actual_phase(&runtime, Budget, &mut identity, &mut cx));
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(Ok(more)) => more,
            _ => panic!("Fixture hooks must complete synchronously"),
        }
    };
    println!("{};{};{}",runtime.consumed.get(),more,cx.routed.iter().map(u32::to_string).collect::<Vec<_>>().join(","));
}
