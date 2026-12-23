//! 🪜️ The patterns on a source no certified planner takes: one instance per turn, cancellable between instances, every
//! allocation receipted, and the retained answer the direct operator's. Volumes come from `stepped-patterns.test.ts`.

use neural_engine::{Atom,Dictionary,Value,EvalError,OperatorJob,OperatorJobStep,OperatorPlanCursor,OperatorPlanStep,OperatorPlanAdmission,OperatorWorkFailure,Registry};
use semio_s_spatial_kernel_semio_session::{Session,SessionCapture};
use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation,StepContext,OriginalTurnFailure,close_original_effect_step};
use semio_framework_value::{RetainedCloneGrant as Grant,RetainedCloneProgress as Progress,RetainedCloneStep as Step,RetirementDemand,RetainedWorkPoll};
use semio_framework_value::retirement::controlled::ControlledRetirement;

include!("🧰️original-support.rs");

fn value(spec: &serde_json::Value) -> Value {
    if let Some(amount) = spec.as_f64() {
        return number(amount);
    }
    let point: [f64; 3] = std::array::from_fn(|axis| spec[axis].as_f64().unwrap());
    Value::Dictionary(semio_s_spatial_kernel_semio_session::point_dictionary(point))
}

fn first_value(output: &Dictionary) -> Value {
    (0..output.len()).filter_map(|rank| output.entry_at_rank(rank)).find(|(_, value)| value.as_dictionary().is_some_and(|value| value.schema().is_some())).map(|(_, value)| value.clone()).expect("an operator publishes a value")
}

fn made(registry: &Registry, operator: &str, input: Dictionary) -> Value {
    first_value(&registry.dispatch_cold(operator, input).unwrap_or_else(|error| panic!("{operator}: {error}")))
}

fn notched(registry: &Registry, source: &serde_json::Value) -> Value {
    let [width, depth, height]: [f64; 3] = std::array::from_fn(|axis| source["box"][axis].as_f64().unwrap());
    let body = made(registry, "brep.prim3d.box", Dictionary::new().insert("width", number(width)).insert("depth", number(depth)).insert("height", number(height)));
    let tool = made(registry, "brep.prim3d.cylinder", Dictionary::new().insert("radius", number(source["radius"].as_f64().unwrap())).insert("height", number(height)));
    made(registry, "brep.bool.cut", Dictionary::new().insert("a", body).insert("b", tool))
}

fn volume(registry: &Registry, geometry: Value) -> f64 {
    let output = registry.dispatch_cold("brep.measure.volume", Dictionary::new().insert("geometry", geometry)).unwrap();
    semio_s_spatial_kernel_semio_session::read_channel_number(&output, "volume").unwrap()
}

fn input(geometry: &Value, row: &serde_json::Value) -> Dictionary {
    row["inputs"].as_object().unwrap().iter().fold(Dictionary::new().insert("geometry", geometry.clone()), |input, (name, spec)| input.insert(name.as_str(), value(spec)))
}

struct Run {
    output: Option<neural_engine::ColdOwner<Dictionary>>,
    steps: std::collections::BTreeSet<usize>,
}

fn run_retained(registry: &Registry, operator: &str, input: Dictionary, cancel_after: Option<usize>, caller: &mut OriginalJobFixtureCaller, born: &mut usize, free: &mut usize) -> Run {
    let mut input = Some(input);
    let mut plan = OperatorPlanCursor::new();
    let mut job = Some((0..10000).find_map(|_| match registry.dispatch_job(operator, &mut input, &mut plan, stock()).unwrap() {
        OperatorPlanStep::Working => None,
        OperatorPlanStep::Admitted(OperatorPlanAdmission::Job(job)) => Some(job),
        _ => panic!("{operator} must have a retained route"),
    }).unwrap_or_else(|| panic!("{operator} never admitted")));
    let mut run_state = Run { output: None, steps: Default::default() };
    let mut ended = false;
    for _ in 0..200000 {
        caller.turn(stock(), |cx| cx.with_original_retirement(|cx| cx.with_original_work_loan(1, 1500, |cx| {
            let job = job.as_mut().unwrap();
            if cancel_after.is_some_and(|after| run_state.steps.len() >= after) {
                job.cancel();
            }
            match job.step(cx) {
                Ok((OperatorJobStep::Done(output), _)) => {
                    run_state.output = Some(neural_engine::ColdOwner::new(output));
                    ended = true;
                }
                Ok((OperatorJobStep::Cancelled(_), _)) => ended = true,
                Ok((OperatorJobStep::Working(progress), _)) => {
                    if progress.phase == "brep-compute" {
                        assert!(progress.units_done < progress.units_total, "{operator}: {progress:?}");
                        run_state.steps.insert(progress.units_done);
                    }
                }
                Ok(_) => {}
                Err(failure) => panic!("{operator}: {failure:?}"),
            }
            Ok(())
        }))).unwrap();
        if ended { break; }
    }
    close_live_job(&mut job, caller, born, free);
    assert!(ended, "{operator} never ended");
    run_state
}

#[test]
fn patterns_step_once_per_instance_cancel_between_instances_and_answer_as_direct() {
    let table: serde_json::Value = serde_json::from_str(include_str!("🔣️stepped-patterns.json")).unwrap();
    let session = Session::new();
    let registry = neural_engine::ColdOwner::new(semio_s_plugin_flow_brep::module_registry(&session));
    let source = notched(&registry, &table["source"]);
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(18001), Generation(1), stock(), || Some(1000), 1500, 32768);
    let (mut born, mut free) = (0, 0);
    for row in table["cases"].as_array().unwrap() {
        let (name, operator) = (row["name"].as_str().unwrap(), row["operator"].as_str().unwrap());
        let instances = row["instances"].as_u64().unwrap() as usize;
        let expected = row["volume"].as_f64().unwrap();
        let cancel_after = table["cancelAfter"].as_u64().unwrap() as usize;
        if instances > cancel_after + 1 {
            let cancelled = run_retained(&registry, operator, input(&source, row), Some(cancel_after), &mut caller, &mut born, &mut free);
            assert!(cancelled.output.is_none(), "{name}: a cancelled pattern publishes nothing");
        }
        let retained = run_retained(&registry, operator, input(&source, row), None, &mut caller, &mut born, &mut free);
        assert!(retained.steps.len() + 1 >= instances, "{name}: {} steps for {instances} instances", retained.steps.len());
        let direct = made(&registry, operator, input(&source, row));
        let retained = first_value(&retained.output.unwrap_or_else(|| panic!("{name}: no output")));
        let kind = |value: &Value| format!("{:?}", value.as_dictionary().and_then(|value| value.get("kind")));
        assert_eq!(kind(&retained), kind(&direct), "{name}");
        let (retained, direct) = (volume(&registry, retained), volume(&registry, direct));
        assert_eq!(retained, direct, "{name}");
        assert!((retained - expected).abs() < 1e-3 * expected, "{name}: {retained} != {expected}");
    }
    caller.retire(stock());
}
