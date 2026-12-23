use semio_framework_3d_brep_representation::topology::{Body, BodyCompactionJob, EntityRef};
use semio_framework_test_fixtures::fixture_text;

/// 🧹️ Every original arena slot and removed payload closes with an exact physical receipt while kept generations remain unchanged.
#[test]
fn original_body_compaction_turns_own_all_physical_effects() {
    use {semio_framework_3d_brep_construction::primitives::make_box, semio_framework_3d_brep_representation::topology::history};
    use semio_framework_3d_testing_support::{observe_original_turn as turn, observe_tessellation_system as observe, settled_result};
    use semio_framework_value::{retirement::controlled::ControlledRetirement,retained_clone::RetainedCloneGrant};
    let law:serde_json::Value=serde_json::from_str(fixture_text!("../../../../../📸️representation/🕸️topology/🧪️tests/🧫️fixtures/🎟️reachability/🔣️.json")).unwrap();
    for cancel in std::iter::once(None).chain(law["compaction"]["cancelTurns"].as_array().unwrap().iter().map(|turn|Some(turn.as_u64().unwrap()as usize))) {
        let ((mut body,solid,discard),source)=observe(||{let mut body=Body::new();let mut rec=history::OpRecorder::new();let solid=make_box(&mut body,1.,1.,1.,&mut rec).unwrap();let discard=make_box(&mut body,2.,2.,2.,&mut rec).unwrap();(body,solid,discard)});
        let(keep,membership)=observe(||body.reachable_from(&[EntityRef::Solid(solid)]));let kept=keep.solids.get(&solid).copied().unwrap();
        let(mut job,heap)=observe(||BodyCompactionJob::new(keep).unwrap_or_else(|(error,_)|panic!("original compact admission: {error}")));assert_eq!(heap,(0,0));
        let(mut born,mut freed,mut turns)=(source.0+membership.0,source.1+membership.1,0);
        while !job.terminal_is_empty() {
            if cancel==Some(turns){let(_,heap)=observe(||job.cancel());assert_eq!(heap,(0,0));}
            let copy=job.next_copy_byte_demand(&body).unwrap();let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:job.next_capacity_byte_demand(&body,copy).unwrap(),maximum_release_bytes:job.next_release_byte_demand(&body).unwrap(),maximum_depth:job.next_depth_demand(&body).unwrap()};
            for denied in [Some(RetainedCloneGrant{maximum_items:0,..grant}),(grant.maximum_capacity_bytes>0).then_some(RetainedCloneGrant{maximum_capacity_bytes:grant.maximum_capacity_bytes.saturating_sub(1),..grant}),(grant.maximum_release_bytes>0).then_some(RetainedCloneGrant{maximum_release_bytes:grant.maximum_release_bytes.saturating_sub(1),..grant}),(grant.maximum_depth>0).then_some(RetainedCloneGrant{maximum_depth:grant.maximum_depth.saturating_sub(1),..grant})].into_iter().flatten(){let(poll,heap)=turn(denied,|effect|job.step(&mut body,effect));match settled_result(poll){Ok(step)=>assert_eq!(step.progress(),Default::default()),Err(error)=>{assert!(denied.maximum_depth<grant.maximum_depth);assert_eq!(error.retained_progress(),Default::default());assert_eq!(error.into_value_error().kind,semio_framework_value::ValueRefusalKind::DepthLimit);}}assert_eq!(job.normal_step_progress(),Default::default());assert_eq!(heap,(0,0));}
            let(poll,heap)=turn(grant,|effect|job.step(&mut body,effect));let step=settled_result(poll).unwrap();assert!(step.progress().fits(grant));assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));assert!(step.progress().copied_items<=1);born+=heap.0;freed+=heap.1;turns+=1;assert!(turns<100000);assert!(body.solids.is_live(kept));
        }
        if cancel.is_none(){assert!(!body.solids.is_live(discard));assert_eq!(body.entity_counts().vertices,law["box"]["vertices"].as_u64().unwrap()as usize);assert_eq!(job.freed().freed_solids,1);}
        let(_,heap)=observe(||drop(job));assert_eq!(heap,(0,0));
        let(mut owner,heap)=observe(||ControlledRetirement::new(body).unwrap_or_else(|(error,_)|panic!("original body closure: {error}")));assert_eq!(heap,(0,0));
        while !owner.terminal_is_empty(){let copy=owner.next_copy_byte_demand().unwrap();let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:owner.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:owner.next_release_byte_demand().unwrap(),maximum_depth:owner.next_depth_demand().unwrap()};let(poll,heap)=turn(grant,|effect|owner.step(copy,effect));let step=settled_result(poll).unwrap();assert!(step.progress().fits(grant));assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));born+=heap.0;freed+=heap.1;}
        assert_eq!(born,freed);let(_,heap)=observe(||drop(owner));assert_eq!(heap,(0,0));
    }
}

/// 🪜️ A removed NURBS surface with more control rows than one cold release covers compacts under the smallest legal grant and under the same grant with a wider copy allowance, every turn progressing.
#[test]
fn a_removed_nurbs_surface_compacts_under_exact_and_wide_copy_grants() {
    use semio_framework_3d_brep_curve::bspline::KnotVector;
    use semio_framework_3d_brep_surface::Surface;
    use semio_framework_3d_brep_vector::Pnt3;
    use semio_framework_3d_testing_support::{observe_original_turn as turn, settled_result};
    use semio_framework_value::retained_clone::RetainedCloneGrant;
    let law:serde_json::Value=serde_json::from_str(fixture_text!("../../../../../📸️representation/🕸️topology/🧪️tests/🧫️fixtures/🎟️reachability/🔣️.json")).unwrap();
    let count=|key:&str|law["compaction"]["nurbs"][key].as_u64().unwrap()as usize;
    let(rows,limit)=(count("controlRows"),count("turnLimit"));
    for extra in [0,count("extraCopyBytes")] {
        let mut body=Body::new();
        let surface=body.surfaces.insert(Surface::Nurbs{u_knots:KnotVector::clamped_uniform(rows,1),v_knots:KnotVector::clamped_uniform(2,1),controls:(0..rows).map(|row|vec![Pnt3::new(row as f64,0.,0.),Pnt3::new(row as f64,0.,1.)]).collect(),weights:vec![vec![1.;2];rows]});
        let keep=body.reachable_from(&[]);
        let mut job=BodyCompactionJob::new(keep).unwrap_or_else(|(error,_)|panic!("original compact admission: {error}"));
        let mut turns=0;
        while !job.terminal_is_empty() {
            let copy=job.next_copy_byte_demand(&body).unwrap();let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:copy+extra,maximum_capacity_bytes:job.next_capacity_byte_demand(&body,copy).unwrap(),maximum_release_bytes:job.next_release_byte_demand(&body).unwrap(),maximum_depth:job.next_depth_demand(&body).unwrap()};
            let(poll,heap)=turn(grant,|effect|job.step(&mut body,effect));let step=settled_result(poll).unwrap();assert!(step.progress().fits(grant));assert_ne!(step.progress(),Default::default(),"turn {turns} stalled under {grant:?}");assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));turns+=1;assert!(turns<=limit,"compaction exceeded {limit} turns");
        }
        assert!(!body.surfaces.is_live(surface));assert_eq!(job.freed().freed_surfaces,1);
    }
}
