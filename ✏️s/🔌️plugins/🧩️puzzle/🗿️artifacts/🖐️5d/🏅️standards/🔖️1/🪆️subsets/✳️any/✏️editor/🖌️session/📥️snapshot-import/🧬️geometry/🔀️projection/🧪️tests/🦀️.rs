//! 🧪️ Checks funded row transfer, exact byte ownership and linked identities.

use super::*;
use semio_framework_value::{AuthoringWallet, RetainedCloneGrant, RetainedWorkOutcome, RetainedWorkPoll, retirement::controlled::ControlledRetirement};

fn turn<R>(
    wallet: &mut AuthoringWallet, grant: RetainedCloneGrant,
    run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<R, ValueError>,
) -> Result<R, ValueError> {
    let (turn, _) = wallet.run_settled(grant, 4096, |effect| {
        let result = run(effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    }).unwrap().unwrap();
    turn.result
}

#[test]
fn block5d_geometry_projection_moves_exact_rows_and_withholds_partial_catalogs() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let fixture = semio_framework_pack_json::parse(include_str!("../../../../../../../../../../../../../🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let encoded = fixture["wire"].to_string();
    let expected = super::super::prepare_block5d_geometry_catalog(&encoded).unwrap();
    let grant = RetainedCloneGrant {
        maximum_items: 128, maximum_capacity_bytes: 65_536, maximum_release_bytes: 65_536,
        maximum_copy_bytes: 65_536, maximum_depth: 128,
    };
    let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
    let turns = law["maximumTurns"].as_u64().unwrap();

    for case in law["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut wire: GeometryWire = semio_framework_pack_json::from_json_str(&encoded, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        if name == "duplicateRepresentation" { wire.representations[1].id = wire.representations[0].id.clone(); }
        if name == "missingGripKind" { wire.grips[0].grip_kind = "missing".into(); }
        let url = wire.representations[1].url.as_ref().unwrap().as_ptr();
        let tags = wire.representations[1].tags.as_ptr();
        let attribute_value = wire.representations[1].attributes[0].value.as_ptr();
        let mut input = Some(wire);
        let mut wallet = AuthoringWallet::new(grant, 1 << 26);
        let (projection, progress) = turn(&mut wallet, denied, |effect| GeometryCatalogProjection::admit(&mut input, encoded.len(), effect)).unwrap();
        assert!(projection.is_none());
        assert_eq!(progress, RetainedCloneProgress::default());
        assert_eq!(input.as_ref().unwrap().representations[1].url.as_ref().unwrap().as_ptr(), url);
        let (projection, progress) = turn(&mut wallet, grant, |effect| GeometryCatalogProjection::admit(&mut input, encoded.len(), effect)).unwrap();
        wallet.post(progress).unwrap();
        assert!(input.is_none());
        let mut projection = projection.unwrap();
        assert_eq!(turn(&mut wallet, denied, |effect| projection.step(effect)).unwrap(), RetainedCloneProgress::default());
        let mut output = None;
        let mut error = None;
        for _ in 0..case["cancelAfter"].as_u64().unwrap_or(turns) {
            if projection.ready() { break; }
            if case["cancelWhenRows"] == true && projection.catalog.parts.first().is_some_and(|part| part.representations.len() == 1) {
                break;
            }
            match turn(&mut wallet, grant, |effect| projection.step(effect)) {
                Ok(progress) => wallet.post(progress).unwrap(),
                Err(refusal) => { error = Some(refusal.message); break; }
            }
        }
        let outcome = case["expected"].as_str().unwrap();
        match outcome {
            "ready" => {
                assert!(projection.ready());
                assert_eq!(turn(&mut wallet, denied, |effect| projection.take(&mut output, effect)).unwrap(), RetainedCloneProgress::default());
                assert!(output.is_none());
                let progress = turn(&mut wallet, grant, |effect| projection.take(&mut output, effect)).unwrap();
                wallet.post(progress).unwrap();
                let result = output.as_ref().unwrap();
                assert_eq!(result, &expected);
                assert_eq!(result.parts[0].presentation_2d.as_ref().unwrap().width.unwrap().to_bits(), (-0.0f64).to_bits());
                assert_eq!(result.parts[0].representations[1].url.as_ptr(), url);
                assert_eq!(result.parts[0].representations[1].tags.as_ptr(), tags);
                assert_eq!(result.parts[0].representations[1].attributes[0].value.as_ptr(), attribute_value);
            }
            "cancelled" => {
                if case["cancelWhenRows"] == true {
                    let part = projection.catalog.parts.first().expect("funded partial representation");
                    assert_eq!(part.representations.len(), 1);
                    assert_eq!(part.representations[0].id, "reference");
                    assert!(part.representations[0].attributes.is_empty());
                }
                projection.cancel();
                assert!(!projection.ready());
                assert!(turn(&mut wallet, grant, |effect| projection.take(&mut output, effect)).is_err());
                assert!(output.is_none());
            }
            _ => {
                assert_eq!(error.as_deref(), Some(outcome));
                assert!(!projection.ready());
                assert!(output.is_none());
            }
        }
        let mut retirement = ControlledRetirement::retain((projection, output));
        for _ in 0..turns {
            if retirement.terminal_is_empty() { break; }
            let body = retirement.next_demand(0).unwrap().copy_bytes;
            let (turn, _) = wallet.run_settled(grant, 4096, |effect| retirement.step(body, effect)).unwrap().unwrap();
            wallet.post(turn.result.unwrap().progress()).unwrap();
        }
        assert!(retirement.terminal_is_empty());
    }
}
