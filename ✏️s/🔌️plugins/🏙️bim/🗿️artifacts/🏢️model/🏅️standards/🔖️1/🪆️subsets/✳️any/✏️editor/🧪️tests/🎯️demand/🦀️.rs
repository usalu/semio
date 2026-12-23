//! 🛡️ Guard: after a commit no render and no pointer path reads the whole inference. A full read settles every node, so afterwards nothing would be open; the census of each run names the kinds it computed. The law is the `guard` section of
//! `🧪️tests/🧫️fixtures/💡️inferences/🎯️demand`.

use protocol::Inference;
use semio_framework_job::{Generation, RevisionId};
use semio_plugin::{AppRenderOperationContext, ArtifactEditor as _, ArtifactInstanceOperationOwnerHandle, ArtifactView, ChildContentView, ConfigView, HistoryView, MountedOwnerPolicyV1};
use semio_s_artifact_bim_model_bim::editor::bim::{render_body, BimModelApp};
use semio_s_artifact_bim_model_bim::editor::bim::commands::{canvas_pointer_down, canvas_pointer_move, canvas_pointer_up};
use semio_s_artifact_bim_model_bim::editor::bim::fixture::context::view;
use semio_s_artifact_bim_model_bim::editor::bim::fixture::support::{applied, demo};
use semio_s_artifact_bim_model_coordination::editor::bim::commands::set_field;
use semio_s_artifact_bim_model_coordination::editor::bim::panels::coordination;
use semio_s_artifact_bim_model_gestures::editor::bim::commands::delete_selection;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::{diagnostics, library, options, outliner};
use semio_s_artifact_bim_model_gestures::editor::bim::gestures::GestureOwner;
use semio_s_artifact_bim_model_gestures::editor::bim::panels::{classification, families, properties};
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::schedules::live::live;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::{instance, Demand, ModelNode};
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{plan, schedule, section, world};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::schedule_kit::{preset, PRESETS};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_tests::editor::bim::config::BimConfig;
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
use semio_ui_locale::Locale;

async fn committed<'a>(snapshot: &'a ModelSnapshot, history: &'a HistoryView, owner: &ArtifactInstanceOperationOwnerHandle, revision: u8) -> ArtifactView<'a, ModelSnapshot> {
    let render = AppRenderOperationContext { app_instance_id: 1, base_revision: RevisionId(u64::from(revision)), canonical_base_revision: [revision; 32], generation: Generation(1), mounted_policy: MountedOwnerPolicyV1::INTERACTIVE_COMPONENT };
    ArtifactView::with_render_context(snapshot, history, ChildContentView::EMPTY, render, "bim-test", None).await.with_committed_render_snapshot(true).with_instance(owner.clone())
}

#[semio_framework_async_macros::async_test]
async fn no_render_or_pointer_path_after_a_commit_reads_the_whole_model() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/💡️inferences/🎯️demand/🔣️.json")).unwrap();
    let law = &fixture["guard"];
    let heavy: Vec<&str> = law["heavy"].as_array().unwrap().iter().map(|kind| kind.as_str().unwrap()).collect();
    let owner = ArtifactInstanceOperationOwnerHandle::new(Box::new(GestureOwner::default()));
    let mut before = demo();
    let listed = "sch-guard";
    before.schedules.cold_insert(listed.to_string(), preset(law["schedule"].as_str().unwrap(), "Guard").expect("the law names a preset"));
    let mut after = before.clone();
    let id = law["wall"].as_str().unwrap();
    let mut wall = after.walls.get(id).expect("the law names a wall of the reference model").clone();
    wall.base_offset += law["offset"].as_f64().unwrap();
    after.walls.cold_insert(id.to_string(), wall);
    let history = HistoryView::empty();
    let config = BimConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };

    instance::with_view_inference(Some(&owner), &committed(&before, &history, &owner, 7).await, |_| ());
    assert!(instance::checking(Some(&owner)).is_none(), "the warm session holds every kind");
    let doc = committed(&after, &history, &owner, 8).await;

    let lean = |path: &str| {
        assert!(instance::checking(Some(&owner)).is_some(), "{path} read the whole model");
        let computed = instance::report(Some(&owner)).computed_by_kind;
        assert!(heavy.iter().all(|kind| !computed.contains_key(kind)), "{path} computed {computed:?}");
    };
    let plan_window = view(Locale::En, &[("window", plan::WINDOW_KIND_ID)], Some("window"));
    let selected = [id.to_string()];
    BimModelApp::window_engagements(&doc, &cfg, &plan_window);
    lean("the status line");
    for body in [plan::BODY_KEY, world::BODY_KEY, section::BODY_KEY, schedule::BODY_KEY, outliner::BODY_KEY, options::BODY_KEY, properties::BODY_KEY, library::BODY_KEY, families::BODY_KEY, classification::BODY_KEY, diagnostics::BODY_KEY, coordination::CLASHES_KEY, coordination::RULES_KEY, coordination::ISSUES_KEY] {
        BimModelApp::render_with_instance_operation_owner(&owner, body, &doc, &cfg, &plan_window).expect("the body renders");
        lean(body);
    }
    BimModelApp::window_engagements(&doc, &cfg, &plan_window);
    let again = committed(&before, &history, &owner, 9).await;
    render_body(Some(&owner), properties::BODY_KEY, &again, &cfg, &plan_window, &selected, &[], &[], &Default::default()).expect("the properties of the selection render");
    lean("an edit with a selected wall");
    let table = Demand::default().with(ModelNode::Schedule(listed.to_string()));
    let edited = committed(&after, &history, &owner, 10).await;
    instance::with_view_deferred(Some(&owner), &edited, &table, |_, updating| assert!(updating, "the open table says it is behind the edit instead of waiting"));
    lean("an edit with an open schedule");
    let mut ctx = BimDispatchCtx::new(Vec::new(), Vec::new(), Some(&plan_window), None, None);
    ctx.gestures = Some(owner.clone());
    canvas_pointer_down::handle(&canvas_pointer_down::CanvasPointerDown { x: 100.0, y: 120.0, width: 800.0, height: 600.0, shift: false, ctrl: false, alt: false, meta: false, context: false }, &doc, &cfg, &mut ctx).expect("pointer down");
    lean("pointer down");
    canvas_pointer_move::handle(&canvas_pointer_move::CanvasPointerMove { x: 110.0, y: 130.0, width: 800.0, height: 600.0, ..Default::default() }, &doc, &cfg, &mut ctx).expect("pointer move");
    lean("pointer move");
    canvas_pointer_up::handle(&canvas_pointer_up::CanvasPointerUp { x: 110.0, y: 130.0, width: 800.0, height: 600.0, ..Default::default() }, &doc, &cfg, &mut ctx).expect("pointer up");
    lean("pointer up");

    let mut turns = 0;
    let mut current = false;
    while !current {
        assert!(turns < law["turns"].as_u64().unwrap(), "the open table is brought up to date");
        instance::lend_handle(&owner, instance::DOCUMENT, |session| session.step_background([10; 32], &after, false)).expect("a background slice runs");
        instance::with_view_deferred(Some(&owner), &edited, &table, |_, updating| current = !updating);
        turns += 1;
    }
    lean("the background slices up to the open table");

    let typed = law["typed"].as_str().unwrap();
    let row_of = |row: &str| format!("\"id\":\"{row}\"");
    let shown = |doc: &ArtifactView<'_, ModelSnapshot>| {
        instance::with_view_deferred(Some(&owner), doc, &table, |inference, updating| {
            assert!(updating, "the table is behind the edit");
            let (_, rows) = schedule::table_parts(doc.snapshot, &doc.snapshot.schedules[listed], inference, listed, &BimLabels::NATIVE_EN, updating);
            rows.iter().map(semio_framework_pack_json::to_json_string).collect::<String>()
        })
    };
    let rename = set_field::SetField { ids: selected.to_vec(), field: "name".into(), value: typed.into() };
    let renamed = applied(&after, &set_field::handle(&rename, &edited, &cfg, &mut ctx).expect("the schedule cell is written"));
    let rows = shown(&committed(&renamed, &history, &owner, 11).await);
    assert!(rows.contains(typed) && rows.contains(&row_of(id)), "a typed value shows at once: {rows}");
    lean("a typed cell of an open schedule");
    let delete = delete_selection::DeleteSelection { ids: selected.to_vec() };
    let removed = applied(&renamed, &delete_selection::handle(&delete, &committed(&renamed, &history, &owner, 11).await, &cfg, &mut ctx).expect("the element is deleted"));
    let rows = shown(&committed(&removed, &history, &owner, 12).await);
    assert!(!rows.contains(typed) && !rows.contains(&row_of(id)), "the row of a deleted element is gone at once: {rows}");
    lean("a deletion with an open schedule");

    instance::with_view_inference(Some(&owner), &edited, |_| ());
    assert!(instance::checking(Some(&owner)).is_none(), "a full read is what this guard detects");
}

#[semio_framework_async_macros::async_test]
async fn a_table_built_from_the_snapshot_and_complete_quantities_is_the_inferred_table() {
    let mut snapshot = demo();
    for key in PRESETS {
        snapshot.schedules.cold_insert(format!("sch-{key}"), preset(key, key).expect("the preset exists"));
    }
    let full = ModelInference::infer(&snapshot).expect("infers");
    for (id, schedule) in &snapshot.schedules {
        let inferred = &full.schedules[id];
        assert_eq!(&live(&snapshot, schedule, &full.quantities.elements, Some(inferred)), inferred, "{id}");
    }
}
