//! 🧪️ Actual typed Layout JSON receiver under the original Job fixture.
use semio_framework_job::{default_now_us, Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_pack_json::ArtifactCanonicalJsonTree;
use semio_framework_value::{retirement::controlled::ControlledRetirement, RetainedCloneGrant};
use semio_plugin::natural_json::{NaturalJsonAdvance, NaturalJsonOwner};
use semio_s_artifact_layout_layout_model::{snapshot::LayoutSnapshot, validation::retained::natural_json::LayoutGraphValidation};

type Owner = NaturalJsonOwner<LayoutSnapshot, LayoutGraphValidation>;

fn turn_grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 4 << 20, maximum_release_bytes: 4 << 20, maximum_depth: 128 }
}

fn stock() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 128 }
}

#[derive(Clone, Copy)]
enum Case { Valid, Malformed, DuplicateStory, Cancel }

fn run(case: Case) {
    let original = include_bytes!("🗑️generated/layout-en.json");
    assert!(original.len() > 65_536);
    let expected: serde_json::Value = serde_json::from_slice(original).unwrap();
    let bytes = match case {
        Case::Valid | Case::Cancel => original.to_vec(),
        Case::Malformed => original[..original.len() / 2].to_vec(),
        Case::DuplicateStory => {
            let mut altered = expected.clone();
            let stories = altered["stories"].as_array_mut().unwrap();
            assert!(stories.len() >= 2);
            stories[1]["id"] = stories[0]["id"].clone();
            serde_json::to_vec(&altered).unwrap()
        }
    };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(1019), Generation(1), stock(), default_now_us, u64::MAX, u64::MAX);
    caller.retain_dispatch().unwrap();
    let mut owner = Owner::with_owned_bytes_and_budget(bytes, 2 << 20, 64 << 20, |snapshot| snapshot as &dyn ArtifactCanonicalJsonTree, LayoutGraphValidation::default());
    caller.turn(turn_grant(), |cx| {
        cx.admit_supply(Owner::original_binding_demand())?;
        assert!(owner.bind_original_source(cx)?);
        Ok(())
    }).unwrap();
    let mut decoder = caller.receipted_decoder(turn_grant());
    let mut stopped = false;
    let mut refused = false;
    let mut work = 0;
    for step in 0..500_000 {
        if matches!(case, Case::Cancel) && step == 40 {
            assert!(owner.output().is_none());
            caller.cancel().cancel_now();
            stopped = true;
            break;
        }
        if owner.output().is_some() { break; }
        let turn = caller.turn_with_decoder(turn_grant(), &mut decoder, |cx| {
            owner.check_original_source(cx)?;
            if let Some(demand) = owner.next_work_demand()? {
                cx.admit_supply(demand)?;
                if !cx.retained_work_can_enter(demand) { return Ok(NaturalJsonAdvance::Yield); }
            }
            owner.advance_measured(cx)
        });
        match turn {
            Ok(NaturalJsonAdvance::Progress(progress) | NaturalJsonAdvance::Ready(progress)) => work = progress.completed_work_units,
            Ok(NaturalJsonAdvance::Yield) => {},
            Err(_) => { refused = true; break; }
        }
    }
    match case {
        Case::Valid => {
            assert!(!refused);
            let actual = owner.output().expect("actual Layout output");
            assert_eq!(actual.name, expected["name"].as_str().unwrap());
            let stories = expected["stories"].as_array().unwrap();
            assert_eq!(actual.stories.len(), stories.len());
            for (story, wire) in actual.stories.iter().zip(stories) {
                assert_eq!(story.id, wire["id"].as_str().unwrap());
                assert_eq!(story.content, wire["content"].as_str().unwrap());
            }
        },
        Case::Malformed | Case::DuplicateStory => { assert!(refused); assert!(owner.output().is_none()); },
        Case::Cancel => { assert!(stopped && work > 0); assert!(owner.output().is_none()); },
    }
    let mut output = None;
    if matches!(case, Case::Valid) {
        for _ in 0..100_000 {
            if output.is_some() { break; }
            caller.turn_with_decoder(turn_grant(), &mut decoder, |cx| owner.take_output(&mut output, cx)).unwrap();
        }
        assert!(output.is_some());
    }
    owner.begin_close();
    for _ in 0..500_000 {
        if owner.terminal_is_empty() { break; }
        caller.retirement_turn_with_decoder(turn_grant(), &mut decoder, |cx| owner.close_measured(cx)).unwrap();
    }
    assert!(owner.terminal_is_empty());
    caller.close_decoder(&mut decoder, turn_grant());
    if let Some(value) = output {
        let mut retired = ControlledRetirement::new(value).unwrap_or_else(|_| panic!("Layout retirement admission"));
        for _ in 0..500_000 {
            if retired.terminal_is_empty() { break; }
            caller.retirement_turn(turn_grant(), |cx| {
                let body = cx.retained_grant().maximum_copy_bytes;
                semio_framework_job::close_original_effect_step(cx, retired.next_demand(body)?, |effect| retired.step(body, effect))?;
                Ok(())
            }).unwrap();
        }
        assert!(retired.terminal_is_empty());
    }
    caller.retire(stock());
}

#[test] fn valid_real_layout() { run(Case::Valid); }
#[test] fn malformed_json_is_refused() { run(Case::Malformed); }
#[test] fn duplicate_story_graph_is_refused() { run(Case::DuplicateStory); }
#[test] fn partial_receive_is_cancelled_and_closed() { run(Case::Cancel); }
