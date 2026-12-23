//! 🛟️ The direct-route rule over the Brep catalogue: nothing is immediate, and an input a certified planner cannot express
//! ends on the retained path as the operator's own computation does, its refusal included. One table per family.

use neural_engine::{Atom,Dictionary,Value,EvalError,OperatorJob,OperatorJobStep,OperatorPlanCursor,OperatorPlanStep,OperatorPlanAdmission,OperatorWorkFailure,Registry};
use semio_s_spatial_kernel_semio_session::{Session,SessionCapture};
use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation,StepContext,OriginalTurnFailure,close_original_effect_step};
use semio_framework_value::{RetainedCloneGrant as Grant,RetainedCloneProgress as Progress,RetainedCloneStep as Step,RetirementDemand,RetainedWorkPoll};
use semio_framework_value::retirement::controlled::ControlledRetirement;

include!("🧰️original-support.rs");

fn listed(items: Vec<Value>) -> Value {
    Value::Dictionary(items.into_iter().enumerate().fold(Dictionary::with_schema("list"), |list, (index, item)| list.insert(index.to_string(), item)))
}

fn xyz(value: [f64; 3]) -> Value {
    Value::Dictionary(semio_s_spatial_kernel_semio_session::point_dictionary(value))
}

fn first_value(output: &Dictionary) -> Value {
    (0..output.len()).filter_map(|rank| output.entry_at_rank(rank)).find(|(_, value)| value.as_dictionary().is_some_and(|value| value.schema().is_some())).map(|(_, value)| value.clone()).expect("an operator publishes a value")
}

struct World<'a> {
    session: &'a Session,
    registry: &'a Registry,
    shapes: std::collections::BTreeMap<String, Value>,
}

impl World<'_> {
    fn topology(&self, name: &str, faces: bool, at: Option<&Vec<serde_json::Value>>) -> Value {
        let holder = Dictionary::new().insert("geometry", self.shapes[name].clone());
        let handles = self.session.with_kernel(|kernel| {
            let shape = semio_s_spatial_kernel_semio_session::read_geometry(&holder, "geometry")?;
            let topology = kernel.deconstruct_sync(&shape).map_err(|error| semio_s_spatial_kernel_semio_session::map_kernel_error(&error))?;
            Ok(if faces { topology.faces } else { topology.edges })
        }).unwrap();
        let picked: Vec<usize> = at.map_or_else(|| (0..handles.len()).collect(), |at| at.iter().map(|index| index.as_u64().unwrap() as usize).collect());
        listed(picked.into_iter().map(|index| Value::Dictionary(Dictionary::with_schema("geometry").insert("handle", Value::Atom(Atom::String(handles[index].as_str().to_string()))))).collect())
    }

    fn value(&self, spec: &serde_json::Value) -> Value {
        if let Some(amount) = spec.as_f64() {
            return number(amount);
        }
        if let Some(point) = spec.as_array() {
            return xyz(std::array::from_fn(|axis| point[axis].as_f64().unwrap()));
        }
        if let Some(name) = spec["shape"].as_str() {
            return self.shapes[name].clone();
        }
        if let Some(name) = spec["faces"].as_str() {
            return self.topology(name, true, spec["at"].as_array());
        }
        if let Some(name) = spec["edges"].as_str() {
            return self.topology(name, false, spec["at"].as_array());
        }
        if let Some(count) = spec["wavy"].as_u64() {
            let radius = spec["radius"].as_f64().unwrap();
            return listed((0..count).map(|index| {
                let angle = index as f64 / count as f64 * std::f64::consts::TAU;
                let reach = radius * (1.0 + 0.2 * (3.0 * angle).sin());
                xyz([reach * angle.cos(), reach * angle.sin(), 0.0])
            }).collect());
        }
        if let Some(items) = spec["list"].as_array() {
            return listed(items.iter().map(|item| self.value(item)).collect());
        }
        let source = &spec["output"];
        first_value(&self.registry.dispatch_cold(source["operator"].as_str().unwrap(), self.input(&source["inputs"])).unwrap())
    }

    fn input(&self, inputs: &serde_json::Value) -> Dictionary {
        inputs.as_object().unwrap().iter().fold(Dictionary::new(), |input, (name, spec)| input.insert(name.as_str(), self.value(spec)))
    }

    /// 📏️ A value without its content-addressed handles: geometry by kind and measure, so equal shapes compare equal.
    fn canonical(&self, value: &Value) -> String {
        let Some(dictionary) = value.as_dictionary() else { return format!("{value:?}") };
        if dictionary.schema() == Some("geometry") {
            let kind = format!("{:?}", dictionary.get("kind"));
            let measured = [("brep.measure.volume", "volume"), ("brep.measure.area", "area"), ("brep.measure.length", "length")].into_iter().find_map(|(operator, channel)| {
                let output = self.registry.dispatch_cold(operator, Dictionary::new().insert("geometry", value.clone())).ok()?;
                semio_s_spatial_kernel_semio_session::read_channel_number(&output, channel).ok()
            });
            return format!("{kind} {:?}", measured.map(|measured| (measured * 1e6).round()));
        }
        (0..dictionary.len()).filter_map(|rank| dictionary.entry_at_rank(rank)).map(|(name, value)| format!("{name}={};", self.canonical(value))).collect()
    }
}

fn routed(registry: &Registry, operator: &str, input: Dictionary, caller: &mut OriginalJobFixtureCaller, born: &mut usize, free: &mut usize) -> Result<neural_engine::ColdOwner<Dictionary>, String> {
    let mut input = Some(input);
    let mut plan = OperatorPlanCursor::new();
    let mut job = Some((0..10000).find_map(|_| match registry.dispatch_job(operator, &mut input, &mut plan, stock()).unwrap() {
        OperatorPlanStep::Working => None,
        OperatorPlanStep::Admitted(OperatorPlanAdmission::Job(job)) => Some(job),
        _ => panic!("{operator} must have a retained route"),
    }).unwrap_or_else(|| panic!("{operator} never admitted")));
    let mut ended = None;
    let mut reached = 0;
    for _ in 0..200000 {
        caller.turn(stock(), |cx| cx.with_original_retirement(|cx| cx.with_original_work_loan(1, 1500, |cx| {
            match job.as_mut().unwrap().step(cx) {
                Ok((OperatorJobStep::Done(output), _)) => ended = Some(Ok(output)),
                Ok((OperatorJobStep::Working(progress), _)) => {
                    assert!(progress.units_done >= reached, "{operator}: progress went back from {reached} to {}", progress.units_done);
                    reached = progress.units_done;
                }
                Ok(_) => {}
                Err(OperatorWorkFailure::Evaluation { primary, .. }) => ended = Some(Err(primary.to_string())),
                Err(failure) => ended = Some(Err(format!("{failure:?}"))),
            }
            Ok(())
        }))).unwrap();
        if ended.is_some() { break; }
    }
    close_live_job(&mut job, caller, born, free);
    ended.unwrap_or_else(|| panic!("{operator} never ended")).map(neural_engine::ColdOwner::new)
}

/// ✋️ Runs one retained job, cancelling after `cancel_after` working turns, closes it and tells whether it published.
fn cancelled_after(registry: &Registry, operator: &str, input: Dictionary, caller: &mut OriginalJobFixtureCaller, cancel_after: usize) -> bool {
    let mut input = Some(input);
    let mut plan = OperatorPlanCursor::new();
    let mut job = Some((0..10000).find_map(|_| match registry.dispatch_job(operator, &mut input, &mut plan, stock()).unwrap() {
        OperatorPlanStep::Working => None,
        OperatorPlanStep::Admitted(OperatorPlanAdmission::Job(job)) => Some(job),
        _ => panic!("{operator} must have a retained route"),
    }).unwrap_or_else(|| panic!("{operator} never admitted")));
    let (mut working, mut published, mut ended) = (0, None, false);
    for _ in 0..200000 {
        if working == cancel_after {
            job.as_mut().unwrap().cancel();
        }
        caller.turn(stock(), |cx| cx.with_original_retirement(|cx| cx.with_original_work_loan(1, 1500, |cx| {
            match job.as_mut().unwrap().step(cx) {
                Ok((OperatorJobStep::Done(output), _)) => (published, ended) = (Some(neural_engine::ColdOwner::new(output)), true),
                Ok((OperatorJobStep::Working(_), _)) => working += 1,
                Ok((OperatorJobStep::Cancelled(_), _)) => ended = true,
                Err(failure) => panic!("{operator}: {failure:?}"),
                Ok(_) => {}
            }
            Ok(())
        }))).unwrap();
        if ended {
            break;
        }
    }
    assert!(ended, "{operator} never ended");
    let (mut born, mut free) = (0, 0);
    close_live_job(&mut job, caller, &mut born, &mut free);
    published.is_some()
}

/// ♻️ Cancelling at every turn of a whole call leaves the live handles of the session as they were before it.
#[test]
fn a_discarded_whole_call_releases_the_handles_it_created() {
    let _direct = semio_s_plugin_flow_brep::direct_routes_only();
    let session = Session::new();
    let registry = neural_engine::ColdOwner::new(semio_s_plugin_flow_brep::module_registry(&session));
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(97217), Generation(1), stock(), || Some(1000), 1500, 32768);
    let live = || session.with_kernel(|kernel| Ok(kernel.live_handles())).unwrap();
    let sides = || Dictionary::new().insert("width", number(2.0)).insert("depth", number(3.0)).insert("height", number(4.0));
    let before = live();
    let discarded = (0..64)
        .find(|&cancel_after| {
            let published = cancelled_after(&registry, "brep.prim3d.box", sides(), &mut caller, cancel_after);
            if !published {
                assert_eq!(live(), before, "cancel after {cancel_after} turns left handles behind");
            }
            published
        })
        .expect("the call publishes when it is not cancelled");
    assert!(discarded > 1, "no turn lies between the call and its answer");
    assert!(live().len() > before.len());
    caller.retire(stock());
}

/// 🧺️ A call with several answers is told exactly what it created: no operand, no element of an operand and nothing
/// another thread created meanwhile. Giving those back leaves everything someone else holds.
#[test]
fn a_call_with_several_answers_is_told_only_what_it_created() {
    let session = Session::new();
    let operand = session.with_kernel(|kernel| Ok(kernel.box_prim_sync(1.0, 1.0, 1.0).unwrap())).unwrap();
    let live = || session.with_kernel_read(|kernel| Ok(kernel.live_handles())).unwrap();
    let copy = || session.with_kernel(|kernel| Ok(kernel.copy_shape_sync(&operand).unwrap().as_str().to_string())).unwrap();
    let ((first, faces, foreign, second), held) = semio_s_spatial_kernel_semio_session::recording_created(|| {
        let first = copy();
        let faces = session.with_kernel(|kernel| Ok(kernel.deconstruct_sync(&operand).unwrap().faces)).unwrap();
        let foreign = std::thread::scope(|scope| scope.spawn(copy).join().unwrap());
        (first, faces, foreign, copy())
    });
    assert_eq!(held.iter().collect::<std::collections::BTreeSet<_>>(), [&first, &second].into_iter().collect());
    for handle in &held {
        session.dispose_geometry(handle).unwrap();
    }
    let left = live();
    assert!(left.contains(operand.as_str()) && left.contains(&foreign) && faces.iter().all(|face| left.contains(face.as_str())));
    assert!(!left.contains(&first) && !left.contains(&second));
}

/// 🧠️ An answer whose publication is refused memory is thrown away with every handle the call created.
#[test]
fn an_answer_refused_memory_gives_back_everything_it_created() {
    let _direct = semio_s_plugin_flow_brep::direct_routes_only();
    let session = Session::new();
    let registry = neural_engine::ColdOwner::new(semio_s_plugin_flow_brep::module_registry(&session));
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(97218), Generation(1), stock(), || Some(1000), 1500, 32768);
    let live = || session.with_kernel_read(|kernel| Ok(kernel.live_handles())).unwrap();
    let sides = Dictionary::new().insert("width", number(2.0)).insert("depth", number(3.0)).insert("height", number(4.0));
    let before = live();
    let mut input = Some(sides);
    let mut plan = OperatorPlanCursor::new();
    let mut job = Some((0..10000).find_map(|_| match registry.dispatch_job("brep.prim3d.box", &mut input, &mut plan, stock()).unwrap() {
        OperatorPlanStep::Working => None,
        OperatorPlanStep::Admitted(OperatorPlanAdmission::Job(job)) => Some(job),
        _ => panic!("the box must have a retained route"),
    }).expect("the box is admitted"));
    let mut turn = |job: &mut Box<dyn OperatorJob>, grant: Grant| {
        let mut done = false;
        caller.turn(grant, |cx| cx.with_original_retirement(|cx| cx.with_original_work_loan(1, 1500, |cx| {
            done = match job.step(cx) {
                Ok((OperatorJobStep::Done(output), _)) => {
                    drop(neural_engine::ColdOwner::new(output));
                    true
                }
                _ => false,
            };
            Ok(())
        }))).unwrap();
        done
    };
    for _ in 0..200000 {
        if live() != before {
            break;
        }
        assert!(!turn(job.as_mut().unwrap(), stock()), "the answer was published before its handles could be seen");
    }
    assert!(live() != before, "the call never ran");
    assert!(!turn(job.as_mut().unwrap(), Grant { maximum_capacity_bytes: 0, maximum_items: 0, ..stock() }));
    job.as_mut().unwrap().cancel();
    let (mut born, mut free) = (0, 0);
    close_live_job(&mut job, &mut caller, &mut born, &mut free);
    assert_eq!(live(), before);
    caller.retire(stock());
}

fn stock_file() -> serde_json::Value {
    serde_json::from_str(include_str!("🔣️route-stock.json")).unwrap()
}

fn world<'a>(session: &'a Session, registry: &'a Registry) -> World<'a> {
    let mut world = World { session, registry, shapes: Default::default() };
    for row in stock_file()["stock"].as_array().unwrap() {
        let output = registry.dispatch_cold(row["operator"].as_str().unwrap(), world.input(&row["inputs"])).unwrap_or_else(|error| panic!("{}: {error}", row["name"]));
        world.shapes.insert(row["name"].as_str().unwrap().to_string(), first_value(&output));
    }
    world
}

fn follow(table: &str, operation: u64) {
    let session = Session::new();
    let registry = neural_engine::ColdOwner::new(semio_s_plugin_flow_brep::module_registry(&session));
    let world = world(&session, &registry);
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(operation), Generation(1), stock(), || Some(1000), 1500, 32768);
    let (mut born, mut free) = (0, 0);
    let mut differences = Vec::new();
    let table: serde_json::Value = serde_json::from_str(table).unwrap();
    let refusal = stock_file()["refusal"].clone();
    for row in table["cases"].as_array().unwrap().iter().chain([&refusal]) {
        let operator = row["operator"].as_str().unwrap();
        assert_eq!(semio_s_plugin_flow_brep::direct_route_is_stepped(row["key"].as_str().unwrap()), row["stepped"].as_bool().unwrap_or(false), "{operator}");
        let direct = registry.dispatch_cold(operator, world.input(&row["inputs"])).map_err(|error: EvalError| error.to_string());
        let retained = routed(&registry, operator, world.input(&row["inputs"]), &mut caller, &mut born, &mut free);
        let shown = |result: &Result<neural_engine::ColdOwner<Dictionary>, String>| match result {
            Ok(output) => Ok(world.canonical(&Value::Dictionary((**output).clone()))),
            Err(refusal) => Err(refusal.clone()),
        };
        if shown(&direct) != shown(&retained) {
            differences.push(format!("{operator}: direct {:?}, retained {:?}", shown(&direct), shown(&retained)));
        }
    }
    caller.retire(stock());
    assert!(differences.is_empty(), "{differences:#?}");
}

#[test]
fn no_operator_of_the_catalogue_is_immediate() {
    let session = Session::new();
    let registry = neural_engine::ColdOwner::new(semio_s_plugin_flow_brep::module_registry(&session));
    assert_eq!(neural_engine::immediate_operators(&registry), Vec::<String>::new());
}

#[test]
fn transforms_follow_the_direct_path() {
    follow(include_str!("🔣️route-transforms.json"), 97210);
}

#[test]
fn sweeps_follow_the_direct_path() {
    follow(include_str!("🔣️route-sweeps.json"), 97211);
}

#[test]
fn features_follow_the_direct_path() {
    follow(include_str!("🔣️route-features.json"), 97212);
}

#[test]
fn measures_follow_the_direct_path() {
    follow(include_str!("🔣️route-measures.json"), 97213);
}

#[test]
fn exchange_follows_the_direct_path() {
    follow(include_str!("🔣️route-exchange.json"), 97214);
}

#[test]
fn curves_and_surfaces_follow_the_direct_path() {
    follow(include_str!("🔣️route-curves.json"), 97215);
}

static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static STAGED_CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

struct Counted;

impl neural_engine::Operator for Counted {
    fn evaluate(&self, _: &Dictionary) -> Result<Dictionary, EvalError> {
        CALLS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(Dictionary::new())
    }
    fn step_plan(&self, input: Dictionary, grant: Grant) -> Result<(OperatorPlanAdmission, Progress), (EvalError, Dictionary)> {
        neural_engine::admit_direct(Box::new(Counted), input, grant)
    }
    fn next_plan_copy_byte_demand(&self, _: &Dictionary) -> Result<usize, semio_framework_value::ValueError> { Ok(0) }
    fn next_plan_capacity_byte_demand(&self, _: &Dictionary, _: usize) -> Result<usize, semio_framework_value::ValueError> { Ok(neural_engine::direct_route_bytes(0)) }
    fn next_plan_release_byte_demand(&self, _: &Dictionary) -> Result<usize, semio_framework_value::ValueError> { Ok(0) }
    fn next_plan_depth_demand(&self, _: &Dictionary) -> Result<usize, semio_framework_value::ValueError> { Ok(1) }
}

/// ☎️ Steps until the announcement, then through the call, then cancels: the call ran once and its result is never published.
fn announced_then_cancelled(operator: Box<dyn neural_engine::Operator>, calls: &std::sync::atomic::AtomicUsize, operation: u64) {
    let ran = || calls.load(std::sync::atomic::Ordering::SeqCst);
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(operation), Generation(1), stock(), || Some(1000), 1500, 32768);
    let Ok((OperatorPlanAdmission::Job(job), _)) = operator.step_plan(Dictionary::new(), stock()) else { panic!("a retained route") };
    let mut job = Some(job);
    let mut announced = false;
    for _ in 0..1000 {
        caller.turn(stock(), |cx| cx.with_original_retirement(|cx| cx.with_original_work_loan(1, 1500, |cx| {
            let Ok((OperatorJobStep::Working(progress), _)) = job.as_mut().unwrap().step(cx) else { panic!("still working") };
            announced = progress.phase == neural_engine::RUNNING_PHASE;
            Ok(())
        }))).unwrap();
        if announced { break; }
    }
    assert!(announced);
    assert_eq!(ran(), 0);
    for _ in 0..1000 {
        if ran() == 1 { break; }
        caller.turn(stock(), |cx| cx.with_original_retirement(|cx| cx.with_original_work_loan(1, 1500, |cx| {
            assert!(matches!(job.as_mut().unwrap().step(cx), Ok((OperatorJobStep::Working(_), _))));
            Ok(())
        }))).unwrap();
    }
    assert_eq!(ran(), 1);
    job.as_mut().unwrap().cancel();
    caller.turn(stock(), |cx| cx.with_original_retirement(|cx| cx.with_original_work_loan(1, 1500, |cx| {
        assert!(matches!(job.as_mut().unwrap().step(cx), Ok((OperatorJobStep::Cancelled(_), _))));
        Ok(())
    }))).unwrap();
    let (mut born, mut free) = (0, 0);
    close_live_job(&mut job, &mut caller, &mut born, &mut free);
    caller.retire(stock());
    operator.retire_cold();
}

#[test]
fn a_direct_whole_call_is_announced_and_cancellable() {
    announced_then_cancelled(Box::new(Counted), &CALLS, 97216);
    assert_eq!(neural_engine::running_announcement("brep.x")[0], ("en", "brep.x is running, no progress available".to_string()));
    assert_eq!(neural_engine::running_announcement("brep.x")[1], ("de", "brep.x läuft, kein Fortschritt verfügbar".to_string()));
}

#[test]
fn a_staged_single_call_is_announced_and_cancellable() {
    let session = Session::new();
    let staged = semio_s_plugin_flow_brep::staged::Staged::new(&session, |_| {
        Ok(semio_s_plugin_flow_brep::staged::once(|_, _| {
            STAGED_CALLS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(semio_s_plugin_flow_brep::staged::text("done"))
        }))
    });
    announced_then_cancelled(Box::new(staged), &STAGED_CALLS, 97217);
}

/// 🪜️ Drives one retained evaluation, cancelling after `cancel_after` working turns; answers the turns and the outputs.
fn turns(registry: &Registry, operator: &str, input: Dictionary, caller: &mut OriginalJobFixtureCaller, cancel_after: usize) -> (usize, Option<neural_engine::ColdOwner<Dictionary>>) {
    let mut input = Some(input);
    let mut plan = OperatorPlanCursor::new();
    let mut job = Some((0..10000).find_map(|_| match registry.dispatch_job(operator, &mut input, &mut plan, stock()).unwrap() {
        OperatorPlanStep::Working => None,
        OperatorPlanStep::Admitted(OperatorPlanAdmission::Job(job)) => Some(job),
        _ => panic!("{operator} must have a retained route"),
    }).unwrap_or_else(|| panic!("{operator} never admitted")));
    let (mut working, mut output, mut ended) = (0, None, false);
    for _ in 0..200000 {
        if working == cancel_after {
            job.as_mut().unwrap().cancel();
        }
        caller.turn(stock(), |cx| cx.with_original_retirement(|cx| cx.with_original_work_loan(1, 1500, |cx| {
            match job.as_mut().unwrap().step(cx) {
                Ok((OperatorJobStep::Done(done), _)) => (output, ended) = (Some(done), true),
                Ok((OperatorJobStep::Working(_), _)) => working += 1,
                Ok((OperatorJobStep::Cancelled(_), _)) => ended = true,
                Err(failure) => panic!("{operator}: {failure:?}"),
                Ok(_) => {}
            }
            Ok(())
        }))).unwrap();
        if ended {
            break;
        }
    }
    assert!(ended, "{operator} never ended");
    let (mut born, mut free) = (0, 0);
    close_live_job(&mut job, caller, &mut born, &mut free);
    (working, output.map(neural_engine::ColdOwner::new))
}

#[test]
fn exchange_is_stepped_matches_the_direct_bytes_and_leaves_nothing_when_cancelled() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️stepped-exchange.json")).unwrap();
    let _direct = semio_s_plugin_flow_brep::direct_routes_only();
    let session = Session::new();
    let registry = neural_engine::ColdOwner::new(semio_s_plugin_flow_brep::module_registry(&session));
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(97216), Generation(1), stock(), || Some(1000), 1500, 32768);
    let side = |name: &str| number(fixture["box"][name].as_f64().unwrap());
    let cube = registry.dispatch_cold("brep.prim3d.box", Dictionary::new().insert("width", side("width")).insert("depth", side("depth")).insert("height", side("height"))).unwrap();
    let cube = first_value(&cube);
    let exported = |output: &Dictionary, channel: &str| output.get(channel).and_then(|value| value.as_dictionary()).and_then(|value| value.get("value")).and_then(|value| value.as_atom()).and_then(|atom| atom.as_str()).expect("an export text").to_string();
    let source = || Dictionary::new().insert("geometry", cube.clone()).insert("deflection", number(fixture["deflection"].as_f64().unwrap()));
    let minimum = fixture["minimumTurns"].as_u64().unwrap() as usize;
    let mut texts = std::collections::BTreeMap::new();
    for row in fixture["exports"].as_array().unwrap() {
        let (operator, channel) = (row["operator"].as_str().unwrap(), row["channel"].as_str().unwrap());
        let direct = exported(&registry.dispatch_cold(operator, source()).unwrap(), channel);
        let (working, output) = turns(&registry, operator, source(), &mut caller, usize::MAX);
        assert!(working >= minimum, "{operator} ran in {working} turns");
        assert_eq!(exported(&output.expect("an export"), channel), direct, "{operator}");
        texts.insert(channel.to_string(), direct);
    }
    assert_eq!(texts["step"].matches("ADVANCED_FACE").count() as u64, fixture["oracle"]["faces"].as_u64().unwrap());
    assert_eq!(texts["stl"].len() as u64, fixture["oracle"]["stlBase64Characters"].as_u64().unwrap());
    let live = || session.with_kernel(|kernel| Ok(kernel.live_handles())).unwrap();
    for row in fixture["imports"].as_array().unwrap() {
        let operator = row["operator"].as_str().unwrap();
        let data = Value::Dictionary(Dictionary::with_schema("text").insert("value", Value::Atom(Atom::String(texts[row["channel"].as_str().unwrap()].clone()))));
        let input = || Dictionary::new().insert("data", data.clone()).insert("tolerance", number(0.0));
        let before = live();
        let (_, cancelled) = turns(&registry, operator, input(), &mut caller, 2);
        assert!(cancelled.is_none(), "{operator} finished before the cancel");
        assert_eq!(live(), before, "{operator} left handles behind");
        let (working, output) = turns(&registry, operator, input(), &mut caller, usize::MAX);
        assert!(working >= minimum, "{operator} ran in {working} turns");
        let volume = registry.dispatch_cold("brep.measure.volume", Dictionary::new().insert("geometry", first_value(&output.expect("an import")))).unwrap();
        let volume = semio_s_spatial_kernel_semio_session::read_channel_number(&volume, "volume").unwrap();
        assert!((volume - fixture["oracle"]["volume"].as_f64().unwrap()).abs() < 1e-4, "{operator}: volume {volume}");
    }
    caller.retire(stock());
}
