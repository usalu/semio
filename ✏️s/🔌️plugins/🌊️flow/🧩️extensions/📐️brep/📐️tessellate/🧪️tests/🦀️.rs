//! 🧪️ Two native retained callers share the original tessellation lane.

use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_plugin::ExtensionInvokeStep;

fn stock() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 65_536, maximum_copy_bytes: 1 << 23, maximum_capacity_bytes: 1 << 26, maximum_release_bytes: 1 << 26, maximum_depth: 4096 }
}

fn turn(resources: &TessellationResources, session: &SessionCapture, bytes: &[u8], caller: &mut OriginalJobFixtureCaller, grant: RetainedCloneGrant, waiting: bool) -> ExtensionInvokeStep {
    let result = caller.refreshed_turn(grant, |cx| {
        let fuel = cx.fuel_remaining();
        let result = resources.invoke(session, bytes, cx).unwrap();
        if waiting { assert_eq!(cx.fuel_remaining(), fuel); }
        Ok(result)
    }).unwrap();
    assert_eq!(result.retained_progress, caller.business_receipt());
    assert!(result.retained_progress.fits(grant));
    result
}

#[test]
fn a_one_fuel_lifecycle_turn_can_release_the_original_request() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️interleaved-tessellation.json")).unwrap();
    let release = &fixture["release"];
    let request = &fixture["requests"][0];
    let source = serde_json::to_vec(&serde_json::json!({
        "handle": "line-1", "tolerance": fixture["tolerance"], "nodeHash": request["nodeHash"],
        "windowId": request["windowId"], "windowKindId": request["windowKindId"]
    })).unwrap();
    let session = Session::new();
    let mut capture = session.capture();
    let mut resources = TessellationResources::new();
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(8720), Generation(1), stock(), || Some(1000), 1500, 1_000_000);
    let grant = RetainedCloneGrant { maximum_items: release["itemsPerTurn"].as_u64().unwrap() as usize, ..stock() };
    let turns = release["turnLimit"].as_u64().unwrap();
    for _ in 0..turns {
        turn(&resources, &capture, &source, &mut caller, grant, false);
        if resources.cursor.lock().unwrap().as_ref().is_some_and(|c| c.request.is_some()) { break; }
    }
    assert!(resources.cursor.lock().unwrap().as_ref().is_some_and(|c| c.request.is_some()));
    caller.renew_each_turn(release["fuelPerTurn"].as_u64().unwrap(), 1_000_000);
    resources.begin_close();
    for _ in 0..turns {
        if resources.terminal_is_empty() { break; }
        caller.retirement_turn(grant, |cx| resources.close_step(cx)).unwrap();
    }
    assert!(resources.terminal_is_empty());
    capture.retire_cold();
    session.close();
    caller.retire(stock());
}

#[test]
fn original_tessellation_waiter_retries_without_spending_or_stealing_owner() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️interleaved-tessellation.json")).unwrap();
    let requests = fixture["requests"].as_array().unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let session = Session::new();
        let handles = session.with_kernel(|kernel| requests.iter().map(|request| {
            let [start, end]: [[f64;3];2] = serde_json::from_value(request["line"].clone()).unwrap();
            kernel.line_curve_sync(start, end).map_err(|error| semio_s_spatial_kernel_semio_session::map_kernel_error(&error))
        }).collect::<Result<Vec<_>, _>>()).unwrap();
        let mut capture = session.capture();
        let inputs: Vec<Vec<u8>> = requests.iter().zip(&handles).map(|(request, handle)| {
            serde_json::to_vec(&serde_json::json!({
                "handle": handle.as_str(), "tolerance": fixture["tolerance"],
                "nodeHash": request["nodeHash"], "windowId": request["windowId"], "windowKindId": request["windowKindId"]
            })).unwrap()
        }).collect();
        let resources = TessellationResources::new();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 128, ..stock() };
        let first = OriginalJobFixtureCaller::admit(OperationId(8710), Generation(7), stock(), || Some(1000), 1500, 1_000_000);
        let second = OriginalJobFixtureCaller::admit(OperationId(8711), Generation(7), stock(), || Some(1000), 1500, 1_000_000);
        let mut callers = [first, second];
        let mut done = [false; 2];
        let mut resumed = [false; 2];
        let mut cancelled_active = false;
        assert_eq!(turn(&resources, &capture, &inputs[0], &mut callers[0], grant, false).retained_progress, item());
        let cancelled = case["cancel"].as_u64().map(|value| value as usize);
        if cancelled == Some(1) { callers[1].cancel().cancel_now(); }
        let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
        let parked = turn(&resources, &capture, &inputs[1], &mut callers[1], denied, true);
        assert_eq!(parked.retained_progress, Default::default());
        assert!(parked.refusal.is_none() && parked.payload.is_none());
        for _ in 0..20_000 {
            for i in 0..2 {
                if done[i] { continue; }
                if i == 0 && cancelled == Some(0) && !cancelled_active {
                    let state = resources.cursor.lock().unwrap();
                    if state.as_ref().is_some_and(|source| source.query_active) {
                        callers[0].cancel().cancel_now();
                        cancelled_active = true;
                    }
                }
                let result = turn(&resources, &capture, &inputs[i], &mut callers[i], grant, i == 1 && !done[0]);
                if i == 1 && !done[0] {
                    assert_eq!(result.retained_progress, Default::default());
                    assert!(result.payload.is_none());
                    if cancelled != Some(1) { assert!(result.refusal.is_none()); }
                }
                if let Some(failure) = result.refusal {
                    assert_eq!(cancelled, Some(i), "unexpected original refusal {failure:?}");
                    assert_eq!(failure.primary_value().unwrap().kind, ValueRefusalKind::Canceled);
                    done[i] = true;
                } else if let Some(payload) = result.payload {
                    assert_ne!(cancelled, Some(i));
                    for expected in [handles[i].as_str(), requests[i]["windowId"].as_str().unwrap(), requests[i]["windowKindId"].as_str().unwrap()] {
                        assert!(payload.windows(expected.len()).any(|bytes| bytes == expected.as_bytes()));
                    }
                    done[i] = true;
                } else if result.retained_progress != RetainedCloneProgress::default() {
                    resumed[i] = true;
                }
            }
            if done == [true;2] { break; }
        }
        if done != [true;2] {
            let state = resources.cursor.lock().unwrap();
            let c = state.as_ref().unwrap();
            panic!("unfinished calls {done:?}, cancel {cancelled:?}, decode {}, query {}, query_complete {}, closing {}, demand {:?}, wire {:?}", c.decoded, c.query_active, c.query_complete, c.closing, c.retirement_demands(grant.maximum_copy_bytes), c.wire.as_ref().map(|wire|wire.phase()));
        }
        assert!(resumed[0]);
        assert_eq!(resumed[1], cancelled != Some(1));
        assert_eq!(cancelled_active, cancelled == Some(0));
        assert!(resources.terminal_is_empty());
        capture.retire_cold();
        session.close();
        for caller in callers { caller.retire(stock()); }
    }
}

#[test]
fn original_browser_stock_tessellates_a_fillet_through_answer_retirement() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️curved-mesh.json")).unwrap();
    let session = Session::new();
    let sizes: [f64; 3] = serde_json::from_value(fixture["box"].clone()).unwrap();
    use semio_s_spatial_kernel_semio_session::{BoxFinish, SolidPrimitive, SolidPublication};
    let grant = RetainedCloneGrant { maximum_depth: fixture["maximumDepth"].as_u64().unwrap() as usize, ..stock() };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(8720), Generation(1), grant, || Some(1000), 1500, 50_000_000);
    let mut publish = |mut plan: SolidPublication| {
        let handle = plan.handle().to_owned();
        let (mut key, mut claim, mut staged) = (handle.clone(), handle.clone(), false);
        for _ in 0..65536 {
            let complete = caller.refreshed_turn(grant, |cx| {
                let (result, work) = cx.with_original_effect(cx.retained_grant(), |_, effect| {
                    if plan.topology_ready() {
                        session.step_solid_primitive(&mut plan, &mut key, &mut claim, &mut staged, effect)
                    } else {
                        session.step_solid_primitive_topology(&mut plan, effect).map(|receipt| (false, receipt))
                    }
                })?.unwrap();
                let (complete, receipt) = result?;
                cx.consume_work(work);
                cx.consume_retained(receipt)?;
                Ok(complete)
            }).unwrap();
            if complete { return handle; }
        }
        panic!("solid publication did not finish")
    };
    let cube = publish(session.plan_solid_primitive(SolidPrimitive::axis_box(sizes[0], sizes[1], sizes[2])).unwrap());
    let radius = fixture["radius"].as_f64().unwrap();
    let handle = publish(session.plan_box_finish(&cube, &[], BoxFinish::FilletAll(radius)).unwrap());
    let input = serde_json::to_vec(&serde_json::json!({"handle":handle,"tolerance":fixture["tolerance"],"nodeHash":7,"windowId":"preview","windowKindId":"preview"})).unwrap();
    let mut capture = session.capture();
    let resources = TessellationResources::new();
    let mut idle = 0;
    let mut batched = false;
    for _ in 0..5_000_000 {
        let step = turn(&resources, &capture, &input, &mut caller, grant, false);
        assert!(step.refusal.is_none(), "{:?}", step.refusal);
        batched |= step.retained_progress.copied_items > 1;
        if let Some(payload) = step.payload {
            assert!(batched, "a funded tessellation should advance multiple original steps per guest poll");
            let answer = pack::record::decode_value_record_body_exact(&payload, 1, &pack::PackLimits::default()).unwrap();
            let mesh = answer.get("mesh").unwrap();
            let positions = mesh.get("positions").unwrap().as_array().unwrap();
            let indices = mesh.get("indices").unwrap().as_array().unwrap();
            assert_eq!(positions.len() % 3, 0);
            let tolerance = fixture["tolerance"].as_f64().unwrap();
            for axis in 0..3 {
                let coordinates = positions.iter().skip(axis).step_by(3).map(|value| value.as_f64().unwrap());
                let (low, high) = coordinates.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(v), hi.max(v)));
                assert!(low.abs() <= tolerance && (high - sizes[axis]).abs() <= tolerance);
            }
            assert_eq!(indices.len() % 3, 0);
            assert!(indices.len() / 3 >= fixture["minimumTriangles"].as_u64().unwrap() as usize);
            assert!(indices.iter().all(|index| index.as_u64().unwrap() < (positions.len() / 3) as u64));
            assert!(resources.terminal_is_empty());
            capture.retire_cold();
            session.close();
            caller.retire(grant);
            return;
        }
        idle = if step.retained_progress == Default::default() { idle + 1 } else { 0 };
        if idle == 4096 {
            let slot = resources.cursor.lock().unwrap();
            let cursor = slot.as_ref().unwrap();
            panic!("fillet stopped: query={} query_complete={} wire={:?} completed={} mesh={} closing={} fault={} active={} query_units={} demand={:?}",cursor.query_active,cursor.query_complete,cursor.wire.as_ref().map(|w| w.phase()),cursor.completed.is_some(),cursor.mesh.is_some(),cursor.closing,cursor.fault.is_some(),cursor.active.is_some(),cursor.units,cursor.retirement_demands(grant.maximum_copy_bytes));
        }
    }
    panic!("fillet exceeded the bounded original-step fixture");
}
