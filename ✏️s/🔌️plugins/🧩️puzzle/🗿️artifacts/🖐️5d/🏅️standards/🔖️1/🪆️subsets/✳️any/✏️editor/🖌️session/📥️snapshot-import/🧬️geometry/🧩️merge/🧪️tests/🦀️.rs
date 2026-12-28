//! 🧪️ Exact catalog merge cases exercised through funded work and controlled retirement.

use super::*;
use semio_framework_value::{AuthoringWallet, RetainedCloneGrant, RetainedWorkOutcome, RetainedWorkPoll, retirement::controlled::ControlledRetirement};

fn turn<R>(wallet: &mut AuthoringWallet, grant: RetainedCloneGrant, run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<R, ValueError>) -> Result<R, ValueError> {
    let (turn, _) = wallet.run_settled(grant, 4096, |effect| {
        let result = run(effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    }).unwrap().unwrap();
    turn.result
}

#[test]
fn block5d_geometry_merge_is_atomic_and_uses_bit_exact_identity() {
    let laws: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 128, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_copy_bytes: 65536, maximum_depth: 128 };
    let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
    for law in laws.as_array().unwrap() {
        let mut candidate = Puzzle5dKindCatalogs::default();
        candidate.parts.push(Puzzle5dCatalogPartKind {
            id: "block".into(),
            presentation_2d: Some(crate::standards::v1::subsets::any::schema::document_records::Puzzle5dKindPresentation2d { width: Some(-0.0), ..Default::default() }),
            ..Default::default()
        });
        candidate.grips.push(crate::standards::v1::subsets::any::schema::document_records::Puzzle5dCatalogGripKind { id: "socket".into(), name: "Socket".into(), ..Default::default() });
        let mut base = candidate.clone();
        match law["base"].as_str().unwrap() {
            "unrelated" => { base.parts[0].id = "previous".into(); base.grips[0].id = "prior".into(); }
            "sameGrip" => base.parts.clear(),
            "duplicate" => base.parts.push(candidate.parts[0].clone()),
            _ => {}
        }
        match law["edit"].as_str() {
            Some("signedZero") => base.parts[0].presentation_2d.as_mut().unwrap().width = Some(0.0),
            Some("gripLabel") => base.grips[0].name = "Different".into(),
            _ => {}
        }
        base.ropes.push(crate::standards::v1::subsets::any::schema::document_records::Puzzle5dCatalogRopeKind::default());
        let original_ropes = base.ropes.as_ptr();
        let original_id = candidate.parts[0].id.as_ptr();
        let mut base = Some(base);
        let mut candidate = Some(candidate);
        let mut wallet = AuthoringWallet::new(grant, 1 << 26);
        let (unfunded, progress) = turn(&mut wallet, denied, |effect| GeometryCatalogMerge::admit(&mut base, &mut candidate, effect)).unwrap();
        assert!(unfunded.is_none());
        assert_eq!(progress, Default::default());
        let (admitted, progress) = turn(&mut wallet, grant, |effect| GeometryCatalogMerge::admit(&mut base, &mut candidate, effect)).unwrap();
        wallet.post(progress).unwrap();
        let mut merge = admitted.unwrap();
        let mut output = None;
        assert_eq!(turn(&mut wallet, denied, |effect| merge.step(effect)).unwrap(), Default::default());
        let mut conflict = false;
        for _ in 0..96 {
            if merge.ready() { break; }
            if law["outcome"] == "cancel" && !merge.merged.parts.is_empty() { merge.cancel(); break; }
            match turn(&mut wallet, grant, |effect| merge.step(effect)) {
                Ok(progress) => wallet.post(progress).unwrap(),
                Err(error) => {
                    assert_eq!(error.message, "geometry catalog identity conflicts with the stored catalog");
                    wallet.post(error.retained_progress()).unwrap();
                    conflict = true;
                    break;
                }
            }
        }
        match law["outcome"].as_str().unwrap() {
            "changed" | "unchanged" => {
                let (done, progress) = turn(&mut wallet, grant, |effect| merge.take(&mut output, effect)).unwrap();
                wallet.post(progress).unwrap();
                assert!(done);
                assert_eq!(output.is_some(), law["outcome"] == "changed");
                if let Some(output) = &output {
                    assert_eq!(output.parts.last().unwrap().id.as_ptr(), original_id);
                    assert_eq!(output.parts.last().unwrap().presentation_2d.as_ref().unwrap().width.unwrap().to_bits(), (-0.0f64).to_bits());
                    assert_eq!(output.ropes.as_ptr(), original_ropes);
                    assert_eq!(output.grips.last().unwrap().id, "socket");
                    if law["base"] == "unrelated" {
                        assert_eq!(output.parts[0].id, "previous");
                        assert_eq!(output.grips[0].id, "prior");
                    }
                }
            }
            "conflict" | "cancel" => {
                assert_eq!(conflict, law["outcome"] == "conflict");
                assert!(turn(&mut wallet, grant, |effect| merge.take(&mut output, effect)).is_err());
                assert!(output.is_none());
            }
            _ => unreachable!(),
        }

        let mut owner = ControlledRetirement::retain((merge, output));
        for _ in 0..1024 {
            if owner.terminal_is_empty() { break; }
            let body = owner.next_demand(0).unwrap().copy_bytes;
            let (turn, _) = wallet.run_settled(grant, 4096, |effect| owner.step(body, effect)).unwrap().unwrap();
            wallet.post(turn.result.unwrap().progress()).unwrap();
        }
        assert!(owner.terminal_is_empty());
    }
}
