//! 🖼️ Routes Generation3d window bodies through their owned renderers.
use semio_os_flow::FlowEvalSession;
use semio_ui_locale::Label;
use semio_s_artifact_procedural_3d_editor_config::Generation3dConfig;
use semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshot;
use semio_s_artifact_procedural_3d_mode_edit::windows::preview::PreviewInteractionMarks;
use semio_s_artifact_procedural_3d_mode_edit::windows::flow as flow_window;
use semio_s_artifact_procedural_3d_mode_edit::windows::preview as edit_preview;
use semio_s_artifact_procedural_3d_mode_generate::windows::{form,generations};
use semio_s_artifact_procedural_3d_mode_generate::windows::preview as generate_preview;
use semio_s_artifact_procedural_3d_terminology::generation3d_labels;
use semio_s_artifact_procedural_3d_export_document::export_meshes_from_session;
use crate::{artifact as artifact_panel,catalogue as catalogue_panel,inspection as inspection_panel};

/// 🧱️ Every window body of the generation3d editor, rendered against one already-resolved set of
/// `graph` marks. Shared by `render` (marks-free) and `render_with_request_context` (live marks) so
/// there is exactly one body-key match in the app.
pub fn generation3d_render_body(
    body_key: &str,
    document: &Generation3dSnapshot,
    config: &Generation3dConfig,
    preview_eval_text: Option<&str>,
    view_state: &semio_plugin::ViewModel,
    marks: &PreviewInteractionMarks,
    session: &FlowEvalSession,
    run: Option<semio_plugin::ToolRunPollView<'_>>,
    hover_groups: &mut Option<semio_s_artifact_procedural_3d_preview_eval::PreviewHoverGroups>,
) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    let labels = generation3d_labels(view_state);
    let active_utility = view_state.active_utility_id.as_deref().unwrap_or("move");
    let selected_generation_id = config.selected_generation_id.as_deref();
    if semio_framework_job::runtime_diagnostics_enabled() {
    }
    let node = match body_key {
        flow_window::GENERATION_3D_PLAY_BODY_MAIN => flow_window::render(document, config, session, marks, labels, view_state.locale),
        edit_preview::GENERATION_3D_PLAY_BODY_PREVIEW => edit_preview::render(document, config, preview_eval_text, session, run, active_utility, marks, labels, &semio_plugin::TreeWindows::for_body(view_state, body_key), view_state.locale, hover_groups),
        generations::GENERATION_3D_PLAY_BODY_GENERATIONS => generations::render(
            &document.generation,
            selected_generation_id,
            view_state.locale,
            view_state.terminology,
            &semio_plugin::TreeWindows::for_body(view_state, generations::GENERATION_3D_PLAY_BODY_GENERATIONS),
        ),
        form::GENERATION_3D_PLAY_BODY_GENERATE_FORM => form::render(&document.host_snapshot, &document.generation, selected_generation_id, view_state, labels),
        generate_preview::GENERATION_3D_PLAY_BODY_GENERATE_PREVIEW => generate_preview::render(&document.host_snapshot, &document.generation, selected_generation_id, preview_eval_text, config, labels, active_utility, marks, session, run, &semio_plugin::TreeWindows::for_body(view_state, body_key), view_state.locale, hover_groups),
        artifact_panel::GENERATION_3D_PLAY_BODY_ARTIFACT => artifact_panel::render(document, config, session, labels, &semio_plugin::TreeWindows::for_body(view_state, artifact_panel::GENERATION_3D_PLAY_BODY_ARTIFACT)),
        catalogue_panel::GENERATION_3D_PLAY_BODY_CATALOGUE => catalogue_panel::render(labels, &semio_plugin::TreeWindows::for_body(view_state, catalogue_panel::GENERATION_3D_PLAY_BODY_CATALOGUE), view_state.locale),
        inspection_panel::GENERATION_3D_PLAY_BODY_INSPECTION => {
            let evaluation = session.eval_json();
            let selected = marks.graph_selection_ids();
            let component_output = marks.hovered.is_empty().then(|| marks.hovered_graph_target()).flatten()
                .and_then(|target| Some(format!("{}@{}", target.node_id?, target.port_id?)));
            let hover = semio_s_artifact_procedural_3d_preview_eval::PreviewChannelHover::new(&document.host_snapshot, &marks.hovered, component_output);
            inspection_panel::render(&document.host_snapshot, &selected, labels, &semio_plugin::TreeWindows::for_body(view_state, inspection_panel::GENERATION_3D_PLAY_BODY_INSPECTION), view_state.locale, view_state.terminology, &|id| export_meshes_from_session(document, config, session, Some(id)).ok(), evaluation, session.status_json(), marks.source_revision.as_deref(), &|port| hover.matches(port))
        },
        _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.unknown-body", "fixed UI unknown-body admission failed")),
    }?;
    Ok(semio_plugin::built_to_component_tree(node))
}

