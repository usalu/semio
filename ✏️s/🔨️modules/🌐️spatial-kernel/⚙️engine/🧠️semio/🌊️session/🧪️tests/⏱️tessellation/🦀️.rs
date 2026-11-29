//! 🎟️ The actual Session port refuses unfunded normal work without changing its original family.
use super::*;
use semio_os_flow::geometry::{GeometryPort,GeometryPortRetirement};

fn original_grant(values: &serde_json::Value) -> RetainedCloneGrant {
    let value = |index: usize| values[index].as_u64().unwrap() as usize;
    RetainedCloneGrant { maximum_items: value(0), maximum_copy_bytes: value(1),
        maximum_capacity_bytes: value(2), maximum_release_bytes: value(3), maximum_depth: value(4) }
}
fn tessellation_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/⏱️tessellation/🎟️owners.json")).unwrap()
}

pub(super) fn original_geometry_source_grant() -> RetainedCloneGrant {
    let fixture = tessellation_fixture();
    original_grant(&fixture["originalCaller"]["sourceGrant"])
}
pub(super) fn original_geometry_caller(identity: semio_os_flow::geometry::GeometryWorkIdentity) -> semio_framework_job::OriginalJobFixtureCaller {
    let fixture = tessellation_fixture();
    let budget = &fixture["originalCaller"];
    let lifetime_fuel = budget["lifetimeFuel"].as_u64().unwrap();
    let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(
        semio_framework_job::OperationId(identity.operation), semio_framework_job::Generation(identity.generation),
        original_grant(&budget["lifetimeGrant"]), || Some(1), budget["deadlineUs"].as_u64().unwrap(), lifetime_fuel,
    );
    caller.renew_each_turn(budget["fuel"].as_u64().unwrap(), lifetime_fuel);
    caller
}
fn original_geometry_step(caller:&mut semio_framework_job::OriginalJobFixtureCaller,port:&dyn GeometryPort,identity:semio_os_flow::geometry::GeometryWorkIdentity,handle:&str,tolerance:f64,grant:RetainedCloneGrant)->Result<(semio_os_flow::geometry::GeometryStep,semio_os_flow::geometry::GeometryWorkProgress),semio_os_flow::geometry::GeometryWorkFailure>{
 let result=caller.turn(grant,|cx|Ok(port.tessellate_step(identity,handle,tolerance,cx))).unwrap();let receipt=match &result{Ok((_,work))=>work.retained,Err(failure)=>failure.work.retained};assert_eq!(caller.receipt(),receipt);result
}
fn original_geometry_cancel(caller:&mut semio_framework_job::OriginalJobFixtureCaller,port:&dyn GeometryPort,identity:semio_os_flow::geometry::GeometryWorkIdentity,handle:&str,tolerance:f64,grant:RetainedCloneGrant)->Result<(RetainedCloneStep,semio_os_flow::geometry::GeometryWorkProgress),semio_os_flow::geometry::GeometryWorkFailure>{
 let result=caller.turn(grant,|cx|Ok(port.cancel_tessellation_step(identity,handle,tolerance,cx))).unwrap();let receipt=match &result{Ok((_,work))=>work.retained,Err(failure)=>failure.work.retained};assert_eq!(caller.receipt(),receipt);result
}

#[test]
fn original_session_tessellation_requires_original_capacity_before_any_normal_effect(){
    let law = tessellation_fixture();let row=&law["source"];
    let source=Session::new();let handle=source.with_kernel(|kernel|kernel.box_prim_sync(row["width"].as_f64().unwrap(),row["depth"].as_f64().unwrap(),row["height"].as_f64().unwrap()).map_err(|error|map_kernel_error(&error))).unwrap();let mut port=source.port();
    let original=Arc::as_ptr(&source.state);let claims=source.state.claims.try_lock().unwrap().iter().map(|(_,claims)|claims.handles.len()).sum::<usize>();let policy=&law["denied"];let grant=RetainedCloneGrant{maximum_items:policy["maximumItems"].as_u64().unwrap()as usize,maximum_copy_bytes:policy["maximumCopyBytes"].as_u64().unwrap()as usize,maximum_capacity_bytes:policy["maximumCapacityBytes"].as_u64().unwrap()as usize,maximum_release_bytes:policy["maximumReleaseBytes"].as_u64().unwrap()as usize,maximum_depth:policy["maximumDepth"].as_u64().unwrap()as usize};
    let identity=semio_os_flow::geometry::GeometryWorkIdentity{operation:1,generation:1};let mut caller=original_geometry_caller(identity);
    let (binding,heap)=physical_session_custody::observe(||original_geometry_step(&mut caller,&*port,identity,handle.as_str(),law["tolerance"].as_f64().unwrap(),grant));
    assert_eq!(heap,(0,0));let(_,binding)=binding.unwrap();assert_eq!(binding.retained,RetainedCloneProgress{copied_items:law["inlineSourceReceiptItems"].as_u64().unwrap()as usize,..Default::default()});assert_eq!(binding.consumed_units,1);
    let(result,heap)=physical_session_custody::observe(||original_geometry_step(&mut caller,&*port,semio_os_flow::geometry::GeometryWorkIdentity{operation:1,generation:1},handle.as_str(),law["tolerance"].as_f64().unwrap(),grant));let(step,receipt)=result.unwrap();assert_eq!(heap,(0,0),"actual original Session normal work requires caller capacity before claim/key/registry/query or status backing birth");assert_eq!(receipt.retained,RetainedCloneProgress::default());assert_eq!(receipt.consumed_units,0);assert!(matches!(step,semio_os_flow::geometry::GeometryStep::Working{..}));assert_eq!(Arc::as_ptr(&source.state),original);assert_eq!(source.state.claims.try_lock().unwrap().iter().map(|(_,claims)|claims.handles.len()).sum::<usize>(),claims);
    port.begin_close();while !port.terminal_is_empty(){let copy=port.next_copy_byte_demand().unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:port.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:port.next_release_byte_demand().unwrap(),maximum_depth:port.next_depth_demand().unwrap()};physical_session_custody::close_with_grant(grant, |effect| port.close_step(effect)).unwrap();}drop(port);source.close();caller.retire(original_geometry_source_grant());
}

fn admission_fingerprint(session:&Session)->(usize,usize,usize,usize,usize,usize,usize,u8,usize,usize){
    let owner=session.tessellation_jobs().try_lock().unwrap();let registry=owner.original().unwrap();
    let text=registry.admission.as_ref();
    (text.map_or(0,|row|row.handle.0.as_ptr()as usize),text.map_or(0,|row|row.handle.0.len()),text.map_or(0,|row|row.handle.0.capacity()),text.map_or(0,|row|row.claim.as_ptr()as usize),text.map_or(0,|row|row.claim.len()),text.map_or(0,|row|row.claim.capacity()),text.map_or(0,|row|row.job_key.0.0.capacity()),text.map_or(255,|row|row.phase),registry.jobs.len(),registry.jobs.slot_count())
}

#[test]
fn original_session_admission_and_specific_cancel_preserve_source_and_full_custody(){
    use semio_os_flow::geometry::GeometryWorkIdentity;
    let law = tessellation_fixture();
    for body in law["admission"]["cancelBodies"].as_array().unwrap(){let body=body.as_u64().unwrap()as usize;
        for stop in [0,1,3,7,usize::MAX]{
            let((mut source,handle,mut port),factory)=physical_session_custody::observe(||{let source=Session::new();let handle=source.with_kernel(|kernel|kernel.box_prim_sync(2.,3.,4.).map_err(|error|map_kernel_error(&error))).unwrap();let port=Box::new(source.admitted_port());let capture=source.capture();drop(source);(capture,handle,port)});
            let authority=port.tessellation_demands(GeometryWorkIdentity{operation:17,generation:5},handle.as_str(),0.05,body).unwrap();assert_eq!(authority.capacity_bytes,0);
            let identity=GeometryWorkIdentity{operation:17,generation:5};let mut caller=original_geometry_caller(identity);let original_source=(handle.0.as_ptr(),handle.0.len());let mut born=factory.0;let mut released=factory.1;let mut turns=0usize;
            loop{
                let (quoted,heap)=physical_session_custody::observe(||port.tessellation_demands(identity,handle.as_str(),0.05,body));assert_eq!(heap,(0,0));let demand=quoted.unwrap();
                if turns>=stop{break;}
                let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:body,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
                for axis in 0..5{
                    let mut denied=grant;let active=match axis{0=>{denied.maximum_items=0;true},1 if demand.copy_bytes!=0=>{denied.maximum_copy_bytes=demand.copy_bytes-1;true},2 if demand.capacity_bytes!=0=>{denied.maximum_capacity_bytes=demand.capacity_bytes-1;true},3 if demand.release_bytes!=0=>{denied.maximum_release_bytes=demand.release_bytes-1;true},4 if demand.depth!=0=>{denied.maximum_depth=demand.depth-1;true},_=>false};if !active{continue;}
                    let before=admission_fingerprint(port.authority.session.as_ref().unwrap());
                    let (result,heap)=physical_session_custody::observe(||original_geometry_step(&mut caller,&*port,identity,handle.as_str(),0.05,denied));assert_eq!(heap,(0,0));let(_,work)=result.unwrap();assert_eq!(work,Default::default());assert_eq!(admission_fingerprint(port.authority.session.as_ref().unwrap()),before);
                }
                let (result,heap)=physical_session_custody::observe(||original_geometry_step(&mut caller,&*port,identity,handle.as_str(),0.05,grant));let(_,work)=result.unwrap();assert!(work.retained.fits(grant));assert_eq!(work.consumed_units,1);assert_eq!(heap,(work.retained.retained_capacity_bytes,work.retained.released_bytes));born+=heap.0;released+=heap.1;turns+=1;assert!(turns<1000);assert_eq!((handle.0.as_ptr(),handle.0.len()),original_source);
                if port.authority.session.as_ref().unwrap().admission_demands(identity,handle.as_str(),0.05,body).unwrap().is_none(){break;}
            }
            if turns!=0{
                let foreign=GeometryWorkIdentity{generation:6,..identity};let (result,heap)=physical_session_custody::observe(||port.tessellation_demands(foreign,handle.as_str(),0.05,body));assert_eq!(heap,(0,0));if stop==usize::MAX{assert!(result.is_ok());}else{assert!(result.is_err());}
                let moved=handle.0.clone();let(result,heap)=physical_session_custody::observe(||port.tessellation_demands(identity,&moved,0.05,body));assert_eq!(heap,(0,0));assert!(result.is_err());drop(moved);
            }
            let peer=GeometryWorkIdentity{operation:law["admission"]["peerIdentity"]["operation"].as_u64().unwrap(),generation:law["admission"]["peerIdentity"]["generation"].as_u64().unwrap()};let mut peer_caller=original_geometry_caller(peer);
            if stop==usize::MAX{for _ in 0..1000{let demand=port.tessellation_demands(peer,handle.as_str(),0.05,body).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:body,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let(result,heap)=physical_session_custody::observe(||original_geometry_step(&mut peer_caller,&*port,peer,handle.as_str(),0.05,grant));let(_,work)=result.unwrap();assert_eq!(heap,(work.retained.retained_capacity_bytes,work.retained.released_bytes));born+=heap.0;released+=heap.1;if port.authority.session.as_ref().unwrap().admission_demands(peer,handle.as_str(),0.05,body).unwrap().is_none(){break;}}}
            let peer_source=if stop==usize::MAX{let owner=port.authority.session.as_ref().unwrap().tessellation_jobs().try_lock().unwrap();let registry=owner.original().unwrap();let row=registry.jobs.iter().find(|(_,row)|row.identity==peer).map(|(_,row)|row).unwrap();Some((row as *const RetainedTessellation,row.geometry.as_ref().unwrap().0.as_ptr(),row.job.progress().units_done))}else{None};
            for _ in 0..100000{
                let (quoted,heap)=physical_session_custody::observe(||port.cancel_tessellation_demands(identity,handle.as_str(),0.05,body));assert_eq!(heap,(0,0));let demand=quoted.unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:body,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
                let(result,heap)=physical_session_custody::observe(||original_geometry_cancel(&mut caller,&*port,identity,handle.as_str(),0.05,grant));let(step,work)=result.unwrap();assert!(work.retained.fits(grant));assert!(work.consumed_units<=1);assert_eq!(heap,(work.retained.retained_capacity_bytes,work.retained.released_bytes));born+=heap.0;released+=heap.1;if matches!(step,RetainedCloneStep::Complete(_)){break;}
            }
            if let Some(original)=peer_source{let owner=port.authority.session.as_ref().unwrap().tessellation_jobs().try_lock().unwrap();let registry=owner.original().unwrap();let row=registry.jobs.iter().find(|(_,row)|row.identity==peer).map(|(_,row)|row).unwrap();assert!(!row.retired);assert_eq!((row as *const RetainedTessellation,row.geometry.as_ref().unwrap().0.as_ptr(),row.job.progress().units_done),original);}
            let mut port=GeometryPortRetirement::new(port);for _ in 0..100000{if port.terminal_is_empty(){break;}let copy=body.max(port.next_copy_byte_demand().unwrap());let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:port.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:port.next_release_byte_demand().unwrap(),maximum_depth:port.next_depth_demand().unwrap()};let(result,heap)=physical_session_custody::observe(||physical_session_custody::close_with_grant(grant, |effect| port.close_step(effect)));let progress=result.unwrap().progress();assert_eq!(heap,(progress.retained_capacity_bytes,progress.released_bytes));born+=heap.0;released+=heap.1;}
            assert!(port.terminal_is_empty());let(_,heap)=physical_session_custody::observe(||drop(port));assert_eq!(heap,(0,0));source.begin_close();for _ in 0..100000{if source.terminal_is_empty(){break;}let copy=body.max(source.next_close_copy_byte_demand().unwrap());let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:source.next_close_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:source.next_close_release_byte_demand().unwrap(),maximum_depth:source.next_close_depth_demand().unwrap()};let(result,heap)=physical_session_custody::observe(||physical_session_custody::close_with_grant(grant, |effect| source.close_step(effect)));let progress=result.unwrap().progress();assert_eq!(heap,(progress.retained_capacity_bytes,progress.released_bytes));born+=heap.0;released+=heap.1;}
            assert!(source.terminal_is_empty());let(_,heap)=physical_session_custody::observe(||drop(source));assert_eq!(heap,(0,0));let(_,heap)=physical_session_custody::observe(||drop(handle));born+=heap.0;released+=heap.1;assert_eq!(born,released,"original source plus every admitted frame conserves its actual physical heap");caller.retire(original_geometry_source_grant());peer_caller.retire(original_geometry_source_grant());
        }
    }
}

#[test]
fn original_session_query_requires_original_capacity_after_source_admission(){
    use semio_os_flow::geometry::GeometryWorkIdentity;
    let law = tessellation_fixture();let source=Session::new();let handle=source.with_kernel(|kernel|kernel.box_prim_sync(2.,3.,4.).map_err(|error|map_kernel_error(&error))).unwrap();let mut port=Box::new(source.admitted_port());let identity=GeometryWorkIdentity{operation:27,generation:9};let mut caller=original_geometry_caller(identity);
    for _ in 0..1000{let demand=port.tessellation_demands(identity,handle.as_str(),0.05,64).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:64,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};original_geometry_step(&mut caller,&*port,identity,handle.as_str(),0.05,grant).unwrap();if port.authority.session.as_ref().unwrap().admission_demands(identity,handle.as_str(),0.05,64).unwrap().is_none(){break;}}
    let before=admission_fingerprint(port.authority.session.as_ref().unwrap());let original=(handle.0.as_ptr(),handle.0.len());let demand=port.tessellation_demands(identity,handle.as_str(),0.05,64).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:64,maximum_capacity_bytes:law["queryFunding"]["maximumCapacityBytes"].as_u64().unwrap()as usize,maximum_release_bytes:0,maximum_depth:demand.depth};
    let(result,heap)=physical_session_custody::observe(||original_geometry_step(&mut caller,&*port,identity,handle.as_str(),0.05,grant));let(_,work)=result.unwrap();assert_eq!(heap,(0,0),"original validation/reach/query/status child births require the caller's current remaining authority");assert!(work.retained.fits(grant));assert!(work.consumed_units<=1);assert_eq!((handle.0.as_ptr(),handle.0.len()),original);assert_eq!(admission_fingerprint(port.authority.session.as_ref().unwrap()),before);
    let mut owner=GeometryPortRetirement::new(port);while !owner.terminal_is_empty(){let copy=owner.next_copy_byte_demand().unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:owner.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:owner.next_release_byte_demand().unwrap(),maximum_depth:owner.next_depth_demand().unwrap()};physical_session_custody::close_with_grant(grant,|effect|owner.close_step(effect)).unwrap();}source.close();caller.retire(original_geometry_source_grant());
}

#[test]
fn original_session_failed_admitted_event_retains_native_primary_and_actual_cpu(){
    use semio_os_flow::geometry::{GeometryWorkIdentity,GeometryWorkFailure};
    use physical_session_custody::observe;
    let fixture = tessellation_fixture();let law=&fixture["failure"];
    let((mut source,handle,moved,mut port),heap)=observe(||{let source=Session::new();let handle=GeometryHandle(law["missingHandle"].as_str().unwrap().into());let moved=handle.0.clone();let port=Box::new(source.admitted_port());let capture=source.capture();drop(source);(capture,handle,moved,port)});let(mut born,mut freed)=(heap.0,heap.1);
    let identity=GeometryWorkIdentity{operation:37,generation:11};let mut caller=original_geometry_caller(identity);let pointer=(handle.0.as_ptr(),handle.0.len());
    let demand=port.tessellation_demands(identity,handle.as_str(),0.05,64).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:64,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
    let((_,work),heap)=observe(||original_geometry_step(&mut caller,&*port,identity,handle.as_str(),0.05,grant).unwrap());assert_eq!(heap,(work.retained.retained_capacity_bytes,work.retained.released_bytes));born+=heap.0;freed+=heap.1;assert_eq!(work.consumed_units,1);
    let(failure,heap)=observe(||original_geometry_step(&mut caller,&*port,identity,&moved,0.05,grant).unwrap_err());assert_eq!(heap,(0,0));assert_eq!(failure.work.consumed_units,law["beforeAdmissionConsumedUnits"].as_u64().unwrap()as usize);assert_eq!(failure.work.retained,failure.primary.retained_progress());
    fn close_failure(failure:GeometryWorkFailure,born:&mut usize,freed:&mut usize){
        let message=failure.primary.message.as_ptr();let(mut owner,heap)=observe(||ControlledRetirement::new(failure).unwrap_or_else(|_|panic!("original geometry failure close")));assert_eq!(heap,(0,0));assert_eq!(owner.original().unwrap().primary.message.as_ptr(),message);
        while !owner.terminal_is_empty(){let demand=owner.next_demand(0).and_then(|first|owner.next_demand(first.copy_bytes)).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let(step,heap)=observe(||physical_session_custody::close_with_grant(grant,|effect|settled_step(owner.step(grant.maximum_copy_bytes,effect))).unwrap());assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));*born+=heap.0;*freed+=heap.1;}
        let(_,heap)=observe(||drop(owner));assert_eq!(heap,(0,0));
    }
    close_failure(failure,&mut born,&mut freed);let mut failed=false;let mut turns=0;
    for _ in 0..1000{
        let demand=port.tessellation_demands(identity,handle.as_str(),0.05,64).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:64,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
        let(result,heap)=observe(||original_geometry_step(&mut caller,&*port,identity,handle.as_str(),0.05,grant));assert_eq!((handle.0.as_ptr(),handle.0.len()),pointer);turns+=1;
        match result{
            Ok((_,work))=>{assert_eq!(heap,(work.retained.retained_capacity_bytes,work.retained.released_bytes));assert!(work.retained.fits(grant));assert_eq!(work.consumed_units,1);born+=heap.0;freed+=heap.1;},
            Err(failure)=>{assert_eq!(failure.primary.kind,ValueRefusalKind::InvariantViolated);assert_eq!(failure.primary.message.as_ref(),law["message"].as_str().unwrap());assert_eq!(failure.work.retained,failure.primary.retained_progress());assert_eq!(failure.work.consumed_units,law["admittedConsumedUnits"].as_u64().unwrap()as usize);assert!(failure.work.retained.fits(grant));assert_eq!(heap,(failure.work.retained.retained_capacity_bytes,failure.work.retained.released_bytes));born+=heap.0;freed+=heap.1;close_failure(failure,&mut born,&mut freed);failed=true;break;},
        }
    }
    assert!(failed);let mut port=GeometryPortRetirement::new(port);while !port.terminal_is_empty(){let copy=port.next_copy_byte_demand().unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:port.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:port.next_release_byte_demand().unwrap(),maximum_depth:port.next_depth_demand().unwrap()};let(step,heap)=observe(||physical_session_custody::close_with_grant(grant, |effect| port.close_step(effect)).unwrap());assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));born+=heap.0;freed+=heap.1;}let(_,heap)=observe(||drop(port));assert_eq!(heap,(0,0));
    source.begin_close();while !source.terminal_is_empty(){let copy=source.next_close_copy_byte_demand().unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:source.next_close_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:source.next_close_release_byte_demand().unwrap(),maximum_depth:source.next_close_depth_demand().unwrap()};let(step,heap)=observe(||physical_session_custody::close_with_grant(grant, |effect| source.close_step(effect)).unwrap());assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));born+=heap.0;freed+=heap.1;}let(_,heap)=observe(||drop(source));assert_eq!(heap,(0,0));let(_,heap)=observe(||drop((handle,moved)));born+=heap.0;freed+=heap.1;assert_eq!(born,freed);caller.retire(original_geometry_source_grant());
}


#[test]
fn original_session_validation_frontier_funds_actual_body_and_full_cancel_custody(){
    use semio_os_flow::geometry::GeometryWorkIdentity;
    use semio_framework_3d_brep_validation::BodyValidationPhase;
    use physical_session_custody::observe;
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries/✅validation/🧪️tests/🧫️fixtures/🧊️cold-planning/🔣️.json")).unwrap();let law=&fixture["retainedLoops"];
    for stop in law["cancelStops"].as_array().unwrap(){
        let((mut source,handle,port),heap)=observe(||{let source=Session::new();let points:[Vec3;4]=std::array::from_fn(|i|{let row=&fixture["vertices"][i];[row[0].as_f64().unwrap(), row[1].as_f64().unwrap(), row[2].as_f64().unwrap()]});let handle=source.with_kernel(|kernel|kernel.convex_hull_sync(&points).map_err(|error|map_kernel_error(&error))).unwrap();let port=Box::new(source.admitted_port());let capture=source.capture();drop(source);(capture,handle,port)});let(mut born,mut freed)=(heap.0,heap.1);let identity=GeometryWorkIdentity{operation:91,generation:19};let mut caller=original_geometry_caller(identity);let source_pointer=(handle.0.as_ptr(),handle.0.len());
        for _ in 0..1000{let demand=port.tessellation_demands(identity,handle.as_str(),0.05,64).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:64,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let((_,work),heap)=observe(||original_geometry_step(&mut caller,&*port,identity,handle.as_str(),0.05,grant).unwrap());assert_eq!(heap,(work.retained.retained_capacity_bytes,work.retained.released_bytes));born+=heap.0;freed+=heap.1;if port.authority.session.as_ref().unwrap().admission_demands(identity,handle.as_str(),0.05,64).unwrap().is_none(){break;}}
        let original_body={let kernel=source.kernel().try_lock().unwrap();kernel.tessellation_body()as*const _};
        let fingerprint=||{let owner=port.authority.session.as_ref().unwrap().tessellation_jobs().try_lock().unwrap();let registry=owner.original().unwrap();let row=registry.jobs.iter().find(|(_,row)|row.identity==identity).unwrap().1;let validation=row.validation.as_ref().unwrap();(validation as*const _,validation.progress(),row.source,row.length,row.validation_units)};
        let mut turns=0;
        loop{
            let before=fingerprint();if before.1.phase==BodyValidationPhase::EdgeValence||stop.as_u64().is_some_and(|stop|turns>=stop as usize){break;}
            let(demand,heap)=observe(||port.tessellation_demands(identity,handle.as_str(),0.05,64).unwrap());assert_eq!(heap,(0,0));let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
            for axis in 0..5{let amount=match axis{0=>1,1=>demand.copy_bytes,2=>demand.capacity_bytes,3=>demand.release_bytes,_=>demand.depth};if amount==0{continue;}let mut denied=grant;match axis{0=>denied.maximum_items=0,1=>denied.maximum_copy_bytes-=1,2=>denied.maximum_capacity_bytes-=1,3=>denied.maximum_release_bytes-=1,_=>denied.maximum_depth-=1};let((_,work),heap)=observe(||original_geometry_step(&mut caller,&*port,identity,handle.as_str(),0.05,denied).unwrap());assert_eq!(heap,(0,0));assert_eq!(work,Default::default());assert_eq!(fingerprint(),before);}
            let((_,work),heap)=observe(||original_geometry_step(&mut caller,&*port,identity,handle.as_str(),0.05,grant).unwrap());assert_eq!(heap,(work.retained.retained_capacity_bytes,work.retained.released_bytes));assert_eq!(work.consumed_units,1);assert!(work.retained.fits(grant));born+=heap.0;freed+=heap.1;turns+=1;assert!(turns<10000);assert_eq!((handle.0.as_ptr(),handle.0.len()),source_pointer);assert_eq!(fingerprint().0,before.0);let kernel=source.kernel().try_lock().unwrap();assert_eq!(kernel.tessellation_body()as*const _,original_body);
        }
        let mut port=GeometryPortRetirement::new(port);while !port.terminal_is_empty(){let copy=port.next_copy_byte_demand().unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:port.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:port.next_release_byte_demand().unwrap(),maximum_depth:port.next_depth_demand().unwrap()};let(step,heap)=observe(||physical_session_custody::close_with_grant(grant, |effect| port.close_step(effect)).unwrap());assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));born+=heap.0;freed+=heap.1;}let(_,heap)=observe(||drop(port));assert_eq!(heap,(0,0));source.begin_close();while !source.terminal_is_empty(){let copy=source.next_close_copy_byte_demand().unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:source.next_close_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:source.next_close_release_byte_demand().unwrap(),maximum_depth:source.next_close_depth_demand().unwrap()};let(step,heap)=observe(||physical_session_custody::close_with_grant(grant, |effect| source.close_step(effect)).unwrap());assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));born+=heap.0;freed+=heap.1;}let(_,heap)=observe(||drop(source));assert_eq!(heap,(0,0));let(_,heap)=observe(||drop(handle));born+=heap.0;freed+=heap.1;assert_eq!(born,freed);caller.retire(original_geometry_source_grant());
    }
}

#[test]
fn completed_tessellation_transfer_survives_short_output_grants() {
    use semio_framework_3d_brep_representation::contract::{FaceGroup, MeshTransfer};
    use semio_os_flow::geometry::{GeometryStep, GeometryWorkIdentity};
    let fixture = tessellation_fixture();
    let case = &fixture["fundedOutput"];
    let source = Session::new();
    let handle = source.with_kernel(|kernel| kernel.box_prim_sync(2., 3., 4.).map_err(|error| map_kernel_error(&error))).unwrap();
    let identity = GeometryWorkIdentity { operation: 92, generation: 19 };
    let stock = RetainedCloneGrant { maximum_copy_bytes: 65536, ..original_geometry_source_grant() };
    let mut caller = original_geometry_caller(identity);
    let tolerance = fixture["tolerance"].as_f64().unwrap();
    for _ in 0..1000 {
        caller.turn(stock, |cx| Ok(source.tessellate_step(identity, handle.as_str(), tolerance, cx))).unwrap().unwrap();
        if source.admission_demands(identity, handle.as_str(), tolerance, stock.maximum_copy_bytes).unwrap().is_none() { break; }
    }
    let position: Vec<f32> = case["vertices"].as_array().unwrap().iter().flat_map(|row| row.as_array().unwrap()).map(|axis| axis.as_f64().unwrap() as f32).collect();
    let index: Vec<u32> = case["indices"].as_array().unwrap().iter().map(|index| index.as_u64().unwrap() as u32).collect();
    let label = case["faceLabel"].as_str().unwrap();
    let groups = vec![FaceGroup { start: 0, count: index.len() as u32, entity_id: label.to_owned() }];
    let transfer = MeshTransfer { normal: vec![0.; position.len()], position, index, face_groups: groups, ..Default::default() };
    let original = transfer.position.as_ptr();
    let revision = source.kernel().try_lock().unwrap().preview_validation_revision();
    {
        let mut jobs = source.tessellation_jobs().try_lock().unwrap();
        let row = jobs.original_mut().unwrap().jobs.slot_entries_mut().find(|(_, row)| row.identity == identity).unwrap().1;
        row.primitive_preview = None;
        row.validated = true;
        row.output = Some(CachedMesh { transfer, valid: true, revision });
    }
    let quoted = || source.tessellation_demands(identity, handle.as_str(), tolerance, stock.maximum_copy_bytes).unwrap();
    for _ in 0..32 {
        let demand = quoted();
        if demand.copy_bytes != 0 { break; }
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: 0, maximum_depth: demand.depth };
        let ((step, work), heap) = physical_session_custody::observe(|| caller.bare_turn(grant, |cx| Ok(source.tessellate_step(identity, handle.as_str(), tolerance, cx))).unwrap().unwrap());
        assert!(matches!(step, GeometryStep::Working { phase: "reserving-preview-cache", .. }), "{step:?} {work:?} {demand:?}");
        assert_eq!(heap, (demand.capacity_bytes, 0));
        assert_eq!(work.retained.retained_capacity_bytes, heap.0);
    }
    let metadata = std::mem::size_of::<(String, Vec<String>)>() + std::mem::size_of::<String>()
        + "face".len() + case["faceLabelBytes"].as_u64().unwrap() as usize;
    let buffer_bytes = case["bufferBytes"].as_u64().unwrap() as usize;
    let bytes = buffer_bytes + metadata + handle.0.len();
    let demand = quoted();
    assert_eq!((demand.copy_bytes, demand.capacity_bytes), (bytes, bytes));
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: bytes, maximum_capacity_bytes: bytes, maximum_release_bytes: 0, maximum_depth: demand.depth };
    for short in [
        RetainedCloneGrant { maximum_copy_bytes: 0, maximum_capacity_bytes: 0, ..grant },
        RetainedCloneGrant { maximum_copy_bytes: bytes - 1, ..grant },
        RetainedCloneGrant { maximum_capacity_bytes: bytes - 1, ..grant },
    ] {
        let ((step, work), heap) = physical_session_custody::observe(|| caller.bare_turn(short, |cx| Ok(source.tessellate_step(identity, handle.as_str(), tolerance, cx))).unwrap().unwrap());
        assert!(matches!(step, GeometryStep::Working { phase: "awaiting-grant", .. }));
        assert_eq!(work, Default::default());
        assert_eq!(heap, (0, 0));
        assert_eq!(quoted(), demand);
    }
    let ((step, work), heap) = physical_session_custody::observe(|| caller.bare_turn(grant, |cx| Ok(source.tessellate_step(identity, handle.as_str(), tolerance, cx))).unwrap().unwrap());
    assert_eq!(heap, (bytes, 0));
    assert_eq!((work.retained.retained_capacity_bytes, work.retained.released_bytes), heap);
    let GeometryStep::Ready(mesh) = step else { panic!("completed transfer did not publish: {step:?}"); };
    assert_eq!(work.consumed_units, 1);
    assert_eq!(work.retained.copied_bytes, bytes);
    assert_eq!(mesh.indices.len() / 3, case["triangles"].as_u64().unwrap() as usize);
    for axis in 0..3 {
        let coords = mesh.positions.iter().skip(axis).step_by(3).copied().map(f64::from);
        assert_eq!(coords.clone().fold(f64::INFINITY, f64::min), case["low"][axis].as_f64().unwrap());
        assert_eq!(coords.fold(f64::NEG_INFINITY, f64::max), case["high"][axis].as_f64().unwrap());
    }
    assert_eq!(mesh.component_references["face"][0], label);
    assert_eq!(source.cached_mesh_payload_bytes(handle.as_str(), tolerance), buffer_bytes);
    assert_eq!(source.mesh_cache().try_lock().unwrap().iter().next().unwrap().1.transfer.position.as_ptr(), original);
    assert_eq!(source.cached_mesh_at_or_finer(handle.as_str(), tolerance), Some(mesh.clone()));
    assert_eq!(source.cached_mesh_at_or_finer(handle.as_str(), tolerance * 2.0), Some(mesh));
    assert!(source.cached_mesh_at_or_finer(handle.as_str(), tolerance / 2.0).is_none());
    source.close();
    caller.retire(stock);
}
