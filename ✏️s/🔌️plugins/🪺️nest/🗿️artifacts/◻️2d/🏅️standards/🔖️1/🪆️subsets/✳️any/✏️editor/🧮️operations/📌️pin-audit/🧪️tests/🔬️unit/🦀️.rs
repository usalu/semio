//! 🧪️ Exact admission against committed and displayed placements.

use super::*;
use semio_s_plugin_nest_engine::planar::{Contour, Hold, PlanarPart, PlanarPose, PlanarProblem, PlanarStock, StockId, ViolationKind};

#[test]
fn refuses_any_conflict_from_adopting_preview_poses_and_preserves_unrelated_conflicts() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/frames.json")).unwrap();
    let problem = PlanarProblem {
        parts: vec![PlanarPart { outline: Contour::rectangle(10.0, 10.0), quantity: 3, ..Default::default() }],
        stock: vec![PlanarStock::rectangle(90.0, 45.0)], rules: Default::default(),
    };
    let auditor = Arc::new(Auditor::new(&problem));
    for case in cases.as_array().unwrap() {
        let rows = |name| case[name].as_array().unwrap().iter().map(|row| PlanarPlacement {
            instance: InstanceId::new(0, row[0].as_u64().unwrap() as u32),
            stock: StockId::new(0, 0), pose: PlanarPose { x: row[1].as_f64().unwrap(), ..Default::default() },
            hold: if name == "adopted" { Hold::Pinned } else { Hold::Free },
        }).collect::<Vec<_>>();
        for budget in [1, 2, 7] {
            let mut proof = PinAudit::new(Arc::clone(&auditor), rows("committed"), rows("displayed"), rows("adopted"));
            assert_eq!(proof.advance(0), 0);
            let mut spent = 0;
            while proof.verdict().is_none() {
                let step = proof.advance(budget);
                assert!((1..=budget).contains(&step));
                spent += step;
                assert!(spent < 50_000);
            }
            assert_eq!(proof.advance(1), 0);
            let expected = case["expected"].as_str().unwrap();
            match proof.verdict().unwrap() {
                PinAuditVerdict::Accepted => assert_eq!(expected, "accepted", "{case}"),
                PinAuditVerdict::Refused { frame, violation } => {
                    let frame = match frame { PinFrame::Committed => "committed", PinFrame::Displayed => "displayed" };
                    assert_eq!(expected, frame, "{case}");
                    assert_eq!(violation.kind, ViolationKind::Overlap);
                }
            }
        }
    }
}

#[test]
fn pin_input_audits_only_adopted_geometry_and_refuses_a_misaddressed_copy() {
    use crate::schema::snapshot::{Nest2dPose, Nest2dPlacement};
    use semio_s_artifact_nest_2d_mut_any::standards::v1::subsets::any::schema::mutations::change_copy_states::{ChangeCopyStates, CopyState2d, CopyStateChange};

    let mut document = crate::examples::cabinet_panels::document();
    let before = Nest2dPlacement {
        part_id: document.parts[0].id.clone(), copy: 0, stock_id: document.stock[0].id.clone(), stock_copy: 0,
        pose: Nest2dPose { x: 10.0, y: 10.0, angle: 0.0, mirrored: false }, pinned: false,
    };
    document.placements = vec![before.clone()];
    let document = Arc::new(document);
    let batch = |replacement| ChangeCopyStates {
        changes: vec![CopyStateChange { key: before.key(), expected: CopyState2d::Placed { placement: before.clone() }, replacement }],
        part_sources: None, stock_sources: None, packing_source: None,
    };
    let finish = |mut input: PinAuditInput| loop {
        if let Some(result) = input.advance(1).unwrap() { break result; }
    };
    let unchanged = Nest2dPlacement { pinned: true, ..before.clone() };
    let (_, rows) = finish(PinAuditInput::new(Arc::clone(&document), vec![before.clone()], batch(CopyState2d::Placed { placement: unchanged })));
    assert!(!rows.has_adoptions());
    let mut moved = Nest2dPlacement { pinned: true, ..before.clone() };
    moved.pose.x += 1.0;
    let (_, rows) = finish(PinAuditInput::new(Arc::clone(&document), vec![moved.clone()], batch(CopyState2d::Placed { placement: moved.clone() })));
    assert!(rows.has_adoptions());
    moved.copy += 1;
    let mut mismatched = PinAuditInput::new(document, vec![before.clone()], batch(CopyState2d::Placed { placement: moved }));
    assert!(matches!(mismatched.advance(1), Err(PinAuditInputError::Misaddressed(key)) if key == before.key()));
}

#[test]
fn the_complete_pin_proof_emits_a_frozen_source_guard_only_after_both_layouts_pass() {
    use crate::schema::snapshot::{packing_source, Nest2dContour, Nest2dLineSegment, Nest2dPart, Nest2dPlacement, Nest2dPose, Nest2dRectangle, Nest2dSegment, Nest2dSnapshot, Nest2dStock, Nest2dStockOutline};
    use semio_s_artifact_nest_2d_mut_any::standards::v1::subsets::any::schema::mutations::change_copy_states::{CopyState2d, CopyStateChange};
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/frames.json")).unwrap();
    let part = Nest2dPart { id: "part".into(), quantity: 3, outline: Nest2dContour { start: [0.0, 0.0],
        segments: [[10.0, 0.0], [10.0, 10.0], [0.0, 10.0]].into_iter().map(|to| Nest2dSegment::Line(Nest2dLineSegment { to })).collect() }, ..Default::default() };
    let stock = Nest2dStock { id: "sheet".into(), quantity: 1, outline: Nest2dStockOutline::Rectangle(Nest2dRectangle { width: 90.0, height: 45.0 }), ..Default::default() };
    for case in cases.as_array().unwrap() {
        let rows = |name| case[name].as_array().unwrap().iter().map(|row| Nest2dPlacement {
            part_id: part.id.clone(), copy: row[0].as_u64().unwrap() as u32, stock_id: stock.id.clone(), stock_copy: 0,
            pose: Nest2dPose { x: row[1].as_f64().unwrap(), y: 0.0, angle: 0.0, mirrored: false }, pinned: name == "adopted",
        }).collect::<Vec<_>>();
        let source = Arc::new(Nest2dSnapshot { parts: vec![part.clone()], stock: vec![stock.clone()], placements: rows("committed"), ..Default::default() });
        let changes = rows("adopted").into_iter().map(|placement| {
            let expected = source.placements.iter().find(|row| row.key() == placement.key()).cloned()
                .map_or(CopyState2d::Waiting, |placement| CopyState2d::Placed { placement });
            CopyStateChange { key: placement.key(), expected, replacement: CopyState2d::Placed { placement } }
        }).collect();
        let batch = crate::operations::copy_state_batch(&source, changes);
        let mut work = PinValidation::new(Arc::clone(&source), rows("displayed"), batch);
        assert!(work.advance(0).unwrap().is_none());
        let outcome = loop { if let Some(outcome) = work.advance(3).unwrap() { break outcome } };
        let expected = case["expected"].as_str().unwrap();
        match outcome {
            PinValidationOutcome::Accepted(batch) => {
                assert_eq!(expected, "accepted");
                assert_eq!(batch.packing_source, (!rows("adopted").is_empty()).then(|| packing_source(&source)));
                if batch.packing_source.is_some() {
                    use crate::mutations::Nest2dMutation;
                    use semio_os_kernel::{ColdMutationKind, MutationAdmission};
                    let mut peer = source.as_ref().clone();
                    peer.rules.spacing += 1.0;
                    let admitted = <_ as ColdMutationKind<Nest2dSnapshot, Nest2dMutation>>::diff(&batch, &peer).admit();
                    assert!(matches!(admitted, MutationAdmission::Refused(_)));
                }
            }
            PinValidationOutcome::Refused { frame, violation } => {
                assert_eq!(expected, match frame { PinFrame::Committed => "committed", PinFrame::Displayed => "displayed" });
                assert_eq!(violation.kind, ViolationKind::Overlap);
            }
        }
        assert!(work.advance(1).unwrap().is_none());
    }
}
