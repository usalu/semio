fn observe<T>(body:impl FnOnce()->T)->(T,usize,usize){let(value,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(body);(value,heap.requested_bytes,heap.released_bytes)}

fn stock()->Grant{Grant{maximum_items:65536,maximum_copy_bytes:128<<20,maximum_capacity_bytes:256<<20,maximum_release_bytes:512<<20,maximum_depth:4096}}

fn run(caller:&mut OriginalJobFixtureCaller,g:Grant,born:&mut usize,free:&mut usize,body:impl FnOnce(&mut StepContext<'_>)->Result<(),OriginalTurnFailure>){let(_,a,r)=observe(||caller.turn(g,|cx|cx.with_original_retirement(|cx|cx.with_original_work_loan(1,1500,body))).unwrap());let p=caller.receipt();assert!(p.fits(g));assert_eq!((a,r),(p.retained_capacity_bytes,p.released_bytes));*born+=a;*free+=r;}

fn number(value:f64)->Value{Value::Dictionary(Dictionary::with_schema("number").insert("value",Value::Atom(Atom::Decimal(value))))}

fn demand(job:&dyn OperatorJob,copy:usize)->RetirementDemand{RetirementDemand{copy_bytes:job.next_close_copy_byte_demand().unwrap(),capacity_bytes:job.next_close_capacity_byte_demand(copy).unwrap(),release_bytes:job.next_close_release_byte_demand().unwrap(),depth:job.next_close_depth_demand().unwrap()}}

fn drive_close(job:&mut Option<Box<dyn OperatorJob>>,d:RetirementDemand,work_limit:u64,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
 if !cx.retained_work_can_enter(d){return Ok(())}if job.as_ref().unwrap().terminal_is_empty(){let bytes=std::mem::size_of_val(&**job.as_ref().unwrap());drop(job.take());cx.consume_fuel(1);cx.consume_retained(Progress{copied_items:1,released_bytes:bytes,..Default::default()})?;}else{close_original_effect_step(cx,d,|effect|{let turn=job.as_mut().unwrap().close_step(effect);let work=match &turn{RetainedWorkPoll::Complete(outcome)=>outcome.work,RetainedWorkPoll::Pending{work}=>*work};assert!(work<=u128::from(work_limit));turn})?;}Ok(())
}

fn fixture_xyz(raw: &serde_json::Value) -> [f64; 3] {
    std::array::from_fn(|axis| raw[axis].as_f64().unwrap())
}

fn evaluate_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../../../🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/💡️inferences/📐️geometry/🎯️brep-evaluate/🔣️.json")).unwrap()
}

fn run_funded_preview(
    session: &Session,
    identity: semio_os_flow_geometry::GeometryWorkIdentity,
    handle: &str,
    caller: &mut OriginalJobFixtureCaller,
    born: &mut usize,
    free: &mut usize,
) -> semio_framework::MeshData {
    run_funded_preview_at(session, identity, handle, 0.025, caller, born, free)
}

fn run_funded_preview_at(
    session: &Session,
    identity: semio_os_flow_geometry::GeometryWorkIdentity,
    handle: &str,
    tolerance: f64,
    caller: &mut OriginalJobFixtureCaller,
    born: &mut usize,
    free: &mut usize,
) -> semio_framework::MeshData {
    use semio_os_flow_geometry::GeometryStep;
    for _ in 0..100000 {
        let demand = session.tessellation_demands(identity, handle, tolerance, 128).unwrap();
        let grant = Grant {
            maximum_items: 1, maximum_copy_bytes: demand.copy_bytes.max(128),
            maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1),
        };
        let mut output = None;
        run(caller, grant, born, free, |cx| {
            let (step, work) = session.tessellate_step(identity, handle, tolerance, cx).unwrap();
            assert!(work.consumed_units <= 1);
            assert!(work.retained.fits(grant));
            match step {
                GeometryStep::Ready(mesh) => output = Some(mesh),
                GeometryStep::Working { .. } => {},
                _ => panic!("geometry preview stopped before completion"),
            }
            Ok(())
        });
        if let Some(output) = output { return output; }
    }
    panic!("geometry preview did not complete")
}

fn preview_area_volume(mesh: &semio_framework::MeshData) -> (f64, f64) {
    use semio_framework_3d_brep_vector::Vec3;
    let point = |index: u32| {
        let i = index as usize * 3;
        Vec3::new(mesh.positions[i].into(), mesh.positions[i + 1].into(), mesh.positions[i + 2].into())
    };
    mesh.indices.chunks_exact(3).fold((0., 0.), |(area, volume), triangle| {
        let (a, b, c) = (point(triangle[0]), point(triangle[1]), point(triangle[2]));
        (area + (b-a).cross(c-a).norm() * 0.5, volume + a.dot(b.cross(c)) / 6.)
    })
}

fn polygon_fixture_input(raw: &serde_json::Value) -> Dictionary {
    raw.as_object().unwrap().iter().fold(Dictionary::new(), |parameters, (key, value)| {
        let value = if let Some(points) = value.as_array() {
            let list = points.iter().enumerate().fold(Dictionary::with_schema("list"), |list, (index, point)| {
                list.insert(index.to_string(), Value::Dictionary(semio_s_spatial_kernel_semio_session::point_dictionary(fixture_xyz(point))))
            });
            Value::Dictionary(list)
        } else {
            number(value.as_f64().unwrap())
        };
        parameters.insert(key.as_str(), value)
    })
}

fn run_live_query(registry: &Registry, operator: &str, input: Dictionary, caller: &mut OriginalJobFixtureCaller, born: &mut usize, free: &mut usize) -> neural_engine::ColdOwner<Dictionary> {
    let mut job = Some(admit_live_job(registry, operator, input));
    let mut output = None;
    let mut verified_short_work = false;
    let mut verified_output_admission = false;
    let mut last_work = None;
    let mut idle_turns = 0usize;
    loop {
        assert!(caller.fuel_remaining() > 0, "{operator} exhausted its original caller Work");
        let previous = job.as_ref().unwrap().progress();
        let previous_fuel = caller.fuel_remaining();
        let quoted = matches!(operator, "brep.prim3d.box" | "brep.xform.translate" | "brep.solid.fillet" | "brep.measure.area" | "brep.measure.volume" | "brep.io.exportObj" | "brep.io.exportStl" | "brep.io.exportStep" | "brep.io.importStep");
        let mut body = job.as_ref().unwrap().next_step_copy_byte_demand().unwrap().max(128);
        let grant = if quoted {
            let mut selected = None;
            for _ in 0..32 {
                let demand = job.as_ref().unwrap().next_step_demand(body).unwrap();
                if demand.copy_bytes <= body { selected = Some(demand); break; }
                body = demand.copy_bytes;
            }
            let demand = selected.unwrap_or_else(|| panic!("{operator} has no bounded physical quote at body {body}"));
            let grant = caller.within_stock(Grant { maximum_items: 1, maximum_copy_bytes: body, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) });
            assert!(grant.maximum_copy_bytes >= body && grant.maximum_capacity_bytes >= demand.capacity_bytes && grant.maximum_release_bytes >= demand.release_bytes && grant.maximum_depth >= demand.depth, "{operator} exceeds caller stock: {demand:?}");
            grant
        } else {
            caller.within_stock(Grant { maximum_items: 1, maximum_copy_bytes: body, ..stock() })
        };
        if quoted {
            let (_, allocated, released) = observe(|| caller.turn(grant, |cx| {
                let body = cx.retained_grant().maximum_copy_bytes;
                let work = job.as_ref().unwrap().next_step_work_demand(body)?;
                if operator == "brep.prim3d.box" && job.as_ref().unwrap().progress().phase == "solid-primitive-output" && !verified_output_admission {
                    assert!(work >= 1);
                    cx.with_original_work_loan(0, 1500, |cx| {
                        let (step, receipt) = job.as_mut().unwrap().step(cx).unwrap();
                        assert!(matches!(step, neural_engine::OperatorJobStep::Working(_)));
                        assert_eq!(receipt, Progress::default());
                        Ok(())
                    })?;
                    verified_output_admission = true;
                }
                if work > 1 && !verified_short_work {
                    cx.with_original_work_loan(work - 1, 1500, |cx| {
                        let (step, receipt) = job.as_mut().unwrap().step(cx).unwrap();
                        assert!(matches!(step, neural_engine::OperatorJobStep::Working(_)));
                        assert_eq!(receipt, Progress::default());
                        Ok(())
                    })?;
                    verified_short_work = true;
                }
                cx.with_original_work_loan(work, 1500, |cx| {
                    let before = (cx.fuel_remaining(), cx.should_yield(), cx.retained_grant());
                    let (step, receipt) = job.as_mut().unwrap().step(cx).unwrap();
                    last_work = Some((work, before, cx.fuel_remaining(), cx.should_yield()));
                    assert_eq!(receipt, job.as_ref().unwrap().normal_step_progress());
                    if let neural_engine::OperatorJobStep::Done(value) = step { output = Some(value); }
                    Ok(())
                })
            }).unwrap());
            let progress = caller.receipt();
            assert!(progress.fits(grant));
            assert_eq!((allocated, released), (progress.retained_capacity_bytes, progress.released_bytes));
            *born += allocated;
            *free += released;
        } else {
            run(caller, grant, born, free, |cx| {
                let (step, receipt) = job.as_mut().unwrap().step(cx).unwrap();
                assert_eq!(receipt, job.as_ref().unwrap().normal_step_progress());
                if let neural_engine::OperatorJobStep::Done(value) = step { output = Some(value); }
                Ok(())
            });
        }
        if output.is_some() { break; }
        let current = job.as_ref().unwrap().progress();
        if caller.fuel_remaining() == previous_fuel && caller.receipt() == Progress::default()
            && (current.phase, current.units_done, current.units_total) == (previous.phase, previous.units_done, previous.units_total) {
            idle_turns += 1;
            assert!(idle_turns <= 64, "{operator} made no observable progress for {idle_turns} turns: {last_work:?}");
        } else {
            idle_turns = 0;
        }
    }
    if operator == "brep.prim3d.box" && output.is_some() {
        assert!(verified_short_work);
        assert!(verified_output_admission);
    }
    let diagnostic = output.is_none().then(|| {
        let owner = job.as_ref().unwrap();
        let remaining = caller.remaining_grant();
        (owner.progress(), owner.normal_step_progress(), caller.fuel_remaining(), remaining,
         owner.next_step_copy_byte_demand(), owner.next_step_capacity_byte_demand(remaining.maximum_copy_bytes),
         owner.next_step_release_byte_demand(), owner.next_step_depth_demand(), last_work)
    });
    close_live_job(&mut job, caller, born, free);
    neural_engine::ColdOwner::new(output.unwrap_or_else(|| panic!("{operator} should complete with one fuel: {diagnostic:?}")))
}

fn admit_live_job(registry: &Registry, operator: &str, input: Dictionary) -> Box<dyn OperatorJob> {
    let _certified = semio_s_plugin_flow_brep::certified_routes_only();
    let mut input = Some(input);
    let mut plan = OperatorPlanCursor::new();
    for _ in 0..10000 {
        match registry.dispatch_job(operator, &mut input, &mut plan, stock()).unwrap() {
            OperatorPlanStep::Working => {}
            OperatorPlanStep::Admitted(OperatorPlanAdmission::Job(job)) => return job,
            _ => panic!("{operator} must admit a funded job"),
        }
    }
    panic!("{operator} never admitted a funded job")
}

fn close_live_job(job: &mut Option<Box<dyn OperatorJob>>, caller: &mut OriginalJobFixtureCaller, born: &mut usize, free: &mut usize) {
    for _ in 0..10000 {
        if job.is_none() { break; }
        let grant = stock();
        let (_, allocated, released) = observe(|| caller.retirement_turn(grant, |cx| {
            let owner = job.as_ref().unwrap();
            let body = cx.retained_grant().maximum_copy_bytes;
            let (d, work) = if owner.terminal_is_empty() {
                (RetirementDemand { release_bytes: std::mem::size_of_val(&**owner), depth: 1, ..Default::default() }, 1)
            } else {
                (demand(&**owner, body), owner.next_close_work_demand(body)?)
            };
            cx.with_original_work_loan(work, 1500, |cx| drive_close(job, d, work, cx))
        }).unwrap());
        let progress = caller.receipt();
        assert!(progress.fits(grant));
        assert_eq!((allocated, released), (progress.retained_capacity_bytes, progress.released_bytes));
        *born += allocated;
        *free += released;
    }
    assert!(job.is_none());
}

fn assert_empty_group(session: &semio_s_spatial_kernel_semio_session::Session, output: &Dictionary) {
    let handle = semio_s_spatial_kernel_semio_session::read_geometry(output, "solid").unwrap();
    session.with_kernel(|kernel| { assert!(kernel.explode_sync(&handle).unwrap().is_empty()); Ok(()) }).unwrap();
}

fn retained_boolean_result(
    registry: &Registry, operator: &str, input: Dictionary,
    caller: &mut OriginalJobFixtureCaller, born: &mut usize, free: &mut usize,
) -> neural_engine::ColdOwner<Dictionary> {
    retained_result_with_copy_grant(registry, operator, input, 128, caller, born, free)
}

fn retained_result_with_copy_grant(
    registry: &Registry, operator: &str, input: Dictionary, copy_bytes: usize,
    caller: &mut OriginalJobFixtureCaller, born: &mut usize, free: &mut usize,
) -> neural_engine::ColdOwner<Dictionary> {
    let mut job = Some(admit_live_job(registry, operator, input));
    let grant = Grant { maximum_items: 1, maximum_copy_bytes: copy_bytes, ..stock() };
    let mut output = None;
    for _ in 0..2000 {
        run(caller, grant, born, free, |cx| {
            if let neural_engine::OperatorJobStep::Done(value) = job.as_mut().unwrap().step(cx).unwrap().0 { output = Some(value); }
            Ok(())
        });
        if output.is_some() { break; }
    }
    close_live_job(&mut job, caller, born, free);
    neural_engine::ColdOwner::new(output.unwrap_or_else(|| panic!("{operator} must complete under original one-item stock")))
}

/// 📦️ The volume of the solid one output names.
#[allow(dead_code)]
fn output_volume(registry: &Registry, output: &Dictionary) -> f64 {
    let read = Dictionary::new().insert("geometry", output.get("solid").unwrap().clone());
    let measured = registry.dispatch_cold("brep.measure.volume", read).unwrap();
    semio_s_spatial_kernel_semio_session::read_channel_number(&measured, "volume").unwrap()
}

/// 🚫️ Drives the retained job until it refuses and returns the refusal.
#[allow(dead_code)]
fn retained_refusal(registry: &Registry, operator: &str, input: Dictionary, caller: &mut OriginalJobFixtureCaller, born: &mut usize, free: &mut usize) -> String {
    let mut job = Some(admit_live_job(registry, operator, input));
    let mut refusal = None;
    for _ in 0..512 {
        run(caller, stock(), born, free, |cx| {
            if let Err(error) = job.as_mut().unwrap().step(cx) { refusal = Some(error); }
            Ok(())
        });
        if refusal.is_some() { break; }
    }
    close_live_job(&mut job, caller, born, free);
    format!("{:?}", refusal.unwrap_or_else(|| panic!("{operator} must refuse")))
}

/// 🪜️ The retained job ends as the direct operator does: with the same notices and volume, whose notice codes and volume are returned, or with a refusal on both.
#[allow(dead_code)]
fn assert_follows_direct(registry: &Registry, operator: &str, input: Dictionary, caller: &mut OriginalJobFixtureCaller, born: &mut usize, free: &mut usize) -> Option<(Vec<String>, f64)> {
    let notices = |output: &Dictionary| neural_engine::output_notices(output).iter().map(|found| {
        let notice = &found.notice;
        let params: std::collections::BTreeMap<String, String> = notice.params.0.iter().map(|(name, value)| (name.to_string(), value.to_string())).collect();
        (notice.code.as_str().to_string(), notice.text.en.to_string(), notice.text.de.to_string(), params)
    }).collect::<Vec<_>>();
    let Ok(direct) = registry.dispatch_cold(operator, input.clone()) else {
        retained_refusal(registry, operator, input, caller, born, free);
        return None;
    };
    let retained = run_live_query(registry, operator, input, caller, born, free);
    assert_eq!(notices(&retained), notices(&direct), "{operator}");
    let volume = output_volume(registry, &retained);
    assert!((volume - output_volume(registry, &direct)).abs() < 1e-6, "{operator}");
    Some((notices(&retained).into_iter().map(|notice| notice.0).collect(), volume))
}

/// ✅️ A request whose adjusted result is known: these notices and this volume, on both paths.
#[allow(dead_code)]
fn assert_adjusted(registry: &Registry, operator: &str, input: Dictionary, codes: &[&str], volume: f64, caller: &mut OriginalJobFixtureCaller, born: &mut usize, free: &mut usize) {
    let (found, measured) = assert_follows_direct(registry, operator, input, caller, born, free).unwrap_or_else(|| panic!("{operator} must adjust"));
    assert_eq!(found, codes, "{operator}");
    assert!((measured - volume).abs() < 1e-3 * volume, "{operator}: {measured} instead of {volume}");
}
