//! 🧹️ Checks one-fuel original capture close and cancellation custody.

use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, close_original_effect_step};
use semio_framework_trace::observe_heap_allocations_on_this_thread;
use semio_framework_value::{OriginalRetirementPoll, RetainedWorkPoll, retained_clone::RetainedCloneGrant};
use semio_s_spatial_kernel_semio_session::{Session, SessionCapture};
#[test]
fn original_session_capture_close_keeps_actual_one_fuel_work_and_cancel_custody() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let denied = law["deniedWork"].as_array().unwrap();
    let shortfall = law["shortfall"].as_u64().unwrap();
    let stock = RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 128 << 20, maximum_capacity_bytes: 256 << 20, maximum_release_bytes: 512 << 20, maximum_depth: 4096 };
    for cancel in [None, Some(0), Some(1), Some(3)] {
        let (mut source, allocation) = observe_heap_allocations_on_this_thread(|| SessionCapture::owned(Session::new()));
        assert_eq!(source.next_close_work_demand(stock.maximum_copy_bytes).unwrap(), law["initialQuote"].as_u64().unwrap());
        let initial = allocation.requested_bytes - allocation.released_bytes;
        let (mut born, mut free) = (0, 0);
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(97146), Generation(17), stock, || Some(1000), 1500, 32768);
        let mut closed_after = None;
        for call in 0..100000 {
            if source.terminal_is_empty() {
                closed_after = Some(call);
                break;
            }
            if cancel == Some(call) {
                caller.cancel().cancel_now()
            }
            let quote = source.next_close_work_demand(stock.maximum_copy_bytes).unwrap();
            let d = semio_framework_value::RetirementDemand {
                copy_bytes: source.next_close_copy_byte_demand().unwrap(),
                capacity_bytes: source.next_close_capacity_byte_demand(stock.maximum_copy_bytes).unwrap(),
                release_bytes: source.next_close_release_byte_demand().unwrap(),
                depth: source.next_close_depth_demand().unwrap(),
            };
            let (_, heap) = observe_heap_allocations_on_this_thread(|| {
                caller
                    .retirement_turn(RetainedCloneGrant { maximum_items: 0, ..stock }, |cx| {
                        let blocked = close_original_effect_step(cx, d, |_| -> OriginalRetirementPoll { panic!("zero grant entered capture close") })?;
                        assert_eq!(blocked.progress(), Default::default());
                        Ok(())
                    })
                    .unwrap()
            });
            assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
            assert_eq!(caller.receipt(), Default::default());
            if quote > 0 {
                let short = quote.checked_sub(shortfall).filter(|short| *short != 0);
                for ceiling in denied.iter().map(|value| value.as_u64().unwrap()).chain(short) {
                    if ceiling >= quote { continue; }
                    let before = caller.fuel_remaining();
                    let (_, heap) = observe_heap_allocations_on_this_thread(|| caller.retirement_turn(RetainedCloneGrant { maximum_items: 1, ..stock }, |cx| {
                        cx.with_original_work_loan(ceiling, 1500, |cx| {
                            let observed = cx.with_original_effect(RetainedCloneGrant { maximum_items: 1, ..stock }, |_, effect| source.close_original_step(effect))?;
                            if let Some((poll, performed)) = observed {
                                assert_eq!(performed, 0);
                                match poll {
                                    RetainedWorkPoll::Complete(turn) => { assert_eq!(turn.work, 0); if let Ok(step) = turn.result { assert_eq!(step.progress(), Default::default()); } },
                                    RetainedWorkPoll::Pending { work } => assert_eq!(work, 0),
                                }
                            }
                            Ok(())
                        })
                    }).unwrap());
                    assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
                    assert_eq!(caller.receipt(), Default::default());
                    assert_eq!(caller.fuel_remaining(), before);
                    assert_eq!(source.next_close_work_demand(stock.maximum_copy_bytes).unwrap(), quote);
                }
            }
            let (_, heap) = observe_heap_allocations_on_this_thread(|| {
                caller
                    .retirement_turn(RetainedCloneGrant { maximum_items: 512, ..stock }, |cx| {
                        cx.with_original_work_loan(quote, 1500, |cx| {
                            close_original_effect_step(cx, d, |effect| {
                                let poll = source.close_original_step(effect);
                                let work = match &poll {
                                    RetainedWorkPoll::Complete(turn) => turn.work,
                                    RetainedWorkPoll::Pending { work } => *work,
                                };
                                assert!(work <= u128::from(quote));
                                poll
                            })?;
                            Ok(())
                        })
                    })
                    .unwrap()
            });
            let progress = caller.receipt();
            assert_eq!((heap.requested_bytes, heap.released_bytes), (progress.retained_capacity_bytes, progress.released_bytes));
            born += heap.requested_bytes;
            free += heap.released_bytes;
        }
        let closed = source.terminal_is_empty();
        assert_eq!(source.next_close_work_demand(stock.maximum_copy_bytes).unwrap(), law["terminalQuote"].as_u64().unwrap());
        drop(source);
        caller.retire(stock);
        assert!(closed && closed_after.is_some_and(|turns| turns <= 200), "capture closed after {closed_after:?} turns with cancellation at {cancel:?}");
        assert_eq!(initial + born, free);
    }
}
