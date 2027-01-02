use super::*;
use semio_framework_value_ordered::ordered::SharedOwner;
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};

fn fixture()->serde_json::Value{serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap()}
fn cases()->serde_json::Value{serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🏠️local-interaction/🔣️.json")).unwrap()}
fn grant(cursor:&LocalInteractionRootUpdate,bytes:usize)->RetainedCloneGrant{RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:bytes.max(cursor.next_copy_byte_demand().unwrap()),maximum_capacity_bytes:cursor.next_capacity_byte_demand(bytes).unwrap(),maximum_release_bytes:cursor.next_release_byte_demand().unwrap(),maximum_depth:cursor.next_depth_demand().unwrap()}}
fn account(step:RetainedCloneStep,grant:RetainedCloneGrant,work:LocalInteractionWork)->usize{let progress=step.progress();assert!(progress.fits(grant));assert!(progress.copied_items<=1);assert!(progress.copied_bytes<=grant.maximum_copy_bytes);if work==LocalInteractionWork::Retirement{progress.copied_bytes}else{0}}
use super::retained_root_tests::drove;
fn advance(cursor:&mut LocalInteractionRootUpdate,bytes:usize)->(RetainedCloneStep,usize){
    let grant=grant(cursor,bytes);let work=cursor.work_kind();let(step,(birth,free))=drove(grant,|effect|cursor.advance(effect));let step=step.result.unwrap();let progress=step.progress();assert_eq!(birth,progress.retained_capacity_bytes);assert_eq!(free,progress.released_bytes);let retired=account(step,grant,work);(step,retired)
}
fn admit_candidate(root:&LocalInteractionRoot,domain:SharedOwner<String>,patch:LocalInteractionRootPatch)->LocalInteractionRootUpdate {
    let mut original=Some(root.clone());let mut baseline=Some(root.clone());let mut key=Some(domain);let mut patch=Some(patch);let mut output=None;
    let d=LocalInteractionRoot::patch_admission_demand();
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:d.depth};
    if !root.selection.is_empty()||!root.active_mode.is_empty()||!root.active_granularity.is_empty() {
        let saved=baseline.take();baseline=Some(LocalInteractionRoot::default());
        let(step,(birth,free))=drove(grant,|effect|LocalInteractionRoot::admit_domain_patch(&mut original,&mut baseline,&mut key,&mut patch,&mut output,effect));
        assert!(step.result.is_err());assert!(original.is_some()&&baseline.is_some()&&key.is_some()&&patch.is_some()&&output.is_none());assert_eq!((birth,free),(0,0));
        retire(baseline.take().unwrap().retire(),4096);baseline=saved;
    }
    let missing=key.take();
    let(step,(birth,free))=drove(grant,|effect|LocalInteractionRoot::admit_domain_patch(&mut original,&mut baseline,&mut key,&mut patch,&mut output,effect));
    assert!(step.result.is_err());assert!(original.is_some()&&baseline.is_some()&&patch.is_some()&&output.is_none());assert_eq!((birth,free),(0,0));key=missing;
    for denied in [RetainedCloneGrant{maximum_items:0,..grant},RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-1,..grant}] {
        let(step,(birth,free))=drove(denied,|effect|LocalInteractionRoot::admit_domain_patch(&mut original,&mut baseline,&mut key,&mut patch,&mut output,effect));
        assert_eq!(step.result.unwrap().progress(),RetainedCloneProgress::default());
        assert!(original.is_some()&&baseline.is_some()&&key.is_some()&&patch.is_some()&&output.is_none());assert_eq!((birth,free),(0,0));
    }
    let(step,(birth,free))=drove(grant,|effect|LocalInteractionRoot::admit_domain_patch(&mut original,&mut baseline,&mut key,&mut patch,&mut output,effect));
    assert!(matches!(step.result.unwrap(),RetainedCloneStep::Complete(_)));assert!(original.is_none()&&baseline.is_none()&&key.is_none()&&patch.is_none());assert_eq!((birth,free),(0,0));output.unwrap()
}
fn inspect_candidate(cursor:&LocalInteractionRootUpdate) {
    let OwnerState::Running(state)=&*cursor.owned else{panic!("candidate state")};
    let root=state.candidate.as_ref().unwrap();let expected=root.selection.entry_at_rank(0).map(|(key,value)|(key.as_str(),value));
    let (d,work)=LocalInteractionRootUpdate::selection_row_demand();
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:d.depth};
    let denied=RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-1,..grant};
    let (step,(birth,free))=drove(denied,|effect|{let before=effect.performed_work();assert!(cursor.selection_row_at_rank(0,effect).unwrap().is_none());semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:effect.performed_work()-before})});
    assert_eq!(step.result.unwrap().progress(),RetainedCloneProgress::default());assert_eq!((birth,free),(0,0));
    let(step,(birth,free))=drove(grant,|effect|{let before=effect.performed_work();let(actual,progress)=cursor.selection_row_at_rank(0,effect).unwrap().unwrap();assert_eq!(actual,expected);semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(progress)),work:effect.performed_work()-before})});
    assert!(step.work>=u128::from(work));assert!(matches!(step.result.unwrap(),RetainedCloneStep::Complete(_)));assert_eq!((birth,free),(0,0));
}
fn take_candidate(cursor:&mut LocalInteractionRootUpdate)->LocalInteractionRoot {
    let d=LocalInteractionRootUpdate::take_demand();
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:d.depth};
    let mut result=None;
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let(step,(birth,free))=drove(grant,|effect|cursor.take_into(&mut result,effect));
            assert!(step.result.is_err());assert!(result.is_none());assert_eq!((birth,free),(0,0));
        }).join().unwrap();
    });
    for denied in [RetainedCloneGrant{maximum_items:0,..grant},RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-1,..grant}] {
        let(step,(birth,free))=drove(denied,|effect|cursor.take_into(&mut result,effect));
        assert_eq!(step.result.unwrap().progress(),RetainedCloneProgress::default()); assert!(result.is_none()); assert_eq!((birth,free),(0,0));
    }
    let(step,(birth,free))=drove(grant,|effect|cursor.take_into(&mut result,effect));
    assert!(matches!(step.result.unwrap(),RetainedCloneStep::Complete(_))); assert_eq!((birth,free),(0,0)); result.unwrap()
}
fn close(mut cursor:LocalInteractionRootUpdate,bytes:usize)->usize{
    cursor.begin_close().unwrap();let mut released=0;
    for _ in 0..500000{if cursor.terminal_is_empty(){return released;}let grant=grant(&cursor,bytes);let(step,(birth,free))=drove(grant,|effect|cursor.close_step(effect));let step=step.result.unwrap();let progress=step.progress();assert_eq!(birth,progress.retained_capacity_bytes);assert_eq!(free,progress.released_bytes);released+=account(step,grant,LocalInteractionWork::Retirement);}
    panic!("update owner failed to reach exact terminal")
}
fn retire(cursor:Result<semio_framework_value::retirement::controlled::ControlledRetirement<LocalInteractionRoot>,(semio_framework_value::ValueError,LocalInteractionRoot)>,bytes:usize)->usize{super::retained_root_tests::drain(cursor,bytes)}

#[test]
fn local_interaction_retained_update_three_fields_are_atomic_and_exact() {
    fn supports_paid_root<T:semio_framework_value::retained_clone::RetainedClone>(){}
    supports_paid_root::<LocalInteractionRoot>();
    let fixture = fixture(); let cases = cases();
    assert_eq!(fixture["completedSelectionRowBorrowsOriginal"],true); assert_eq!(fixture["deniedSelectionRowLeavesCandidate"],true); assert_eq!(fixture["deniedAdmissionPreservesOriginalOwners"],true); assert_eq!(fixture["candidateHandoffRequiresOriginalSource"],true); assert_eq!(fixture["deniedHandoffLeavesOutputEmpty"],true);
    for name in fixture["cases"].as_array().unwrap() {
        let case = cases["cases"].as_array().unwrap().iter().find(|row| &row["id"] == name).unwrap();
        for bytes in [1, 64, 4096] {
            let root = LocalInteractionRoot::from_cold(from_json(case["before"].clone()));
            let patch = LocalInteractionRootPatch::from_cold(from_json(case["restore"]["domains"]["graph"].clone()));
            let pointer = patch.selection().map(SharedOwner::as_ptr);
            let mut update = admit_candidate(&root,SharedOwner::from_cold("graph".into()),patch);
            let admitted=grant(&update,bytes);assert_eq!(drove(RetainedCloneGrant {maximum_items:0,..admitted},|effect|update.advance(effect)).0.result.unwrap().progress(),semio_framework_value::retained_clone::RetainedCloneProgress::default());
            let(denied,(birth,free))=drove(RetainedCloneGrant {maximum_items:1,..Default::default()},|effect|update.advance(effect));assert_eq!(denied.result.unwrap_err().into_value_error().kind,semio_framework_value::ValueRefusalKind::DepthLimit);assert_eq!((birth,free),(0,0));
            advance(&mut update,bytes);
            std::thread::scope(|scope| {
                scope.spawn(|| {
                    let foreign=grant(&update,bytes);
                    let (step,(birth,free))=drove(foreign,|effect|update.advance(effect));
                    assert!(step.result.is_err()); assert_eq!((birth,free),(0,0));
                }).join().unwrap();
            });
            for _ in 0..10_000 {
                if update.is_complete() { break; }
                assert!(!update.is_complete());
                advance(&mut update,bytes);
                assert_eq!(dsl_to_json(&semio_framework_value::ToValue::to_value(&root)), case["before"]);
            }
            assert!(update.is_complete());
            inspect_candidate(&update);
            let result = take_candidate(&mut update);
            assert_eq!(dsl_to_json(&semio_framework_value::ToValue::to_value(&result)), case["expected"]);
            if let Some(pointer) = pointer { assert_eq!(result.selection().get("graph").unwrap() as *const _, pointer); }
            close(update, bytes); retire(root.retire(), bytes); retire(result.retire(), bytes);
        }
    }
}

#[test]
fn local_interaction_retained_update_every_cancel_frontier_retires_exact_owners() {
    let fixture = fixture(); let cases = cases();
    let case = cases["cases"].as_array().unwrap().iter().find(|row| row["id"] == fixture["cancelSourceCase"]).unwrap();
    for bytes in [1, 64, 4096] {
        let mut last_cut = false; let mut adopted = false;
        for cut in 0..10_000 {
            let root = LocalInteractionRoot::from_cold(from_json(case["before"].clone()));
            let patch = LocalInteractionRootPatch::from_cold(from_json(case["restore"]["domains"]["graph"].clone()));
            let mut update = admit_candidate(&root,SharedOwner::from_cold("graph".into()),patch);
            let mut released = retire(root.retire(), bytes);
            for _ in 0..cut { released += advance(&mut update,bytes).1; }
            if update.is_complete() { last_cut = true; }
            update.begin_close().unwrap();
            let mut denied_output=None;let d=LocalInteractionRootUpdate::take_demand();
            let no_candidate=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:d.depth};
            let (denied,(birth,free))=drove(no_candidate,|effect|update.take_into(&mut denied_output,effect));
            assert!(denied_output.is_none());assert!(denied.result.is_err()||denied.result.unwrap().progress()==RetainedCloneProgress::default());assert_eq!((birth,free),(0,0));
            released += close(update, bytes);
            let (owned, domain) = (fixture["cancelOwnedKeyBytes"].as_u64().unwrap(), fixture["cancelDomainKeyBytes"].as_u64().unwrap());
            if released as u64 == owned + domain { adopted = true; } else { assert!(!adopted && released as u64 == owned, "cut {cut}, grant {bytes}"); }
            if last_cut { break; }
        }
        assert!(last_cut && adopted);
    }
}

#[test]
fn local_interaction_retained_update_long_keys_are_compared_under_each_byte_grant() {
    let fixture = fixture(); let cases = cases();
    let state: LocalInteractionState = from_json(cases["cases"].as_array().unwrap().iter().find(|row| row["id"] == fixture["largeSourceCase"]).unwrap()["expected"].clone());
    for bytes in [1, 64, 4096] {
        let domain = SharedOwner::from_cold(state.selection.first_key_value().unwrap().0.clone());
        let key_bytes = domain.len(); assert!(key_bytes > 4096);
        let root = LocalInteractionRoot::from_cold(state.clone());
        let patch = LocalInteractionRootPatch::from_cold(LocalInteractionDomainPatch { selection: None, active_mode: None, active_granularity: None });
        let mut update = admit_candidate(&root,domain,patch);
        let mut compared = 0;
        for _ in 0..500_000 {
            if update.is_complete() { break; }
            let work=update.work_kind();let(step,_)=advance(&mut update,bytes);
            if work==LocalInteractionWork::Comparison{compared+=step.progress().copied_bytes;}
        }
        assert!(update.is_complete()); assert!(compared >= 2 * key_bytes);
        let result = take_candidate(&mut update); assert!(result.selection().is_empty());
        close(update, bytes); retire(root.retire(), bytes); retire(result.retire(), bytes);
    }
}

#[test]
fn single_selection_predicate_is_bounded_and_preserves_candidate() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/single-selection.json")).unwrap();
    let root=LocalInteractionRoot::from_cold(from_json(fixture["before"].clone()));
    let patch=LocalInteractionRootPatch::from_cold(from_json(fixture["patch"].clone()));
    let mut update=admit_candidate(&root,SharedOwner::from_cold("ifc".into()),patch);
    let(d,work)=LocalInteractionRootUpdate::single_selection_demand();
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:d.depth};
    let(step,(birth,free))=drove(grant,|effect|{let before=effect.performed_work();assert!(update.single_selection_matches(0,"ifc","entity","ifc-1",effect).is_err());semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:effect.performed_work()-before})});
    assert_eq!(step.result.unwrap().progress(),RetainedCloneProgress::default());assert_eq!((birth,free),(0,0));
    for _ in 0..100_000 {if update.is_complete(){break;}advance(&mut update,4096);}
    assert!(update.is_complete());
    std::thread::scope(|scope|{let foreign_update=&mut update;scope.spawn(move ||{let(step,(birth,free))=drove(grant,|effect|{let before=effect.performed_work();assert!(foreign_update.single_selection_matches(0,"ifc","entity","ifc-1",effect).is_err());semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:effect.performed_work()-before})});assert_eq!(step.result.unwrap().progress(),RetainedCloneProgress::default());assert_eq!((birth,free),(0,0));}).join().unwrap();});
    for row in fixture["checks"].as_array().unwrap(){
        let domain=row["domain"].as_str().unwrap();let granularity=row["granularity"].as_str().unwrap();let id=row["id"].as_str().unwrap();
        let denied=RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-1,..grant};
        let(step,(birth,free))=drove(denied,|effect|{let before=effect.performed_work();assert!(update.single_selection_matches(0,domain,granularity,id,effect).unwrap().is_none());semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:effect.performed_work()-before})});
        assert_eq!(step.result.unwrap().progress(),RetainedCloneProgress::default());assert_eq!((birth,free),(0,0));
        let(step,(birth,free))=drove(grant,|effect|{let before=effect.performed_work();let(actual,progress)=update.single_selection_matches(0,domain,granularity,id,effect).unwrap().unwrap();assert_eq!(actual,row["expected"].as_bool().unwrap());semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(progress)),work:effect.performed_work()-before})});
        assert!(step.work>=u128::from(work));assert!(matches!(step.result.unwrap(),RetainedCloneStep::Complete(_)));assert_eq!((birth,free),(0,0));
    }
    let candidate=take_candidate(&mut update);close(update,4096);retire(candidate.retire(),4096);
    let patch=LocalInteractionRootPatch::from_cold(from_json(fixture["patchRestored"].clone()));
    let missing_root=LocalInteractionRoot::from_cold(from_json(fixture["baselineMissing"].clone()));
    let mut second=admit_candidate(&missing_root,SharedOwner::from_cold("ifc".into()),patch);
    for _ in 0..100_000 {if second.is_complete(){break;}advance(&mut second,4096);}assert!(second.is_complete());
    let(step,(birth,free))=drove(grant,|effect|{let before=effect.performed_work();let(actual,progress)=second.single_selection_matches(0,"ifc","entity","ifc-18446744073709551615",effect).unwrap().unwrap();assert!(!actual);semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(progress)),work:effect.performed_work()-before})});
    assert!(matches!(step.result.unwrap(),RetainedCloneStep::Complete(_)));assert_eq!((birth,free),(0,0));
    let candidate=take_candidate(&mut second);close(second,4096);retire(missing_root.retire(),4096);retire(root.retire(),4096);retire(candidate.retire(),4096);
}
