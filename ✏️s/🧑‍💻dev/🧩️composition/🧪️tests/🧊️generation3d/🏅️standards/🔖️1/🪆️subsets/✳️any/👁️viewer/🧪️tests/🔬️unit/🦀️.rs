include!("🧰️context/🦀️.rs");

use super::*;
use crate::viewer_domain::viewer_laws::context::{app, dispatch, render};
use semio_plugin::ArtifactViewer;

#[test]
fn create_generation3d_viewer_builds_a_definition_for_the_viewer_role() {
    let def = create_generation3d_viewer();
    assert_eq!(def.role, semio_framework::AppRole::Viewer);
    assert_eq!(def.dialect, GENERATION3D_DIALECT.into());
}

#[test]
fn viewer_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<Generation3dViewer as ArtifactViewer>::DIALECT, GENERATION3D_DIALECT);
}

/// ⚖️ LAW: the brep kernel's mesh transfer unit fits the wire bound the VIEWER's own
/// `flowTessellateResolve` declares — the same law the editor surface states about its own chain
/// route, so an LOD the editor can paint is never one the viewer silently cannot. While this route
/// carried the 8 KiB gesture quota the transfer unit collapsed to 4 KiB of base64 per whole
/// `flowEvalTick`, i.e. ten round trips for one `sphere-cut-with-torus` body
/// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END, `📓️preview-mesh-delivery-2026-09-12.md`).


/// 🧾️ The four tables that must agree or a viewer route is silently dead: the typed command enum's
/// own ids, the three retained tool-id lists (view actions, the host contributions push and the
/// runtime evaluation chain), the factories' per-tool publication contracts, and the bounded
/// first-step proofs.


/// ⚖️ LAW: a reader can take the document away with them. `📓️audit-user-journey-gaps-2026-09-13.md`
/// §6 found this viewer's eight commands were all view-only and named none of the artifact's nine
/// `🚪️io` leaves. The export verb is declared, palette-visible, keyboard-reachable, offers the io
/// module's OWN format roster in both languages — and IMPORT is deliberately absent, because
/// replacing a document is not something a read-only surface may do.
#[test]
fn the_viewer_offers_export_in_both_languages_and_never_offers_import() {
    use semio_s_artifact_procedural_3d_io::document_io;
    use semio_plugin::ArgSchema;
    use semio_ui_locale::Locale;
    use semio_ui_locale::Terminology;
    let definition = create_generation3d_viewer();
    let window = definition.window_kinds.iter().find(|window| window.id == preview::WINDOW_KIND_ID).expect("the viewer declares its preview window kind");
    let dispatchable = semio_framework::window_kind_actions(&definition, window);
    let action = dispatchable.iter().find(|action| action.id == "exportDocument").expect("the viewer declares exportDocument");
    assert!(action.in_palette, "a reader has to be able to find it");
    assert_eq!(action.kind, ActionKind::View, "ShellHost's read-only gate swallows a Mutation-kind action on a viewer session");
    assert_eq!(action.label.resolve(Terminology::Native, Locale::En), "Export Artifact");
    assert_eq!(action.label.resolve(Terminology::Native, Locale::De), "Artefakt exportieren");
    let arg = action.args.iter().find(|arg| arg.id == "format").expect("exportDocument carries a format arg");
    let ArgSchema::String { options, .. } = &arg.schema else { panic!("the format arg is a string select") };
    assert_eq!(options.iter().map(|option| option.value.as_str()).collect::<Vec<_>>(), document_io::EXPORT_FORMATS.iter().map(|row| row.id).collect::<Vec<_>>(), "the viewer's picker and the io roster are one list");
    for (option, row) in options.iter().zip(document_io::EXPORT_FORMATS.iter()) {
        assert_eq!(option.label.resolve(Terminology::Native, Locale::De), row.label_de, "{}: German option label", row.id);
    }
    assert!(definition.keybindings.iter().any(|binding| binding.keys == "mod+shift+e" && binding.action.action == "exportDocument"), "the export verb is keyboard-reachable, not mouse-only");
    for forbidden in ["importDocument", "importDocumentRequest"] {
        assert!(!dispatchable.iter().any(|action| action.id == forbidden), "a viewer must never declare {forbidden}");
        assert!(!Generation3dViewCommand::TOOL_JOB_IDS.contains(&forbidden), "a viewer must never own the {forbidden} tool");
    }
}

/// 🔒️ The runtime half of the read-only guarantee: no viewer tool may publish on the document lane.


/// 🕹️ Every declared action must be `Migrated`, the only UI-dispatchable classification — an
/// unclassified viewer action is rejected at dispatch with `interactive-job.not-ui-safe`.
///
/// 🎨️ `setActiveExample` is in this law too: it is an app-scoped verb, so the preview window
/// dispatches it through `semio_framework::window_kind_actions` like the seven window verbs — and
/// its `ActionKind` must be `View`, never `Mutation`, or `ShellHost`'s read-only gate swallows every
/// pick on this surface (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).


/// 🕸️ The `graph` domain must be declared AND bound to the Preview window, or a world pick has
/// nowhere to land and `PreviewInteractionMarks`-style painting never sees an id.
#[test]
fn the_preview_window_is_bound_to_the_graph_interaction_domain() {
    let def = create_generation3d_viewer();
    let domain = def.interactions.iter().find(|interaction| interaction.id == "graph").expect("the viewer declares the graph interaction domain");
    let granularities: Vec<&str> = domain.granularities.iter().map(|granularity| granularity.id.as_str()).collect();
    assert_eq!(granularities, vec!["node", "edge", "handle"]);
    assert!(domain.hover.transitive, "hovering a cluster must transitively light its nested widgets");
    assert!(domain.selection.broadcast, "a co-viewer must see what this viewer selected");
    let window = def.window_kinds.iter().find(|window| window.id == preview::WINDOW_KIND_ID).expect("the viewer declares its preview window kind");
    assert_eq!(window.surface_kind, semio_plugin::SurfaceKind::World3d, "hover/selection picking needs a world-3d surface");
    assert!(window.interactions.iter().any(|item| item.as_str() == "graph"), "the preview window must be bound to the graph interaction domain");
}

/// 🕸️ The declared topology must contain the exact channel-qualified `handle` ids a world pick
/// reports, or `validate_state` prunes every hover the user produces.
#[test]
fn the_interaction_topology_declares_node_handle_and_edge_targets() {
    let _serial = context::lock();
    let snapshot = semio_s_artifact_procedural_3d_io_text::snapshot::default_snapshot();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history);
    let config = Generation3dViewConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let topology = <Generation3dViewer as ArtifactViewer>::interaction_topology(&doc, &cfg).expect("the valid viewer fixture admits interaction topology");
    let domain = topology.domains.get("graph").expect("graph domain");
    let granularities: std::collections::BTreeSet<&str> = domain.ordered.iter().map(|node| node.granularity.as_str()).collect();
    assert!(granularities.contains("node"), "every widget must be a declared node target");
    assert!(granularities.contains("handle"), "every visible port must be a declared handle target");
    snapshot.retire_cold();
}

#[semio_framework_async_macros::async_test]
async fn the_viewer_renders_a_world3d_preview_for_the_default_document() {
    let _serial = context::lock();
    let mut app = app().await;
    let scene = render(&mut app, preview::BODY_KEY).await;
    assert!(scene.contains(preview::BODY_KEY), "the preview body must render this viewer's own world-3d surface: {scene}");
}

/// 👁️ End-to-end liveness: a viewer action really dispatches through the interactive-job pipeline
/// (a non-`Migrated` or unproved action faults here) and really leaves the document untouched.
#[semio_framework_async_macros::async_test]
async fn every_viewer_action_dispatches_live_and_never_mutates_the_document() {
    let _serial = context::lock();
    let mut app = app().await;
    let before = context::snapshot(&app);
    let commands = vec![
        Generation3dViewCommand::SetShowMode(set_show_mode::SetShowMode { value: "wireframe".into() }),
        Generation3dViewCommand::SetLodMode(set_lod_mode::SetLodMode { value: "coarse".into() }),
        Generation3dViewCommand::SetCamera(set_camera::SetCamera { camera: semio_s_artifact_procedural_3d_viewer_config::Generation3dViewCamera { position: [9.0, 8.0, 7.0], target: [0.0, 0.0, 0.0], fov: 33.0 } }),
        Generation3dViewCommand::ToggleSun(toggle_sun::ToggleSun {}),
        Generation3dViewCommand::SetSunAzimuth(set_sun_azimuth::SetSunAzimuth { value: 120.0 }),
        Generation3dViewCommand::SetSunElevation(set_sun_elevation::SetSunElevation { value: 42.0 }),
        Generation3dViewCommand::SetSunIntensity(set_sun_intensity::SetSunIntensity { value: 2.0 }),
        Generation3dViewCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: semio_s_artifact_procedural_3d_model::PROCEDURAL_EXAMPLE_BOX_SHELL.into() }),
        Generation3dViewCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: String::new() }),
    ];
    for command in commands {
        let id = command.command_id();
        dispatch(&mut app, command).await;
        assert_eq!(context::snapshot(&app), before, "viewer action {id} must not mutate the document");
    }
}

//#region 📇️WindowActionLawTests
/// 📇️ THE window-kind action law for the read-only surface (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
/// This viewer has ONE window kind, and its whole chrome — `setShowMode`/`setLodMode` and the sun group
/// from `preview::preview_window_measures`, plus the world host's own `setCamera` — belongs to it, so the
/// law here is an equality rather than a containment: every action the app declares is dispatched by that
/// window, and the window declares every action it dispatches. `WindowKindDefinition.actions` is what
/// `ShellHost`'s `declaredAction` gate reads before it will call `plugin.handleAction`
/// (`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🟦️.tsx:5691`).
#[semio_framework_async_macros::async_test]
async fn every_emitted_action_is_declared_on_the_preview_window_kind() {
    let _serial = crate::viewer_domain::viewer_laws::context::lock();
    let definition = create_generation3d_viewer();
    let window = definition.window_kinds.iter().find(|kind| kind.id == preview::WINDOW_KIND_ID).expect("preview window kind");
    let declared: std::collections::BTreeSet<String> = window.actions.iter().map(|action| action.id.clone()).collect();
    let mut app = app().await;
    let projection = render(&mut app, preview::BODY_KEY).await;
    let mut emitted = semio_plugin::ui_action_laws::emitted_action_ids(&projection);
    drop(app);
    emitted.extend(semio_plugin::ui_action_laws::measure_action_ids(&preview::preview_window_measures(&Generation3dViewConfig::default(), false, generation3d_view_action)));
    emitted.insert("setCamera".into());
    println!("[STATS] window-actions kind={} declared={} emitted={} emits={emitted:?}", preview::WINDOW_KIND_ID, declared.len(), emitted.len());
    for action in &emitted {
        assert!(declared.contains(action), "{} emits {action} but never declares it — ShellHost's declaredAction gate drops it", preview::WINDOW_KIND_ID);
    }
    assert_eq!(emitted, GENERATION3D_VIEW_TOOL_IDS.iter().map(|id| (*id).to_string()).collect::<std::collections::BTreeSet<String>>(), "the viewer's one window kind must dispatch exactly the app's own view actions");
}
//#endregion 📇️WindowActionLawTests
