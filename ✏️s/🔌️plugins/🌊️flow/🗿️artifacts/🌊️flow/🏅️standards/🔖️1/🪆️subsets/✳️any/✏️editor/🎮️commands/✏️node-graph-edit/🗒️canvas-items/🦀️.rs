//! 🗒️ The command palette's ways to put something on the canvas: a comment, a frame or an extension's template at the
//! centre of the view. Each is one paste row of the node-graph edit every other surface sends.

use super::templates::TEMPLATE_PASTE_PREFIX;
use super::{node_graph_edit_result, FlowNodeGraphEditOp};
use crate::editor::flow::modes::edit::windows::main::config::current;
use crate::{FlowMutation, FlowSnapshot};
use flow::FlowEvalSession;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_s_artifact_flow_flow_schema::{FLOW_COMMENT_KIND, FLOW_FRAME_KIND};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowNode, FlowParam, SemioFlowSnapshot};

fn paste(text: String, doc: &ArtifactView<'_, FlowSnapshot>, cfg: &ConfigView<'_, NoConfig>, session: &mut FlowEvalSession) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
    let config = current(cfg);
    let row = FlowNodeGraphEditOp::Paste { text, x: config.camera.x.round(), y: config.camera.y.round() };
    node_graph_edit_result(doc, &config, session, std::slice::from_ref(&row))
}

fn annotation_fragment(kind: &str, label: &str, color: &str, width: u32, height: u32) -> String {
    let param = |key: &str, value: String| FlowParam { key: key.into(), value };
    let node = FlowNode {
        id: "annotation".into(),
        kind: kind.into(),
        label: label.into(),
        params: vec![param("width", width.to_string()), param("height", height.to_string()), param("color", color.into())],
        position: SemioPoint2 { x: 0.0, y: 0.0 },
    };
    semio_framework_pack_json::to_json_string(&SemioFlowSnapshot { schema: "s.flow.clipboard".into(), nodes: vec![node], edges: Vec::new() })
}

/// 💬️ Puts a comment on the canvas.
pub mod add_comment {
    use super::*;

    /// 💬️ The text the comment starts with.
    #[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
    #[derive(semio_framework_value::RetireOwned)]
    pub struct AddComment {
        pub text: Option<String>,
    }

    /// 💬️ Pastes one comment at the centre of the view.
    pub fn handle(payload: &AddComment, doc: &ArtifactView<'_, FlowSnapshot>, cfg: &ConfigView<'_, NoConfig>, session: &mut FlowEvalSession) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
        paste(annotation_fragment(FLOW_COMMENT_KIND, payload.text.as_deref().unwrap_or_default(), "yellow", 240, 80), doc, cfg, session)
    }
}

/// 🖼️ Puts a frame on the canvas.
pub mod add_frame {
    use super::*;

    /// 🖼️ The title the frame starts with.
    #[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
    #[derive(semio_framework_value::RetireOwned)]
    pub struct AddFrame {
        pub text: Option<String>,
    }

    /// 🖼️ Pastes one frame at the centre of the view.
    pub fn handle(payload: &AddFrame, doc: &ArtifactView<'_, FlowSnapshot>, cfg: &ConfigView<'_, NoConfig>, session: &mut FlowEvalSession) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
        paste(annotation_fragment(FLOW_FRAME_KIND, payload.text.as_deref().unwrap_or_default(), "blue", 320, 200), doc, cfg, session)
    }
}

/// 🧩️ Puts an extension's ready-made graph on the canvas.
pub mod add_template {
    use super::*;

    /// 🧩️ The id of an installed extension's template.
    #[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
    #[derive(semio_framework_value::RetireOwned)]
    pub struct AddTemplate {
        pub template_id: String,
    }

    /// 🧩️ Pastes the named template at the centre of the view.
    pub fn handle(payload: &AddTemplate, doc: &ArtifactView<'_, FlowSnapshot>, cfg: &ConfigView<'_, NoConfig>, session: &mut FlowEvalSession) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
        paste(format!("{TEMPLATE_PASTE_PREFIX}{}", payload.template_id), doc, cfg, session)
    }
}
