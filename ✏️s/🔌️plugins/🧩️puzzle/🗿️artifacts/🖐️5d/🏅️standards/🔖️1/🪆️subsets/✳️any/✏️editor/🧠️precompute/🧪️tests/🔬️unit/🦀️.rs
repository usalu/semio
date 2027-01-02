use semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES;
use semio_framework_tool_run::{ToolRunIdentity, ToolRunTick, ToolRunTraceOp, ToolRunTracePage, ToolRunTraceSubject, ToolRunVerdict};
#[allow(unused_imports)]
use crate::editor::puzzle5d::view::engine_grip_kind;
#[allow(unused_imports)]
use crate::editor::puzzle5d::config::Puzzle5dConfig;
#[allow(unused_imports)]
use crate::editor::puzzle5d::precompute::geometry::Puzzle5dPointGrid;
#[allow(unused_imports)]
use crate::editor::puzzle5d::entities::{collect_mesh_urls, grips_from_templates, puzzle5d_grip_full_id, resolve_part_mesh_url, world_grip_position, Puzzle5dDocument, Puzzle5dFastener, Puzzle5dGrip, Puzzle5dGrip2d, Puzzle5dGrip3d, Puzzle5dPart, Puzzle5dPart2d, Puzzle5dPart3d, PUZZLE5D_BOARD_PLACEMENT_GAP, PUZZLE5D_DEFAULT_PART_RADIUS, PUZZLE5D_FALLBACK_MESH_KIND};
#[allow(unused_imports)]
use crate::standards::v1::subsets::any::schema::play_snapshot::Puzzle5dPlaySnapshot;
#[allow(unused_imports)]
use crate::standards::v1::subsets::any::schema::mutations::{connect_grips, create_part, Puzzle5dMutation};
#[allow(unused_imports)]
use crate::puzzle_job::JobTurn;
#[allow(unused_imports)]
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, JobOutcomeBorrow, StepBudget, StepContext};
use semio_framework_job_payload::{RetainedJobPayload};
#[allow(unused_imports)]
use semio_plugin::{Fault, ToolRunJob};
#[allow(unused_imports)]
use semio_framework_tool_run::TOOL_RUN_TRACE_PAGE_OPS_MAX;
#[allow(unused_imports)]
use semio_s_artifact_puzzle_3d_editor_config::Puzzle3dConfig;
#[allow(unused_imports)]
use semio_s_artifact_puzzle_3d_editor_modes::windows::main as world3d;
#[allow(unused_imports)]
use semio_s_artifact_puzzle_3d_editor::puzzle3d_scene_snapshot_from_document;
#[allow(unused_imports)]
use {semio_s_artifact_puzzle_3d_mutations_vortex::connect_vortices::mutation::ConnectVortices, semio_s_artifact_puzzle_3d_mutations::Puzzle3dMutation};
#[allow(unused_imports)]
use semio_s_artifact_puzzle_3d_model::BrushPreviewState;
#[allow(unused_imports)]
use {semio_s_artifact_puzzle_3d_model::Puzzle3dAttraction, semio_s_artifact_puzzle_3d_model::Puzzle3dCatalogObjectKind, semio_s_artifact_puzzle_3d_model::Puzzle3dCatalogVortexKind, semio_s_artifact_puzzle_3d_model::Puzzle3dCatalogVortexTemplate, semio_s_artifact_puzzle_3d_model::Puzzle3dKindCatalogs, semio_s_artifact_puzzle_3d_model::Puzzle3dMeta, semio_s_artifact_puzzle_3d_model::Puzzle3dObject, semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dPlaySnapshot, semio_s_artifact_puzzle_3d_model::Puzzle3dRepresentation, semio_s_artifact_puzzle_3d_model::Puzzle3dScale, semio_s_artifact_puzzle_3d_model::snapshot::Puzzle3dSnapshot, semio_s_artifact_puzzle_3d_model::Puzzle3dVortex, semio_s_artifact_puzzle_3d_model::PUZZLE_3D_SCHEMA};
#[allow(unused_imports)]
use std::collections::{HashMap, VecDeque};
use crate::editor::puzzle5d::precompute::*;
use semio_framework_tool_run::ToolRunId;
use semio_framework_tool_run::ToolRunStep;
use semio_framework_tool_run::ToolRunStepKind;

fn upsert(key: u64) -> ToolRunTraceOp {
    ToolRunTraceOp::Upsert { key, verdict: ToolRunVerdict::Testing, reason: 0, subject: ToolRunTraceSubject::Instance3d { mesh: 1, position: [key as f32, 0.0, 0.0], rotation: [0.0, 0.0, 0.0, 1.0], scale: 1.0 } }
}

/// 📃️ A translated tick too large for one job payload page splits into consecutive ticks that each fit one page,
/// replay every trace record in order, carry the retraction, placements and entities only on the first and the
/// steps and plugin payload only on the last; a tick that fits stays one tick byte for byte.
#[test]
fn a_tick_over_one_payload_page_splits_into_in_order_pages() {
    let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 7 }, [3; 32]);
    let step = ToolRunStep { sequence: 1, kind: ToolRunStepKind::Info, stage: 0, reason: 0, subject: None, repeat: 1, args: Vec::new() };
    let ops: Vec<ToolRunTraceOp> = (0..2_000).map(upsert).collect();
    let tick = ToolRunTick { identity, sequence: 9, progress: None, steps: vec![step.clone()], trace: vec![ToolRunTracePage { identity, page: 0, ops: ops.clone() }], append_ops: vec![vec![1, 2, 3], vec![4]], append_entities: vec![11], retract_to: Some(2), payload: Some(vec![5, 6]),payload_update:Some(semio_framework_tool_run::ToolRunPayloadUpdate::Replace) };
    let whole = tick.encode().expect("whole tick encodes");
    assert!(whole.len() > JOB_PAYLOAD_PAGE_BYTES, "the sample must overflow one page");
    let pages = puzzle5d_planner_tick_pages(tick).expect("split");
    assert!(pages.len() > 1);
    let ticks: Vec<ToolRunTick> = pages.iter().map(|bytes| {
        assert!(bytes.len() <= JOB_PAYLOAD_PAGE_BYTES);
        ToolRunTick::decode(bytes).expect("page decodes")
    }).collect();
    assert_eq!(ticks.iter().flat_map(|tick| tick.trace.iter().flat_map(|page| page.ops.iter().copied())).collect::<Vec<_>>(), ops);
    assert_eq!((ticks[0].append_ops.len(), ticks[0].append_entities.as_slice(), ticks[0].retract_to), (2, &[11][..], Some(2)));
    assert!(ticks[1..].iter().all(|tick| tick.append_ops.is_empty() && tick.append_entities.is_empty() && tick.retract_to.is_none()));
    assert_eq!((ticks.last().expect("last").steps.clone(), ticks.last().expect("last").payload.clone()), (vec![step], Some(vec![5, 6])));
    assert!(ticks[..ticks.len() - 1].iter().all(|tick| tick.steps.is_empty() && tick.payload.is_none()));
    let small = ToolRunTick { identity, sequence: 1, progress: None, steps: Vec::new(), trace: vec![ToolRunTracePage { identity, page: 0, ops: vec![upsert(1)] }], append_ops: Vec::new(), append_entities: Vec::new(), retract_to: None, payload: None,payload_update:None };
    assert_eq!(puzzle5d_planner_tick_pages(small.clone()).expect("small"), vec![small.encode().expect("small encodes")]);
}

#[test]
fn planner_adopts_imported_geometry_with_board_extents_and_connector_identity() {
    use crate::editor::puzzle5d::entities::empty_document;
    use crate::editor::puzzle5d::session::geometry::prepare_block5d_geometry_catalog;
    use semio_framework_pack_json::{JsonMemberPolicy, from_dsl_value, parse};
    use semio_framework_value::ToValue;

    let fixture = parse(include_str!("../../../../../../../../../../../🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json"), JsonMemberPolicy::Reject).unwrap();
    let authored = prepare_block5d_geometry_catalog(&fixture["wire"].to_string()).unwrap();
    let mut document = empty_document();
    document.kind_catalogs = Some(from_dsl_value(&authored.to_value()));
    let index = super::planner_footprint_index(document.kind_catalogs.as_ref(), Some("part-a"));
    assert_eq!(index, 1);
    assert_eq!(super::planner_footprint_index(document.kind_catalogs.as_ref(), Some("unknown")), 0);
    let glyphs = crate::editor::puzzle5d::modes::edit::windows::board2d::board_glyph_catalogs_value(&document);
    let footprint = &glyphs["nodeKinds"][index as usize];
    assert_eq!(footprint["id"].as_str(), Some("part-a"));
    assert_eq!(footprint["width"].as_f64(), Some(48.0));
    assert_eq!(footprint["height"].as_f64(), fixture["placement"]["height"].as_f64());
    let mut host = Puzzle5dPart {
        id: "host".into(), anchor: Default::default(), part_kind: Some("host-kind".into()),
        part_2d: Puzzle5dPart2d { shape: Some("rectangle".into()), width: Some(30.0), height: Some(20.0), ..Default::default() },
        part_3d: Default::default(), grips: Vec::new(),
    };
    host.grips.push(Puzzle5dGrip {
        id: "rim".into(), grip_kind: Some("gk-a".into()),
        grip_2d: Puzzle5dGrip2d { angle: 0.0, ..Default::default() }, grip_3d: Default::default(),
    });
    let mut object = puzzle3d_object(&host, None);
    document.parts.push(host);
    let engine = puzzle3d_kind_catalogs(&document, Some(authored)).expect("geometry catalog projects to the 3D planner");
    let kind = engine.objects.iter().find(|row| row.id == "part-a").expect("engine kind");
    assert_eq!(kind.representations.len(), 1);
    assert_eq!(kind.representations[0].url, fixture["placement"]["meshUrl"].as_str().unwrap());
    object.id = "new".into();
    object.object_kind = Some(kind.id.clone());
    object.orientation = None;
    object.mesh_url = None;
    object.vortices = kind.vortices.iter().map(|grip| Puzzle3dVortex {
        id: grip.id.clone(), vortex_kind: grip.vortex_kind.clone(), label: None, position: grip.point,
        direction: Some(grip.direction), radius: grip.radius, hidden: false, locked: false,
    }).collect();
    let link = ConnectVortices {
        id: "link".into(), attracting: "host:rim".into(), attracted: "new:g-asym".into(), gap: 0.0,
        shift: 0.0, rise: 0.0, rotation: 0.0, turn: 0.0, tilt: 0.0, x: 0.0, y: 0.0, index: None,
    };
    let mut board = Puzzle5dPlannerBoard::new(&document, &[]).unwrap();
    let mesh = fixture["placement"]["meshUrl"].as_str().unwrap();
    let preview = &fixture["placement"]["plannerFootprint"];
    let lane = [PUZZLE5D_FALLBACK_MESH_KIND.into(), "marker".into(), mesh.into(), "/missing.glb".into()];
    board.preview_footprints = super::planner_mesh_footprints(document.kind_catalogs.as_ref(), &lane);
    let slot_shapes = |slots: &[(u32, f64, Option<[f64; 2]>)]| slots.iter().map(|slot| u64::from(slot.0)).collect::<Vec<_>>();
    let expected_slots = |name: &str| preview[name].as_array().unwrap().iter().map(|slot| slot.as_u64().unwrap()).collect::<Vec<_>>();
    assert_eq!(slot_shapes(&board.preview_footprints), expected_slots("previewSlots"));
    let row = &document.kind_catalogs.as_ref().unwrap()["parts"][0];
    let collisions = semio_framework_pack_json::json!({"parts": [row, {"id": "shared", "representations": [{"url": mesh}]}]});
    assert_eq!(slot_shapes(&super::planner_mesh_footprints(Some(&collisions), &lane)), expected_slots("sharedMeshSlots"));
    let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 8 }, [3; 32]);
    let op = ToolRunTraceOp::Upsert { key: 0, verdict: ToolRunVerdict::Testing, reason: 0, subject: ToolRunTraceSubject::Instance3d { mesh: 2, position: [0.0; 3], rotation: [0.0, 0.0, 0.0, 1.0], scale: 1.0 } };
    let tick = ToolRunTick { identity, sequence: 1, progress: None, steps: vec![], trace: vec![ToolRunTracePage { identity, page: 0, ops: vec![op] }], append_ops: vec![], append_entities: vec![], retract_to: None, payload: None, payload_update: None };
    let translated = board.translate(tick).expect("testing candidate reaches the board");
    let center = preview["center"].as_array().unwrap();
    assert!(matches!(translated.trace[0].ops[1],
        ToolRunTraceOp::Upsert { verdict: ToolRunVerdict::Testing, subject: ToolRunTraceSubject::Placement2d { shape: 1, position, .. }, .. }
        if position == [center[0].as_f64().unwrap() as f32, center[1].as_f64().unwrap() as f32]));
    let (placed, _) = board.adopt(&object, &link).expect("adopt exact catalog geometry");
    assert_eq!(placed.part_2d.shape.as_deref(), Some("rectangle"));
    assert_eq!(placed.part_2d.width.unwrap().to_bits(), (-0.0_f64).to_bits());
    let center = fixture["placement"]["plannerFootprint"]["center"].as_array().unwrap();
    assert_eq!([placed.part_2d.x, placed.part_2d.y], [center[0].as_f64().unwrap(), center[1].as_f64().unwrap()]);
    assert_eq!(placed.part_2d.icon_kind.as_deref(), fixture["placement"]["icon"].as_str());
    assert_eq!(placed.part_3d.mesh_url, None);
    assert_eq!(crate::editor::puzzle5d::entities::resolve_part_mesh_url(&placed, board.catalogs.kind_catalogs.as_ref()).as_deref(), fixture["placement"]["meshUrl"].as_str());
    assert_eq!(placed.part_3d.orientation.unwrap()[2].to_bits(), 0x3fe6_a09e_667f_3bcd);
    assert_eq!(crate::editor::puzzle5d::entities::part_scale_json(&placed), [2.0, 3.0, 4.0]);
    assert_eq!(placed.grips[0].id, fixture["placement"]["gripId"].as_str().unwrap());
    assert_eq!(placed.grips[0].grip_2d.angle, 0.3);
}

#[test]
fn planner_projection_keeps_only_an_exact_selected_catalog_representation() {
    let fixture: semio_framework_pack_json::Value = semio_framework_pack_json::from_json_str(include_str!("../../../../👁️viewer/🎭️modes/👁️view/🪟️windows/🧊️3d/🧪️tests/🔬️unit/catalog-meshes.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let catalog = &fixture["catalog"];
    let expected = [None, None, None, None, Some("secondary"), None, None, None];
    for (row, expected) in fixture["parts"].as_array().unwrap().iter().zip(expected) {
        let part: Puzzle5dPart = semio_framework_pack_json::from_json_str(&row.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        assert_eq!(puzzle3d_object(&part, Some(catalog)).representation_id.as_deref(), expected);
    }
    let mut ambiguous = catalog.clone();
    let row = ambiguous["parts"][0]["representations"][2].clone();
    ambiguous["parts"][0]["representations"].as_array_mut().unwrap().push(row);
    let part: Puzzle5dPart = semio_framework_pack_json::from_json_str(&fixture["parts"][4].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(puzzle3d_object(&part, Some(&ambiguous)).representation_id, None);
    let mut ambiguous_kind = catalog.clone();
    let kind = ambiguous_kind["parts"][0].clone();
    ambiguous_kind["parts"].as_array_mut().unwrap().push(kind);
    assert_eq!(puzzle3d_object(&part, Some(&ambiguous_kind)).representation_id, None);
}
