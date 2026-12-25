//! 🔬️ Preview-window laws — the scene shows every cell's state from the document and the collapse at the exact revision, and the
//! status line stays short enough to admit.

use crate::editor::grid3d::window::Grid3dWindowConfig;
use crate::host::inferences::solve;
use crate::editor::grid3d::modes::edit::windows::preview::*;
use crate::editor::grid3d::modes::edit::tools::fill::{cell_code, code_width, pack_codes, Grid3dFillPayload};
use crate::editor::grid3d::transient::Grid3dTransient;
use crate::schema::scene_internals::volume::CellState;

/// 🏁️ The finished payload of one solve.
fn finished(document: &crate::Grid3dSnapshot, revision: [u8; 32]) -> Grid3dFillPayload {
    let tiles: Vec<String> = document.tiles.iter().map(|tile| tile.id.clone()).collect();
    let solved = solve(document).expect("example solves");
    let mut states = vec![CellState::Masked; (document.width * document.height * document.depth) as usize];
    for row in &solved.assignments {
        states[((row.z * document.height + row.y) * document.width + row.x) as usize] = CellState::Decided(tiles.iter().position(|tile| *tile == row.tile_id).expect("declared tile"));
    }
    let cells = pack_codes(states.iter().map(|state| cell_code(tiles.len(), *state)), code_width(tiles.len()));
    Grid3dFillPayload { source_revision: revision.to_vec(), count: states.len() as u32, decided: solved.assignments.len() as u32, tiles, cells, done: true, ..Default::default() }
}

fn stored(payload: &Grid3dFillPayload) -> Grid3dTransient {
    Grid3dTransient { payload_json: String::from_utf8(payload.encode()).unwrap() }
}

#[test]
fn the_window_kind_is_a_read_only_world3d_surface_on_the_cell_domain() {
    let definition = definition();
    assert_eq!(definition.id, WINDOW_KIND_ID);
    assert!(definition.actions.is_empty());
    assert!(definition.utilities.is_empty());
    assert!(format!("{:?}", definition.interactions).contains("cell"));
}

#[test]
fn every_example_shows_open_cells_before_and_tiles_after_the_collapse() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for document in [crate::examples::blocks::snapshot(), crate::examples::pipes_3d::snapshot()] {
        let config = Grid3dWindowConfig::default();
        let cells = (document.width * document.height * document.depth) as usize;
        let before = scene(&document, &config, &[], None);
        assert_eq!(before.instances_json.matches("\"meshId\"").count(), cells);
        assert!(before.instances_json.contains("open:"));
        let payload = stored_or_live(&stored(&finished(&document, [7; 32])), None, Some(&[7; 32])).expect("the stored result is shown");
        let after = scene(&document, &config, &[], Some(&payload));
        assert!(!after.instances_json.contains("open:"));
        assert!(after.instances_json.contains("tile:"));
        assert!(render(&document, &config, &[], Some(&payload), semio_ui_locale::Locale::En, None).is_ok());
    }
}

#[test]
fn the_status_line_stays_inside_one_ui_text_admission_unit() {
    let document = crate::examples::blocks::snapshot();
    let status = status_json(&document, Some(&finished(&document, [7; 32])));
    assert!(status.len() <= 512, "an oversized status kills the whole surface refresh, not just this field");
    assert!(status.contains("\"state\":\"solved\""));
    assert!(status_json(&document, None).contains("unsolved"));
    assert!(status_json(&document, Some(&Grid3dFillPayload { contradiction: true, ..Default::default() })).contains("contradiction"));
}

/// 🪪️ Shared portable revisions fence every app-local fill result.
#[test]
fn preview_payload_requires_the_exact_render_revision() {
    let fixture: serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../../../../../../🧪️tests/🧫️preview-revisions/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let source: Vec<u8>=serde_json::from_value(case["sourceRevision"].clone()).unwrap();
        let revision: Option<[u8;32]>=serde_json::from_value(case["currentRevision"].clone()).unwrap();
        assert_eq!(source_matches(&source,revision.as_ref()),case["visible"].as_bool().unwrap(),"{}",case["id"]);
    }
}

#[test]
fn a_completed_payload_survives_dismissal_only_at_its_source_revision() {
    let document = crate::examples::blocks::snapshot();
    let transient = stored(&finished(&document, [7; 32]));
    assert!(stored_or_live(&transient, None, Some(&[7; 32])).is_some());
    assert!(stored_or_live(&transient, None, Some(&[8; 32])).is_none());
    assert!(stored_or_live(&transient, None, None).is_none());
    assert!(stored_or_live(&Grid3dTransient::default(), None, Some(&[7; 32])).is_none());
}

/// 📬️ The payload of a large grid, over 64 KiB, still fits the owned completion command.
#[test]
fn a_large_grid_keeps_its_completed_fill_payload() {
    use crate::editor::grid3d::Grid3dEditorCommand;
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️commit-envelope/🔣️.json")).unwrap();
    let count=fixture["count"].as_u64().unwrap() as u32;
    let tiles:Vec<String>=serde_json::from_value(fixture["tiles"].clone()).unwrap();
    let cells=pack_codes((0..count).map(|_|2),code_width(tiles.len()));
    let payload=Grid3dFillPayload{source_revision:serde_json::from_value(fixture["sourceRevision"].clone()).unwrap(),tiles,count,cells,decided:count,done:true,..Default::default()};
    assert_eq!(payload.states().len(),count as usize);
    let bytes=payload.encode();
    assert_eq!(bytes.len(),fixture["expectedPayloadBytes"].as_u64().unwrap() as usize);
    assert!(bytes.len()>65536);
    assert!(bytes.len()<semio_framework_tool_run::ToolRunReceivingLimits::REPORTS.tick.maximum_file_bytes as usize);
    let command=Grid3dEditorCommand::CommitFill{payload_json:String::from_utf8(bytes).unwrap()};
    let encoded=protocol::OpBinary::encode_op(&command).unwrap();
    assert!(encoded.len()<fixture["maximumRawBytes"].as_u64().unwrap() as usize);
    assert_eq!(<Grid3dEditorCommand as protocol::OpBinary>::decode_op(&encoded).unwrap(),command);
    assert_eq!(crate::editor::grid3d::GRID3D_RETAINED_RAW_BYTES,fixture["maximumRawBytes"].as_u64().unwrap() as usize);
    assert_eq!(crate::editor::grid3d::GRID3D_RETAINED_OUTPUT_BYTES,fixture["maximumOutputBytes"].as_u64().unwrap() as usize);
}

/// 🪣️ Both the original run identity and decoded live payload bind a progressive preview.
/// ♻️ Retires the run's cold payload storage so the shared original alias never drops live.
fn retire_payload(run:&mut semio_plugin::ToolRunView){
    use semio_framework_value::retirement::arc_custody::original::SharedOriginalRelease;
    if let Some(storage)=run.payload.take(){if let SharedOriginalRelease::Original(mut original)=storage.retire(){drop(original.take_value());}}
}

/// ♻️ Retires the run's cold shared storages (its provisional entities and payload) so no original alias drops live.
fn retire_run(run:semio_plugin::ToolRunView){
    use semio_framework_value::retirement::arc_custody::original::SharedOriginalRelease;
    let semio_plugin::ToolRunView{provisional_entities,payload,..}=run;
    if let SharedOriginalRelease::Original(mut original)=provisional_entities.retire(){drop(original.take_value());}
    if let Some(storage)=payload{if let SharedOriginalRelease::Original(mut original)=storage.retire(){drop(original.take_value());}}
}

#[test]
fn a_live_preview_cannot_cross_run_or_document_revisions() {
    use semio_framework_tool_run::{ToolRunIdentity,ToolRunId,ToolRunState};
    let identity=ToolRunIdentity::new(ToolRunId{app_instance_id:1,run:1},[7;32]);
    let mut run=semio_plugin::ToolRunView::new("fill",identity,ToolRunState::Running);
    let payload=Grid3dFillPayload{source_revision:vec![7;32],tiles:vec!["air".into()],count:1,cells:pack_codes([2],code_width(1)),decided:1,..Default::default()};
    run.payload=Some(semio_framework_value::factory::SharedOriginalStorage::from_cold(payload.encode()));
    let shown = |run: &semio_plugin::ToolRunView, revision: &[u8;32]| run.payload.as_deref().and_then(|bytes| select_fill_payload(&run.tool_id,run.state,&run.identity.base_revision,std::io::Cursor::new(bytes),Some(revision))).map_or(0, |payload| payload.states().len());
    assert_eq!(shown(&run,&[7;32]),1);
    assert_eq!(shown(&run,&[8;32]),0);
    run.state=ToolRunState::Finalized;
    assert_eq!(shown(&run,&[7;32]),1,"finalize keeps what is shown");
    run.state=ToolRunState::Running;
    run.identity.base_revision=[8;32];
    assert_eq!(shown(&run,&[7;32]),0);
    run.identity=identity;
    retire_payload(&mut run);
    run.payload=Some(semio_framework_value::factory::SharedOriginalStorage::from_cold(Grid3dFillPayload{source_revision:vec![8;32],..payload}.encode()));
    assert_eq!(shown(&run,&[7;32]),0);
    run.state=ToolRunState::Aborted;
    assert_eq!(shown(&run,&[7;32]),0);
    retire_run(run);
}

#[test]
fn a_tick_delta_carries_only_the_changed_cells() {
    let document = crate::examples::blocks::snapshot();
    let painted = scene(&document, &Default::default(), &[], None);
    assert!(painted.instances_delta_json.is_none());
    let delta: serde_json::Value = serde_json::from_str(&instances_delta_json(&document, &painted.instances_json, 7, &[0, 2])).expect("delta parses");
    let ids: Vec<&str> = delta["changed"].as_array().expect("records").iter().filter_map(|record| record["id"].as_str()).collect();
    assert_eq!((delta["base"].as_u64(), delta["revision"].as_u64(), ids), (Some(6), Some(7), vec!["0:0:0", "2:0:0"]));
    let all: Vec<serde_json::Value> = serde_json::from_str(&painted.instances_json).expect("instances parse");
    assert_eq!(delta["count"].as_u64(), Some(all.len() as u64));
}

/// 🚚️ Ten thousand solved cells reach the renderer as resource pages instead of one capped body.
#[test]
fn a_large_document_assembles_a_paged_surface() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut document = crate::examples::blocks::snapshot();
    document.pinned.clear();
    document.masked.clear();
    document.restricted.clear();
    (document.width, document.height, document.depth) = (100, 100, 1);
    document.cell_sizes_x = vec![1.0; 100];
    document.cell_sizes_y = vec![1.0; 100];
    document.cell_sizes_z = vec![1.0];
    let tiles: Vec<String> = document.tiles.iter().map(|tile| tile.id.clone()).collect();
    let payload = crate::editor::grid3d::modes::edit::tools::fill::Grid3dFillPayload { source_revision: vec![7; 32], tiles: tiles.clone(), first: 0, count: 10_000, cells: crate::editor::grid3d::modes::edit::tools::fill::pack_codes((0..10_000u32).map(|at| at % tiles.len() as u32), crate::editor::grid3d::modes::edit::tools::fill::code_width(tiles.len())), decided: 10_000, done: true, ..Default::default() };
    let requests = semio_plugin::WindowResourceRequests { window_id: "paged", body_key: BODY_KEY, requests: &[] };
    render(&document, &Default::default(), &[], Some(&payload), semio_ui_locale::Locale::En, Some(requests)).expect("the paged surface assembles");
}
