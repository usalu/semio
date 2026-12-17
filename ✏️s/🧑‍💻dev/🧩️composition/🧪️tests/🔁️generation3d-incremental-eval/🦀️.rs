//! 🔁️ Headless incremental re-evaluation lane — what ONE slider edit may cost the chain, measured
//! on the real hex-column graph with the packaged `brep`/`math` operators installed, so the answer
//! is the kernel's own and not a model of it.
//!
//! ⚖️ Three statements, over the committed fixture `🧫️fixtures/🔁️incremental-eval.json`:
//!   1. DIRTY-SET PRECISION — moving `height` re-evaluates the extrusion branch and leaves the
//!      profile branch to free-ride on the previous channels; moving `radius` does the mirror image.
//!      A burst of N values costs N such branches, never a growing one.
//!   2. TESSELLATION CACHE — a node whose geometry HANDLE did not change keeps its mesh, so exactly
//!      one handle is owed a `tessellate` round trip after a `height` edit, and the untouched
//!      branch's tessellated geometry is byte-for-byte the mesh that was already on screen.
//!   3. PAINTED EVALUATION — a node whose request is still crossing keeps its last converged answer,
//!      so the preview never blanks mid-gesture, while an answered node (error included) and a node
//!      the document no longer declares are never dressed up.
//!
//! @see ../../../../../../../📓️slider-latency-incremental-eval-2026-09-15.md
//! @see ../../../📚️examples/🧪️tests/🧩️geometry/🦀️.rs — the same install/parse/retire recipe.

#[path = "../🧰️preview-reply/🦀️.rs"]
pub(crate) mod preview_reply;

use std::sync::{Mutex, MutexGuard, OnceLock};

use semio_os_flow::neural::{ColdRetire as _, Registry};
use semio_os_flow::{flow_neuron_kind_info_map, install_flow_extension, merge_unanswered_eval_entries, preview_tessellate_node_hash, FlowEvalSession, FlowExtensionSpec, FlowHost, FlowHostRetirement};
use semio_s_artifact_procedural_3d_editor_config::Generation3dConfig;
use semio_s_artifact_procedural_3d_mode_edit::windows::preview::preview_payload;
use semio_s_artifact_procedural_3d_editor::PreviewInteractionMarks;
use semio_s_artifact_procedural_3d_preview_eval as preview_eval;
use semio_s_artifact_procedural_3d_io_text::snapshot::parse_dsl;
use semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshot;
use serde::Deserialize;
#[cfg(test)]
/// 🎟️ One admitted item at source depth: the grant a baseline lease handoff requires.
const BASELINE_INSTALL_GRANT: semio_framework_job::RetainedCloneGrant = semio_framework_job::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 64, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 4096 };

//#region 🔖️Fixture
const FIXTURE_JSON: &str = include_str!("../../../../🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🔁️incremental-eval.json");
const HEX_COLUMN_DSL: &str = include_str!("../../../../🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🍄️hexagonal-mushroom-column/🖼️assets/🍄️hexagonal-mushroom/🗣️.dsl.semio");

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct IncrementalEvalFixture {
    format: String,
    version: u32,
    example: String,
    edits: Vec<EditRow>,
    burst: BurstRow,
    painted_eval: PaintedEvalRow,
    chain_scope: ChainScopeRow,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct EditRow {
    widget: String,
    from: f64,
    to: f64,
    dirty: Vec<String>,
    clean: Vec<String>,
    handles_unchanged: Vec<String>,
    handles_changed: Vec<String>,
    max_retessellations: usize,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BurstRow {
    widget: String,
    values: Vec<f64>,
    dirty_per_value: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PaintedEvalRow {
    outstanding_node: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChainScopeRow {
    always: Vec<String>,
    only_when_census_moved: Vec<String>,
    panels: Vec<String>,
    never_full: bool,
    never_none: bool,
    chrome: ChromeRow,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChromeRow {
    same_marks: Vec<MarksPair>,
    different_marks: Vec<MarksPair>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MarksPair {
    left: serde_json::Value,
    right: serde_json::Value,
}

fn fixture() -> IncrementalEvalFixture {
    let fixture: IncrementalEvalFixture = serde_json::from_str(FIXTURE_JSON).expect("the incremental evaluation fixture parses");
    assert_eq!(fixture.format, "semio.generation3d.incremental-eval");
    assert_eq!(fixture.version, 1);
    assert_eq!(fixture.example, "hexagonal-mushroom-column");
    fixture
}
//#endregion 🔖️Fixture

//#region 🧩️Harness
fn exclusive() -> MutexGuard<'static, ()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(())).lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn resolve_ready<T>(future: impl std::future::Future<Output = T>) -> T {
    match std::pin::pin!(future).as_mut().poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) {
        std::task::Poll::Ready(value) => value,
        std::task::Poll::Pending => panic!("extension registration must not depend on external work"),
    }
}

fn install_example_operators(registry: &mut Registry) {
    semio_s_plugin_flow_brep::register(registry, geometry_session());
    semio_s_plugin_flow_math::register(registry);
}

fn operators_installed() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        install_flow_extension(FlowExtensionSpec { id: "incremental-eval".into(), name: "Incremental Eval".into(), version: "1".into(), install: install_example_operators }).expect("incremental eval operator admission");
    });
}

/// 🧹️ `FlowHostSnapshot`'s ordered maps panic on a bare drop, so a host is closed, never dropped.
fn retire_host(host: FlowHost) {
    let mut retirement = FlowHostRetirement::new(host);
    for _ in 0..1_000_000 {
        if retirement.terminal_is_empty() {
            return;
        }
        let copy = retirement.next_close_copy_byte_demand().expect("the host quotes its next close copy");
        let grant = semio_framework_job::RetainedCloneGrant {
            maximum_items: 1,
            maximum_copy_bytes: copy,
            maximum_capacity_bytes: retirement.next_close_capacity_byte_demand(copy).expect("the host quotes its next close capacity"),
            maximum_release_bytes: retirement.next_close_release_byte_demand().expect("the host quotes its next close release"),
            maximum_depth: retirement.next_close_depth_demand().expect("the host quotes its next close depth"),
        };
        retirement.close_step_cold(grant).expect("the host closes within its quoted grant");
    }
    panic!("flow host retirement did not reach terminal-empty");
}

/// 🏠️ The hex column as the editor's chain sees it, with the neuron catalogue installed.
fn hex_column_host() -> FlowHost {
    operators_installed();
    let Generation3dSnapshot { host_snapshot, generation } = parse_dsl(HEX_COLUMN_DSL).expect("the hex column dsl parses");
    generation.retire_cold();
    let mut host = FlowHost::from_host_snapshot(host_snapshot).with_history_store_factory(::semio_framework_artifact_flow_flow::FLOW_HISTORY_STORE_FACTORY).with_geometry_port(geometry_session().port());
    host.set_neuron_kind_info_map(flow_neuron_kind_info_map());
    host
}

/// 🧊️ The geometry handle one evaluated node channel carries, or `None` for a channel that carries
/// none — the content address the tessellation cache is keyed by.
fn handle_of(eval_json: &str, node: &str, channel: &str) -> Option<String> {
    let eval: serde_json::Value = serde_json::from_str(eval_json).ok()?;
    eval.get(node)?.get("out")?.get(channel)?.get("handle")?.as_str().map(str::to_string)
}

fn node_channel(reference: &str) -> (&str, &str) {
    reference.split_once('@').expect("a handle reference is node@channel")
}

fn settle_baseline(host: &mut FlowHost) {
    for _ in 0..1_000_000 {
        if host.baseline_publication_terminal_is_empty() { return; }
        let demand = host.next_baseline_publication_demands(64).expect("baseline demand");
        let grant = semio_framework_job::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 64.max(demand.copy_bytes), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        semio_framework_artifact_flow_flow::retained::cold_effect(grant, |effect| host.baseline_publication_step(effect)).expect("baseline grant admitted").expect("baseline publication advances");
    }
    panic!("baseline publication stalled");
}

/// 🤝️ Publishes converged handle claims through the supplied session authority.
fn converge_session(session: &mut FlowEvalSession, host: &mut FlowHost) {
    while session.tick_cold(host, None) {}
    fn collect(value: &serde_json::Value, handles: &mut Vec<String>) {
        if let Some(handle) = value.get("handle").and_then(serde_json::Value::as_str) { handles.push(handle.to_string()); }
        match value {
            serde_json::Value::Object(entries) => for entry in entries.values() { collect(entry, handles); },
            serde_json::Value::Array(entries) => for entry in entries { collect(entry, handles); },
            _ => {},
        }
    }
    let mut handles = Vec::new();
    collect(&serde_json::from_str(session.eval_json()).expect("evaluation json"), &mut handles);
    geometry_session().retain_geometry_handles(&handles);
}

//#endregion 🧩️Harness

//#region ⚖️DirtySet
/// ⚖️ LAW: an edit re-evaluates the nodes DOWNSTREAM of the edited widget and nothing else — the
/// untouched branch free-rides on the converged baseline, and its evaluated output is byte-identical.
#[test]
fn an_edit_dirties_its_own_branch_and_leaves_every_other_node_to_free_ride() {
    let _guard = exclusive();
    let fixture = fixture();
    for row in &fixture.edits {
        let mut before = hex_column_host();
        let baseline_eval = before.evaluate().expect("the hex column evaluates");
        settle_baseline(&mut before);
        let (snapshot, channels) = before.eval_baseline();
        let generation = before.eval_baseline_registry_generation();

        let mut after = hex_column_host();
        after.install_eval_baseline(snapshot, channels, generation, BASELINE_INSTALL_GRANT).map_err(|(error, _, _)| error).expect("the baseline lease installs");
        after.set_slider_value(&row.widget, row.to);
        let dirty = after.dirty_widget_ids_since(&before);
        println!("[STATS] edit {} {} -> {} dirty={dirty:?}", row.widget, row.from, row.to);
        assert_eq!(dirty, row.dirty, "moving {} must dirty exactly its own branch", row.widget);
        for clean in &row.clean {
            assert!(!dirty.contains(clean), "{clean} is upstream of or unrelated to {} and may not be re-evaluated", row.widget);
        }

        let edited_eval = after.evaluate().expect("the edited hex column evaluates");
        for reference in &row.handles_unchanged {
            let (node, channel) = node_channel(reference);
            assert_eq!(handle_of(&edited_eval, node, channel), handle_of(&baseline_eval, node, channel), "{reference} is not downstream of {} and must keep its content address", row.widget);
        }
        for reference in &row.handles_changed {
            let (node, channel) = node_channel(reference);
            let (was, now) = (handle_of(&baseline_eval, node, channel), handle_of(&edited_eval, node, channel));
            assert!(was.is_some() && now.is_some(), "{reference} carries a geometry handle before and after the edit");
            assert_ne!(was, now, "{reference} is downstream of {} and must mint a new content address", row.widget);
        }
        retire_host(before);
        retire_host(after);
    }
}

/// ⚖️ LAW: a BURST of N values costs N dirty branches, never a growing one — the baseline advances
/// with every converged walk, so value k+1 is diffed against value k and not against the document
/// the gesture started on.
#[test]
fn a_burst_of_values_costs_one_dirty_branch_per_value_and_never_a_growing_one() {
    let _guard = exclusive();
    let fixture = fixture();
    let burst = &fixture.burst;
    let mut previous = hex_column_host();
    previous.evaluate().expect("the hex column evaluates");
    settle_baseline(&mut previous);
    for value in &burst.values {
        let (snapshot, channels) = previous.eval_baseline();
        let generation = previous.eval_baseline_registry_generation();
        let mut next = hex_column_host();
        next.install_eval_baseline(snapshot, channels, generation, BASELINE_INSTALL_GRANT).map_err(|(error, _, _)| error).expect("the baseline lease installs");
        next.set_slider_value(&burst.widget, *value);
        let dirty = next.dirty_widget_ids_since(&previous);
        println!("[STATS] burst {} = {value} dirty={dirty:?}", burst.widget);
        assert_eq!(dirty, burst.dirty_per_value, "every value of a burst dirties the same branch");
        next.evaluate().expect("the edited hex column evaluates");
        settle_baseline(&mut next);
        retire_host(previous);
        previous = next;
    }
    retire_host(previous);
}
//#endregion ⚖️DirtySet

//#region ⚖️TessellationCache
/// ⚖️ LAW: a node whose geometry handle did not change is never re-tessellated, and the mesh it
/// keeps is byte-for-byte the one already on screen. Exactly the changed branch's handle is owed a
/// round trip.
#[test]
fn only_a_changed_handle_is_owed_a_tessellate_round_trip() {
    let _guard = exclusive();
    let fixture = fixture();
    let row = fixture.edits.iter().find(|row| row.widget == "height").expect("the fixture states the height edit");
    let mut before = hex_column_host();
    let baseline_eval = before.evaluate().expect("the hex column evaluates");
    settle_baseline(&mut before);
    let (snapshot, channels) = before.eval_baseline();
    let generation = before.eval_baseline_registry_generation();

    let mut after = hex_column_host();
    after.install_eval_baseline(snapshot, channels, generation, BASELINE_INSTALL_GRANT).map_err(|(error, _, _)| error).expect("the baseline lease installs");
    after.set_slider_value(&row.widget, row.to);
    let edited_eval = after.evaluate().expect("the edited hex column evaluates");

    let tolerance = preview_eval::preview_tolerance("coarse");
    let mut retessellated = 0usize;
    for reference in row.handles_unchanged.iter().chain(row.handles_changed.iter()) {
        let (node, channel) = node_channel(reference);
        let (was, now) = (handle_of(&baseline_eval, node, channel).expect("a handle before"), handle_of(&edited_eval, node, channel).expect("a handle after"));
        if was == now {
            let (old_mesh, new_mesh) = (preview_reply::standalone_mesh(geometry_owner(), &was, tolerance).expect("tessellates"), preview_reply::standalone_mesh(geometry_owner(), &now, tolerance).expect("tessellates"));
            assert_eq!(old_mesh.positions, new_mesh.positions, "{reference} kept its content address, so its mesh may not move");
            assert_eq!(old_mesh.indices, new_mesh.indices, "{reference} kept its content address, so its topology may not move");
            continue;
        }
        retessellated += 1;
    }
    println!("[STATS] height edit retessellations={retessellated} budget={}", row.max_retessellations);
    assert!(retessellated <= row.max_retessellations, "a {} edit may re-tessellate at most {} mesh", row.widget, row.max_retessellations);
    assert_eq!(retessellated, row.handles_changed.len(), "exactly the changed handles are re-tessellated");
    retire_host(before);
    retire_host(after);
}
//#endregion ⚖️TessellationCache

//#region ⚖️PaintedEvaluation
/// ⚖️ LAW: a node the live walk has not answered YET keeps its last converged answer, so a preview
/// never blanks while its branch recomputes; a node the walk DID answer keeps the live answer even
/// when that answer is an error; a node the document no longer declares is never filled in.
#[test]
fn an_unanswered_node_keeps_its_converged_answer_and_an_answered_one_never_does() {
    let _guard = exclusive();
    let fixture = fixture();
    let outstanding = &fixture.painted_eval.outstanding_node;
    let mut host = hex_column_host();
    let converged = host.evaluate().expect("the hex column evaluates");

    let mut live_value: serde_json::Value = serde_json::from_str(&converged).expect("evaluation json");
    let live_map = live_value.as_object_mut().expect("an evaluation is an object");
    let parked = live_map.get_mut(outstanding.as_str()).expect("the outstanding node was answered by the converged walk");
    assert!(parked.get("out").and_then(serde_json::Value::as_object).is_some_and(|out| !out.is_empty()), "the converged walk answered {outstanding}");
    parked.as_object_mut().expect("an evaluation row is an object").insert("out".into(), serde_json::json!({}));
    live_map.insert("ghost-node".into(), serde_json::json!({ "out": { "value": 1 } }));
    let live = serde_json::to_string(&live_value).expect("live evaluation json");

    let painted = merge_unanswered_eval_entries(&live, &converged, &host.host_snapshot);
    let painted_value: serde_json::Value = serde_json::from_str(&painted).expect("painted evaluation json");
    let converged_value: serde_json::Value = serde_json::from_str(&converged).expect("converged evaluation json");
    assert_eq!(painted_value.get(outstanding.as_str()), converged_value.get(outstanding.as_str()), "an unanswered node keeps its converged answer");
    assert!(painted_value.get("ghost-node").is_some(), "the live answer is never dropped by the merge");

    let mut answered_value: serde_json::Value = serde_json::from_str(&live).expect("live evaluation json");
    answered_value.as_object_mut().expect("object").insert(outstanding.clone(), serde_json::json!({ "in": {}, "out": {}, "error": "kernel refused" }));
    let answered = serde_json::to_string(&answered_value).expect("answered evaluation json");
    let repainted = merge_unanswered_eval_entries(&answered, &converged, &host.host_snapshot);
    assert_eq!(repainted, answered, "a node the walk ANSWERED keeps its live answer, error included");

    let foreign = serde_json::to_string(&serde_json::json!({ "some-other-document-node": { "out": { "solid": { "handle": "solid-1" } } } })).expect("foreign json");
    let unfilled = merge_unanswered_eval_entries(&live, &foreign, &host.host_snapshot);
    assert_eq!(unfilled, live, "a node this document does not declare is never filled in");
    retire_host(host);
}

/// ⚖️ LAW: when a slider edit mints a new brep handle before tessellation lands, the preview keeps
/// painting the last converged solid for that channel — the defect users saw as "only vector/wire left".
#[test]
fn a_superseded_solid_handle_keeps_the_converged_mesh_until_the_new_pack_lands() {
    let _guard = exclusive();
    let mut host = hex_column_host();
    let mut session = FlowEvalSession::new().with_geometry_port(geometry_session().port());
    converge_session(&mut session, &mut host);
    let converged = session.eval_json().to_string();
    let old_handle = handle_of(&converged, "extrude", "solid").expect("baseline solid handle");
    let tolerance = preview_eval::preview_tolerance("coarse");
    preview_reply::deliver(geometry_owner(), &mut session, ("incremental-preview", "preview"), &old_handle, tolerance, |_| {})
        .expect("baseline preview completes");

    host.set_slider_value("height", 4.0);
    converge_session(&mut session, &mut host);
    let painted = session.painted_eval_json().to_string();
    let new_handle = handle_of(&painted, "extrude", "solid").expect("edited solid handle");
    assert_ne!(old_handle, new_handle, "a height edit mints a new solid handle");

    let painted_eval = semio_framework_pack_json::parse(&painted, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("painted eval json");
    let live = preview_eval::preview_mesh_retention_handles(&painted_eval, &host.host_snapshot, &session);
    assert!(live.contains(&old_handle), "the converged pack must stay retained across handle supersession");
    assert!(live.contains(&new_handle));

    let config = Generation3dConfig::default();
    let payload = preview_payload(&preview_eval::PreviewEvaluation::from_json(&painted), &host.host_snapshot, &config, Some(&session), &PreviewInteractionMarks::default());
    let mesh_ids = payload
        .meshes_json
        .matches(r#""role":"solid""#)
        .count();
    assert!(mesh_ids >= 1, "the payload must still carry a solid mesh while the new handle tessellates");
    preview_reply::deliver(geometry_owner(), &mut session, ("incremental-preview", "preview"), &new_handle, tolerance, |_| {})
        .expect("edited solid preview completes");
    assert!(preview_eval::session_preview_mesh(&new_handle, &session).is_some(), "the new handle's pack must be on the session");
    assert!(matches!(
        preview_eval::preview_eval_publication_for(&mut session, &host.host_snapshot, Some(&painted), preview_eval::PreviewEvaluationSource::WithFallback),
        semio_os_flow::FlowEvalPublication::Changed(_)
    ), "a landed pack must republish even when the evaluation text is unchanged");
    session.retire_cold();
    retire_host(host);
}
//#endregion ⚖️PaintedEvaluation

//#region ⚖️ChainScope
/// ⚖️ LAW: one evaluation hop invalidates the addressed preview, the panels that read the chain's
/// own progress back, and the graph body only when the per-node census moved. Never the whole shell,
/// and never nothing at all.
#[test]
fn a_chain_hop_names_the_preview_and_names_the_graph_only_when_the_census_moved() {
    use semio_framework::kernel::UiDirtyScope;
    let fixture = fixture();
    let scope = &fixture.chain_scope;
    let panels: Vec<&str> = scope.panels.iter().map(String::as_str).collect();
    let graph = scope.only_when_census_moved.first().expect("the fixture names the graph body");
    for census_moved in [false, true] {
        let built = preview_eval::chain_ui_scope(scope.always.first().expect("the fixture names the preview body"), Some(graph.as_str()), &panels, census_moved);
        let UiDirtyScope::Partial { window_bodies, panel_bodies, utilities, tools, engagements, measures, labels } = &built else {
            panic!("a chain hop is always partial, never {built:?}");
        };
        assert!(scope.never_full && scope.never_none, "the fixture states both bounds");
        for body in &scope.always {
            assert!(window_bodies.contains(body), "every hop names {body}");
        }
        assert_eq!(window_bodies.contains(graph), census_moved, "the graph body is named exactly when the census moved");
        assert_eq!(panel_bodies, &scope.panels, "a hop names the panels that read its own progress back");
        assert!(!utilities && !tools && !engagements && !measures && !labels, "no rail of the shell depends on an evaluation hop");
        println!("[STATS] chain scope censusMoved={census_moved} windows={window_bodies:?} panels={panel_bodies:?}");
    }
}
/// ⚖️ LAW: the graph body is re-rendered for the census only where the census changes what it PAINTS
/// — the chrome appearing, the chrome clearing, a fault landing or changing. A reshuffle of which
/// busy node is the active one leaves the marks identical, because that reshuffle is not worth a
/// patch install of the biggest body in the app.
#[test]
fn the_chrome_digest_moves_on_a_fault_or_a_chrome_edge_and_never_on_a_reshuffle() {
    let fixture = fixture();
    let marks = |value: &serde_json::Value| preview_eval::census_chrome_marks(&serde_json::to_string(value).expect("census json"));
    for pair in &fixture.chain_scope.chrome.same_marks {
        assert_eq!(marks(&pair.left), marks(&pair.right), "these two censuses paint the same chrome: {} vs {}", pair.left, pair.right);
    }
    for pair in &fixture.chain_scope.chrome.different_marks {
        assert_ne!(marks(&pair.left), marks(&pair.right), "these two censuses paint different chrome: {} vs {}", pair.left, pair.right);
    }
    println!("[STATS] chrome marks same={} different={}", fixture.chain_scope.chrome.same_marks.len(), fixture.chain_scope.chrome.different_marks.len());
}
//#endregion ⚖️ChainScope

pub(crate) fn geometry_owner() -> &'static semio_s_plugin_flow_brep::geometry_inference::GeometryInferenceContext {
    use semio_s_plugin_flow_brep::geometry_inference::GeometryInferenceContext;
    static OWNER: OnceLock<GeometryInferenceContext> = OnceLock::new();
    OWNER.get_or_init(|| GeometryInferenceContext::new(geometry_session().capture()))
}

fn geometry_session() -> &'static semio_s_spatial_kernel_semio_session::Session {
    static SESSION: std::sync::OnceLock<semio_s_spatial_kernel_semio_session::Session> = std::sync::OnceLock::new();
    SESSION.get_or_init(semio_s_spatial_kernel_semio_session::Session::new)
}

/// 🧱️ Builder transitions retire the authored column snapshot on success, refusal and abandonment.
#[test]
fn builder_retires_hex_column_snapshot() {
    use semio_plugin::ArtifactBuilder;
    use semio_s_artifact_procedural_3d_io::Generation3dBuilder;
    use semio_s_artifact_procedural_3d_model::diff::{Generation3dDiff, Generation3dWidgetsDelta, Generation3dWidgetRemoval};
    let source = || parse_dsl(HEX_COLUMN_DSL).expect("authored column parses");
    let builder = Generation3dBuilder::from_snapshot(source());
    let (builder, outcome) = builder.mutate(semio_s_artifact_procedural_3d_mut_widgets::change_slider_value("height", 7.0));
    let (diff, _) = outcome.into_parts();
    diff.retire_cold();
    let snapshot = builder.build().expect("build changed column");
    assert!(snapshot.host_snapshot.widgets.iter().any(|widget| matches!(widget, semio_framework_artifact_flow_flow::Widget::InputSlider { id, value, .. } if id == "height" && *value == 7.0)));
    snapshot.retire_cold();
    let builder = Generation3dBuilder::from_snapshot(source()).absorb(Default::default()).expect("empty diff applies");
    drop(builder);
    let invalid = Generation3dDiff { widgets: Some(Generation3dWidgetsDelta { removed: vec![Generation3dWidgetRemoval { id: "missing".into(), index: 0 }], ..Default::default() }), ..Default::default() };
    assert!(Generation3dBuilder::from_snapshot(source()).absorb(invalid).is_err());
    drop(Generation3dBuilder::from_snapshot(source()));
}

/// 🧾️ Multiple authored column inputs retire the displaced analyzer snapshot.
#[test]
fn analyzer_retires_previous_hex_column_source() {
    use semio_plugin::{ArtifactAnalyzer, io::AnalyzeSource};
    let analysis = semio_s_artifact_procedural_3d_io::Generation3dAnalyzer::analyze(&[AnalyzeSource::Text(HEX_COLUMN_DSL), AnalyzeSource::Text(HEX_COLUMN_DSL)]);
    let snapshot = analysis.parts.snapshot.expect("column analysis");
    assert!(!snapshot.host_snapshot.widgets.is_empty());
    snapshot.retire_cold();
}
