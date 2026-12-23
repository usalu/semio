//! 📣️ Retained jobs publish their notices under the same allocation receipts as their geometry.

use neural_engine::{Atom,Dictionary,Value,OperatorJob,OperatorPlanCursor,OperatorPlanStep,OperatorPlanAdmission,Registry};
use semio_s_spatial_kernel_semio_session::{Session,SessionCapture};
use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation,StepContext,OriginalTurnFailure,close_original_effect_step};
use semio_framework_value::{RetainedCloneGrant as Grant,RetainedCloneProgress as Progress,RetainedCloneStep as Step,RetirementDemand,RetainedWorkPoll};
use semio_framework_value::retirement::controlled::ControlledRetirement;

include!("🧰️original-support.rs");

#[test]
fn retained_jobs_report_their_adjustments_within_their_receipts() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️retained-notices.json")).unwrap();
    let session = Session::new();
    let registry = neural_engine::ColdOwner::new(semio_s_plugin_flow_brep::module_registry(&session));
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(97175), Generation(1), stock(), || Some(1000), 1500, 32768);
    let (mut born, mut free) = (0, 0);
    for row in fixture["cases"].as_array().unwrap() {
        let operator = row["operator"].as_str().unwrap();
        let spline = operator == "brep.curve.interpolate";
        let input = if spline {
            polygon_fixture_input(&serde_json::json!({"points": fixture["points"]})).insert("degree", number(row["degree"].as_f64().unwrap()))
        } else {
            let size = Dictionary::new().insert("width", number(row["box"][0].as_f64().unwrap()))
                .insert("depth", number(row["box"][1].as_f64().unwrap())).insert("height", number(row["box"][2].as_f64().unwrap()));
            let solid = retained_boolean_result(&registry, "brep.prim3d.box", size, &mut caller, &mut born, &mut free);
            Dictionary::new().insert("geometry", solid.get("solid").unwrap().clone()).insert("radius", number(row["radius"].as_f64().unwrap()))
        };
        let result = run_live_query(&registry, operator, input, &mut caller, &mut born, &mut free);
        let notices = neural_engine::output_notices(&result);
        assert_eq!(notices.len(), 1, "{operator}");
        let notice = &notices[0].notice;
        let expected = &row["notice"];
        assert_eq!(notice.code.as_str(), expected["code"].as_str().unwrap(), "{operator}");
        assert_eq!(notice.text.en, expected["text"]["en"].as_str().unwrap(), "{operator}");
        assert_eq!(notice.text.de, expected["text"]["de"].as_str().unwrap(), "{operator}");
        let params: std::collections::BTreeMap<String, String> = notice.params.0.iter().map(|(name, value)| (name.to_string(), value.to_string())).collect();
        assert_eq!(serde_json::to_value(params).unwrap(), expected["params"], "{operator}");
        if !spline {
            let read = Dictionary::new().insert("geometry", result.get("solid").unwrap().clone());
            let volume = retained_boolean_result(&registry, "brep.measure.volume", read, &mut caller, &mut born, &mut free);
            let measured = semio_s_spatial_kernel_semio_session::read_channel_number(&volume, "volume").unwrap();
            assert!((measured - row["volume"].as_f64().unwrap()).abs() < 1e-10);
        }
    }
    caller.retire(stock());
}

fn law_input(row: &serde_json::Value, stock_solid: Option<&Value>) -> Dictionary {
    let start = match stock_solid {
        Some(solid) => Dictionary::new().insert("geometry", solid.clone()),
        None => Dictionary::new(),
    };
    row["inputs"].as_object().unwrap().iter().fold(start, |input, (name, value)| {
        let value = match value.as_array() {
            None => number(value.as_f64().unwrap()),
            Some(items) if items.first().is_some_and(serde_json::Value::is_number) => Value::Dictionary(semio_s_spatial_kernel_semio_session::point_dictionary(fixture_xyz(value))),
            Some(items) => Value::Dictionary(items.iter().enumerate().fold(Dictionary::with_schema("list"), |list, (index, point)| {
                list.insert(index.to_string(), Value::Dictionary(semio_s_spatial_kernel_semio_session::point_dictionary(fixture_xyz(point))))
            })),
        };
        input.insert(name.as_str(), value)
    })
}

fn law_notices(output: &Dictionary) -> std::collections::BTreeMap<String, (String, String, std::collections::BTreeMap<String, String>)> {
    neural_engine::output_notices(output).iter().map(|found| {
        let notice = &found.notice;
        let params = notice.params.0.iter().map(|(name, value)| (name.to_string(), value.to_string())).collect();
        (notice.code.as_str().to_string(), (notice.text.en.to_string(), notice.text.de.to_string(), params))
    }).collect()
}

fn law_solid(registry: &Registry, row: &serde_json::Value, caller: &mut OriginalJobFixtureCaller, born: &mut usize, free: &mut usize) -> Option<Value> {
    if let Some(size) = row["box"].as_array() {
        let input = Dictionary::new().insert("width", number(size[0].as_f64().unwrap()))
            .insert("depth", number(size[1].as_f64().unwrap())).insert("height", number(size[2].as_f64().unwrap()));
        return Some(retained_boolean_result(registry, "brep.prim3d.box", input, caller, born, free).get("solid").unwrap().clone());
    }
    row["cylinder"].as_array().map(|size| {
        let input = Dictionary::new().insert("radius", number(size[0].as_f64().unwrap())).insert("height", number(size[1].as_f64().unwrap()));
        retained_boolean_result(registry, "brep.prim3d.cylinder", input, caller, born, free).get("solid").unwrap().clone()
    })
}

fn law_selection(session: &Session, row: &serde_json::Value, solid: Option<&Value>) -> Option<(&'static str, Value)> {
    let select = row.get("select")?;
    let port = if select["port"] == "edges" { "edges" } else { "faces" };
    let holder = Dictionary::new().insert("geometry", solid.unwrap().clone());
    let handles = session.with_kernel(|kernel| {
        let shape = semio_s_spatial_kernel_semio_session::read_geometry(&holder, "geometry")?;
        let topology = kernel.deconstruct_sync(&shape).map_err(|error| semio_s_spatial_kernel_semio_session::map_kernel_error(&error))?;
        Ok(if port == "edges" { topology.edges } else { topology.faces })
    }).unwrap();
    let list = select["indices"].as_array().unwrap().iter().enumerate().fold(Dictionary::with_schema("list"), |list, (at, index)| {
        let handle = handles[index.as_u64().unwrap() as usize].as_str().to_string();
        list.insert(at.to_string(), Value::Dictionary(Dictionary::with_schema("geometry").insert("handle", Value::Atom(Atom::String(handle)))))
    });
    Some((port, Value::Dictionary(list)))
}

fn law_measure(registry: &Registry, output: &Dictionary, channel: &str) -> f64 {
    let (operator, measure) = match channel {
        "solid" => ("brep.measure.volume", "volume"),
        "face" => ("brep.measure.area", "area"),
        _ => ("brep.measure.length", "length"),
    };
    let read = Dictionary::new().insert("geometry", output.get(channel).unwrap().clone());
    let measured = registry.dispatch_cold(operator, read).unwrap();
    semio_s_spatial_kernel_semio_session::read_channel_number(&measured, measure).unwrap()
}

#[test]
fn the_direct_and_the_retained_path_give_the_same_result_and_notices() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️one-step-law.json")).unwrap();
    let session = Session::new();
    let registry = neural_engine::ColdOwner::new(semio_s_plugin_flow_brep::module_registry(&session));
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(97176), Generation(1), stock(), || Some(1000), 1500, 32768);
    let (mut born, mut free) = (0, 0);
    let mut differences = Vec::new();
    for row in fixture["cases"].as_array().unwrap() {
        let (name, operator, channel) = (row["name"].as_str().unwrap(), row["operator"].as_str().unwrap(), row["output"].as_str().unwrap());
        let solid = law_solid(&registry, row, &mut caller, &mut born, &mut free);
        let selection = law_selection(&session, row, solid.as_ref());
        let input = || match &selection {
            Some((port, list)) => law_input(row, solid.as_ref()).insert(*port, list.clone()),
            None => law_input(row, solid.as_ref()),
        };
        let direct = registry.dispatch_cold(operator, input()).unwrap();
        let retained = run_live_query(&registry, operator, input(), &mut caller, &mut born, &mut free);
        if let Some(codes) = row.get("codes") {
            assert_eq!(serde_json::to_value(law_notices(&retained).into_keys().collect::<Vec<_>>()).unwrap(), *codes, "{name}");
        }
        if law_notices(&direct) != law_notices(&retained) {
            differences.push(format!("{name}: notices {:?} against {:?}", law_notices(&direct), law_notices(&retained)));
        }
        if let Some(kind) = row.get("kind") {
            for output in [&*direct, &*retained] {
                assert_eq!(output.get(channel).and_then(Value::as_dictionary).and_then(|shape| shape.get("kind")).and_then(Value::as_atom), Some(&Atom::String(kind.as_str().unwrap().to_string())), "{name}");
            }
        }
        let (one, other) = (law_measure(&registry, &direct, channel), law_measure(&registry, &retained, channel));
        if (one - other).abs() > 1e-6 {
            differences.push(format!("{name}: measure {one} against {other}"));
        }
        if let Some(expected) = row.get("notices") {
            let found: std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>> = law_notices(&direct).into_iter().map(|(code, (_, _, params))| (code, params)).collect();
            assert_eq!(serde_json::to_value(found).unwrap(), *expected, "{name}");
            assert!((one - row["length"].as_f64().unwrap()).abs() < 1e-4, "{name}: {one}");
        }
    }
    caller.retire(stock());
    assert!(differences.is_empty(), "{differences:#?}");
}

fn granted_turn(job: &mut Box<dyn OperatorJob>, grant: Grant, caller: &mut OriginalJobFixtureCaller, born: &mut usize, free: &mut usize) -> neural_engine::OperatorJobStep {
    let mut turned = None;
    let (_, allocated, released) = observe(|| caller.turn(grant, |cx| {
        let work = job.next_step_work_demand(cx.retained_grant().maximum_copy_bytes)?;
        cx.with_original_work_loan(work, 1500, |cx| {
            let (step, receipt) = job.step(cx).unwrap();
            assert!(receipt.fits(grant));
            turned = Some(step);
            Ok(())
        })
    }).unwrap());
    let progress = caller.receipt();
    assert!(progress.fits(grant));
    assert_eq!((allocated, released), (progress.retained_capacity_bytes, progress.released_bytes));
    *born += allocated;
    *free += released;
    turned.unwrap()
}

#[test]
fn a_kernel_job_advances_under_a_mebibyte_and_a_cancel_releases_what_its_receipts_state() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️cancel-mid-kernel.json")).unwrap();
    let bytes = |axis: &str| fixture["grant"][axis].as_u64().unwrap() as usize;
    let grant = Grant { maximum_items: 1, maximum_copy_bytes: bytes("copyBytes"), maximum_capacity_bytes: bytes("capacityBytes"), maximum_release_bytes: bytes("releaseBytes"), maximum_depth: 128 };
    for stop in fixture["cancelAt"].as_array().unwrap().iter().map(|phase| Some(phase.as_str().unwrap())).chain([None]) {
        let session = Session::new();
        let registry = neural_engine::ColdOwner::new(semio_s_plugin_flow_brep::module_registry(&session));
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(97177), Generation(1), stock(), || Some(1000), 1500, 32768);
        let (mut born, mut free) = (0, 0);
        for size in fixture["others"].as_array().unwrap() {
            law_solid(&registry, &serde_json::json!({ "box": size }), &mut caller, &mut born, &mut free).unwrap();
        }
        let solid = law_solid(&registry, &fixture, &mut caller, &mut born, &mut free).unwrap();
        let before = session.with_kernel_read(|kernel| Ok(kernel.live_handles())).unwrap();
        let mut job = Some(admit_live_job(&registry, "brep.solid.fillet", law_input(&fixture, Some(&solid))));
        let mut output = None;
        let mut reached = false;
        for _ in 0..10000 {
            if let neural_engine::OperatorJobStep::Done(value) = granted_turn(job.as_mut().unwrap(), grant, &mut caller, &mut born, &mut free) {
                output = Some(neural_engine::ColdOwner::new(value));
                break;
            }
            if stop == Some(job.as_ref().unwrap().progress().phase) {
                reached = true;
                break;
            }
        }
        if stop.is_some() {
            assert!(reached, "{stop:?}");
            job.as_mut().unwrap().cancel();
            assert!(matches!(granted_turn(job.as_mut().unwrap(), stock(), &mut caller, &mut born, &mut free), neural_engine::OperatorJobStep::Cancelled(_)));
        }
        close_live_job(&mut job, &mut caller, &mut born, &mut free);
        let after = session.with_kernel_read(|kernel| Ok(kernel.live_handles())).unwrap();
        match stop {
            Some(_) => assert_eq!(after, before, "{stop:?}"),
            None => {
                let direct = registry.dispatch_cold("brep.solid.fillet", law_input(&fixture, Some(&solid))).unwrap();
                let retained = output.expect("a mebibyte grant completes a small kernel job");
                assert_eq!(law_notices(&direct), law_notices(&retained));
                assert!((law_measure(&registry, &direct, "solid") - law_measure(&registry, &retained, "solid")).abs() < 1e-6);
            }
        }
        caller.retire(stock());
    }
}

#[test]
fn three_radii_at_every_box_corner_are_the_same_on_the_direct_and_the_retained_path() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️corner-radii.json")).unwrap();
    let session = Session::new();
    let registry = neural_engine::ColdOwner::new(semio_s_plugin_flow_brep::module_registry(&session));
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(97178), Generation(1), stock(), || Some(1000), 1500, 32768);
    let (mut born, mut free) = (0, 0);
    let size = [0, 1, 2].map(|axis| fixture["box"][axis].as_f64().unwrap());
    let listed = |items: Vec<Value>| Value::Dictionary(items.into_iter().enumerate().fold(Dictionary::with_schema("list"), |list, (at, item)| list.insert(at.to_string(), item)));
    for row in fixture["rows"].as_array().unwrap() {
        for index in 0..8usize {
            let corner = [0, 1, 2].map(|axis| if index >> axis & 1 == 1 { size[axis] } else { 0.0 });
            let case = format!("{} at {corner:?}", row["id"]);
            let solid = law_solid(&registry, &serde_json::json!({ "box": size }), &mut caller, &mut born, &mut free).unwrap();
            let holder = Dictionary::new().insert("geometry", solid.clone());
            let edges = session.with_kernel(|kernel| {
                let shape = semio_s_spatial_kernel_semio_session::read_geometry(&holder, "geometry")?;
                let topology = kernel.deconstruct_sync(&shape).map_err(|error| semio_s_spatial_kernel_semio_session::map_kernel_error(&error))?;
                let mut found = [None, None, None];
                for handle in topology.edges {
                    let bounds = kernel.bounds_sync(&handle).map_err(|error| semio_s_spatial_kernel_semio_session::map_kernel_error(&error))?;
                    let axis = (0..3).find(|&i| bounds.max[i] - bounds.min[i] > 1e-3).unwrap();
                    if (0..3).all(|i| i == axis || (bounds.min[i] - corner[i]).abs() < 1e-3) {
                        found[axis] = Some(handle.as_str().to_string());
                    }
                }
                Ok(found.map(Option::unwrap))
            }).unwrap();
            let input = || {
                let edges = edges.iter().map(|handle| Value::Dictionary(Dictionary::with_schema("geometry").insert("handle", Value::Atom(Atom::String(handle.clone()))))).collect();
                let radii = row["radii"].as_array().unwrap().iter().map(|radius| number(radius.as_f64().unwrap())).collect();
                Dictionary::new().insert("geometry", solid.clone()).insert("radius", number(1.0)).insert("edges", listed(edges)).insert("radii", listed(radii))
            };
            let direct = registry.dispatch_cold("brep.solid.filletEdges", input()).unwrap();
            let retained = run_live_query(&registry, "brep.solid.filletEdges", input(), &mut caller, &mut born, &mut free);
            assert_eq!(law_notices(&direct), law_notices(&retained), "{case}");
            assert_eq!(serde_json::to_value(law_notices(&retained).into_keys().collect::<Vec<_>>()).unwrap(), row["notices"], "{case}");
            let (one, other) = (law_measure(&registry, &direct, "solid"), law_measure(&registry, &retained, "solid"));
            assert!((one - other).abs() < 1e-6, "{case}: {one} against {other}");
            let expected = row["volume"].as_f64().unwrap();
            assert!((one - expected).abs() < row["tolerance"].as_f64().unwrap() * expected, "{case}: {one} vs {expected}");
        }
    }
    caller.retire(stock());
}
