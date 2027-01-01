use crate::standards::v1::subsets::any::schema::inferences::flat_position::flatten_snapshot;
use crate::Puzzle5dSnapshot;
#[allow(unused_imports)]
use ::semio_framework_schema::ArtifactSchema;
#[allow(unused_imports)]
use std::collections::BTreeMap;

use crate::standards::v1::subsets::any::schema::inferences::*;
use crate::standards::v1::subsets::any::schema::document_records::Puzzle5dFastener;
use semio_s_artifact_puzzle_5d_document_records::standards::v1::subsets::any::schema::document_records::Puzzle5dGrip;
use semio_s_artifact_puzzle_5d_document_records::standards::v1::subsets::any::schema::document_records::Puzzle5dGrip2d;
use semio_s_artifact_puzzle_5d_document_records::standards::v1::subsets::any::schema::document_records::Puzzle5dGrip3d;
use semio_s_artifact_puzzle_5d_document_records::standards::v1::subsets::any::schema::document_records::Puzzle5dMeta;
use semio_s_artifact_puzzle_5d_document_records::standards::v1::subsets::any::schema::document_records::Puzzle5dPart;
use semio_s_artifact_puzzle_5d_document_records::standards::v1::subsets::any::schema::document_records::Puzzle5dPart2d;
use semio_s_artifact_puzzle_5d_document_records::standards::v1::subsets::any::schema::document_records::Puzzle5dPart3d;
use semio_s_artifact_puzzle_5d_document_records::standards::v1::subsets::any::schema::document_records::Puzzle5dPartAnchor;
use protocol::Inference;

//#region 🧸️Fixtures
fn chain_snapshot() -> Puzzle5dSnapshot {
    let parent = Puzzle5dPart {
        id: "p".into(),
        part_kind: None,
        anchor: Puzzle5dPartAnchor::Fixed,
        part_2d: Puzzle5dPart2d { x: 10.0, y: 20.0, shape: None, radius: None, width: None, height: None, text: None, icon_kind: None, hidden: None, locked: None },
        part_3d: Puzzle5dPart3d { origin: [0.0, 0.0, 0.0], mesh_url: None, representation_id: None, orientation: Some([0.0, 0.0, 0.0, 1.0]), scale: None, label: None },
        grips: vec![Puzzle5dGrip {
            id: "top".into(),
            grip_kind: None,
            grip_2d: Puzzle5dGrip2d { angle: 0.0, grip_kind: None, radius: None },
            grip_3d: Puzzle5dGrip3d { position: [0.0, 0.0, 1.0], direction: Some([0.0, 0.0, 1.0]), radius: None, label: None },
        }],
    };
    let child = Puzzle5dPart {
        id: "c".into(),
        part_kind: None,
        anchor: Puzzle5dPartAnchor::Derived,
        part_2d: Puzzle5dPart2d { x: 0.0, y: 0.0, shape: None, radius: None, width: None, height: None, text: None, icon_kind: None, hidden: None, locked: None },
        part_3d: Puzzle5dPart3d { origin: [0.0, 0.0, 0.0], mesh_url: None, representation_id: None, orientation: Some([0.0, 0.0, 0.0, 1.0]), scale: None, label: None },
        grips: vec![Puzzle5dGrip {
            id: "bottom".into(),
            grip_kind: None,
            grip_2d: Puzzle5dGrip2d { angle: 0.0, grip_kind: None, radius: None },
            grip_3d: Puzzle5dGrip3d { position: [0.0, 0.0, -1.0], direction: Some([0.0, 0.0, -1.0]), radius: None, label: None },
        }],
    };
    let fastener = Puzzle5dFastener { id: "f".into(), source: "p:top".into(), target: "c:bottom".into(), fastener_kind: None, gap: 0.0, shift: 0.0, rise: 0.0, rotation: 0.0, turn: 0.0, tilt: 0.0, x: 1.5, y: 2.5 };
    Puzzle5dSnapshot {
        schema: "puzzle.5d".into(),
        domain: "architecture".into(),
        label: None,
        meta: Puzzle5dMeta::default(),
        kind_catalogs: None,
        kind_catalogs_extra: None,
        kind_compatibility: Vec::new(),
        parts: [parent, child].into_iter().collect(),
        fasteners: vec![fastener],
        target_volumes: Vec::new(),
    }
}
//#endregion 🧸️Fixtures

//#region 🧪️InferenceLaws
#[test]
fn inference_determinism_law() {
    let snapshot = chain_snapshot();
    assert_eq!(Puzzle5dInference::infer(&snapshot).expect("valid materialized inference fixture"), Puzzle5dInference::infer(&snapshot).expect("valid materialized inference fixture"));
}

#[test]
fn inference_default_law() {
    assert_eq!(Puzzle5dInference::infer(&Puzzle5dSnapshot::default()).expect("valid materialized inference fixture"), Puzzle5dInference::default());
}

#[test]
fn inference_matches_flatten_snapshot_directly() {
    let snapshot = chain_snapshot();
    let inferred = Puzzle5dInference::infer(&snapshot).expect("valid materialized inference fixture");
    let direct = flatten_snapshot(&snapshot);
    for (id, pose) in &direct {
        assert_eq!(inferred.flat_positions.get(id), Some(pose), "inference must match flatten_snapshot exactly for {id}");
    }
}
//#endregion 🧪️InferenceLaws
