//! ♻️ Trinity Rewriting editor — parametric rewriting editor bundled as a hot-swappable WASM plugin.
//!
//! 📌️ Camera and level of detail live in window configuration, the running preview in the instance operation owner. Every
//! rule edit is the semantic `RewriteRuleMutation` leaves of its gesture, never a diff of a scratch copy of the rule.

use crate::editor::rewriting::window_config;
use crate::standards::v1::subsets::any::schema::mutations::RewriteRuleMutation;
use crate::standards::v1::subsets::any::schema::model::{REWRITE_RULE_SCHEMA, TRINITY_REWRITING_DIALECT};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use semio_plugin::{ActionArgDef, ActionArgOption, ActionKind, AppActionRegistry, ArtifactEditor, ArtifactView, ConfigView, ContextMenuItemSpec, ContextMenuRequest, DomainTopology, DraftView, Editor, Emit, Fault, GranularityDefinition, HierarchyProvider, HoverSpec, InteractionDefinition, InteractionRef, InteractionTopology, Media, MediaClass, MediaError, MediaForm, MediaPayload, MediaType, MergeMode, NoDraft, NoDraftMutation, PanelGroup, SelectionMethod, SelectionMode, SelectionSpec, TopologyNode, WindowMeasure};
use semio_plugin::{EditorApp, NoConfig, NoConfigMutation};
use semio_plugin::app::InteractionView;
use semio_plugin::plugin_app_close_prelude::SurfaceKind as SemanticSurfaceKind;
use semio_framework_artifact_reference::Dialect;
use semio_ui_locale::{Label, Locale, LocalizedLabel};
use semio_os_kernel::Viewport2d;
use semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::snapshot::JackSnapshot;
use std::collections::HashMap;
use store::snapshot::ArtifactPack;

use crate::editor::rewriting::ids::*;
use crate::editor::rewriting::ui::*;
use semio_s_artifact_trinity_rewriting_inferences::rule_media::{REWRITE_MEDIA_SCHEMA, REWRITE_MEDIA_TYPE};

//#region 🔖️Io
/// 🔌️ Rewriting's typed media I/O surface (`AppDefinition.io`) — the implicit document in/out pair (a
/// `trinity.rewrite.rule` document) plus a graph in/out pair: `graph:in` loads an incoming
/// `trinity.graph` as this rule's `working_graph` working graph, and `graph:out` re-emits the
/// rule-applied result graph. `rule:out` supplies the executable invocation to a domain editor.
pub fn rewriting_io() -> semio_plugin::AppIo {
    semio_plugin::AppIo {
        artifact_schema: REWRITE_RULE_SCHEMA.into(),
        artifact_media_type: MediaType { class: MediaClass::Computation, form: MediaForm::Value },
        ports: vec![
            semio_plugin::MediaPortSpec {
                id: "graph:in".into(),
                label: LocalizedLabel::native("Graph", "Graph"),
                direction: semio_plugin::MediaPortDirection::In,
                media_type: MediaType { class: MediaClass::Graph, form: MediaForm::Trinity },
                kind_id: Some("graph.trinity".into()),
                required: false,
                multiplicity: semio_plugin::PortMultiplicity::One,
            },
            semio_plugin::MediaPortSpec {
                id: "graph:out".into(),
                label: LocalizedLabel::native("Graph", "Graph"),
                direction: semio_plugin::MediaPortDirection::Out,
                media_type: MediaType { class: MediaClass::Graph, form: MediaForm::Trinity },
                kind_id: Some("graph.trinity".into()),
                required: false,
                multiplicity: semio_plugin::PortMultiplicity::Many,
            },
            semio_plugin::MediaPortSpec {
                id: "rule:out".into(),
                label: LocalizedLabel::native("Rewrite rule", "Umschreibregel"),
                direction: semio_plugin::MediaPortDirection::Out,
                media_type: REWRITE_MEDIA_TYPE,
                kind_id: Some(REWRITE_MEDIA_SCHEMA.into()),
                required: false,
                multiplicity: semio_plugin::PortMultiplicity::Many,
            },
        ],
        export_formats: vec![],
        import_formats: vec![],
        artifact: semio_plugin::ArtifactPresentation { id: crate::standards::v1::subsets::any::schema::model::artifact_kind().id, name: "Trinity Rewrite Rule".into(), dimension: "graph".into(), component_kind: "trinity".into() },
    }
}
//#endregion 🔖️Io



//#region 🔖️TrinityRewritingCommand
/// 🎯️ The one dispatch surface of the rewriting editor. An empty `ids` means the current selection.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned)]
pub enum TrinityRewritingCommand {
    #[dsl(key = "node-graph-edit")]
    NodeGraphEdit { surface_id: String, operations_json: String },
    #[dsl(key = "node-graph-viewport")]
    SetViewport {
        surface_id: Option<String>,
        #[dsl(block)]
        viewport: Viewport2d,
    },
    #[dsl(key = "set-lod-mode")]
    SetLodMode { value: String },
    #[dsl(key = "reset-rule")]
    ResetRule,
    #[dsl(key = "set-active-example")]
    SetActiveExample { example_id: String },
    #[dsl(key = "reorganize")]
    Reorganize,
    #[dsl(key = "patch-nodes")]
    PatchNodes { node_ids: Vec<String>, field: String, value: String },
    #[dsl(key = "add-working-node")]
    AddWorkingNode { kind: Option<String>, name: Option<String>, x: f64, y: f64 },
    #[dsl(key = "add-rule-node")]
    AddRuleNode { kind: String, side: String },
    #[dsl(key = "add-connected-node")]
    AddConnected { kind: String, side: String, ids: Vec<String> },
    #[dsl(key = "connect-selected")]
    ConnectSelected { side: String, ids: Vec<String> },
    #[dsl(key = "set-role")]
    SetRole { role: String, ids: Vec<String> },
    #[dsl(key = "delete-rule-elements")]
    DeleteElements { side: String, ids: Vec<String> },
    #[dsl(key = "rename-variable")]
    RenameVariable { var: String, name: String },
    #[dsl(key = "change-kind")]
    ChangeKind { kind: String, ids: Vec<String>, after: bool },
    #[dsl(key = "toggle-directed")]
    ToggleDirected { var: String },
    #[dsl(key = "toggle-ensure")]
    ToggleEnsure { var: String },
    #[dsl(key = "add-port")]
    AddPort { var: String, name: String, direction: String },
    #[dsl(key = "remove-port")]
    RemovePort { var: String, port: String },
    #[dsl(key = "set-port")]
    SetPort { var: String, port: String, field: String, value: String },
    #[dsl(key = "set-assignment")]
    SetAssignment { var: String, value: String },
    #[dsl(key = "remove-assignment")]
    RemoveAssignment { var: String, property: String },
    #[dsl(key = "edit-expression")]
    EditExpression { var: String, property: String, group: Option<String> },
    #[dsl(key = "text-edit")]
    TextEdit { text: String },
    #[dsl(key = "text-select")]
    TextSelect { start: u32, end: u32 },
    #[dsl(key = "commit-expression")]
    CommitExpression,
    #[dsl(key = "revert-expression")]
    RevertExpression,
    #[dsl(key = "set-condition")]
    SetCondition { group: Option<String>, value: String },
    #[dsl(key = "set-strategy")]
    SetStrategy { field: String, value: String },
    #[dsl(key = "set-parameter")]
    SetParameter { name: String, value: String, commit: bool },
    #[dsl(key = "add-parameter")]
    AddParameter { name: String, kind: String },
    #[dsl(key = "remove-parameter")]
    RemoveParameter { name: String },
    #[dsl(key = "rule-from-selection")]
    RuleFromSelection { ids: Vec<String> },
    #[dsl(key = "select-match")]
    SelectMatch { to: String },
    #[dsl(key = "scrub-step")]
    ScrubStep { to: String },
    #[dsl(key = "cancel-preview")]
    CancelPreview,
    #[dsl(key = "restart-preview")]
    RestartPreview,
    #[dsl(key = "apply-rewrite")]
    ApplyRewrite { confirmed: bool },
    #[dsl(key = "export-graph")]
    ExportGraph { format: String },
    #[dsl(key = "import-graph-request")]
    ImportGraphRequest,
    #[dsl(key = "import-graph")]
    ImportGraph { name: String, payload: String },
}

impl TrinityRewritingCommand {
    /// 🏷️ The action id the command is declared under.
    pub const fn action_id(&self) -> &'static str {
        match self {
            Self::NodeGraphEdit { .. } => "nodeGraphEdit",
            Self::SetViewport { .. } => "nodeGraphViewport",
            Self::SetLodMode { .. } => "setLodMode",
            Self::ResetRule => "resetRule",
            Self::SetActiveExample { .. } => "setActiveExample",
            Self::Reorganize => "reorganize",
            Self::PatchNodes { .. } => "patchNodes",
            Self::AddWorkingNode { .. } => "addWorkingNode",
            Self::AddRuleNode { .. } => "addRuleNode",
            Self::AddConnected { .. } => "addConnectedNode",
            Self::ConnectSelected { .. } => "connectSelected",
            Self::SetRole { .. } => "setRole",
            Self::DeleteElements { .. } => "deleteRuleElements",
            Self::RenameVariable { .. } => "renameVariable",
            Self::ChangeKind { .. } => "changeKind",
            Self::ToggleDirected { .. } => "toggleDirected",
            Self::ToggleEnsure { .. } => "toggleEnsure",
            Self::AddPort { .. } => "addPort",
            Self::RemovePort { .. } => "removePort",
            Self::SetPort { .. } => "setPort",
            Self::SetAssignment { .. } => "setAssignment",
            Self::RemoveAssignment { .. } => "removeAssignment",
            Self::EditExpression { .. } => "editExpression",
            Self::TextEdit { .. } => "textEdit",
            Self::TextSelect { .. } => "textSelect",
            Self::CommitExpression => "submit",
            Self::RevertExpression => "revertExpression",
            Self::SetCondition { .. } => "setCondition",
            Self::SetStrategy { .. } => "setStrategy",
            Self::SetParameter { .. } => "setParameter",
            Self::AddParameter { .. } => "addParameter",
            Self::RemoveParameter { .. } => "removeParameter",
            Self::RuleFromSelection { .. } => "ruleFromSelection",
            Self::SelectMatch { .. } => "selectMatch",
            Self::ScrubStep { .. } => "scrubStep",
            Self::CancelPreview => "cancelPreview",
            Self::RestartPreview => "restartPreview",
            Self::ApplyRewrite { .. } => "applyRewrite",
            Self::ExportGraph { .. } => "exportGraph",
            Self::ImportGraphRequest => "importGraphRequest",
            Self::ImportGraph { .. } => "importGraph",
        }
    }
}

//#region 🔖️OpCodec
impl protocol::OpText for TrinityRewritingCommand {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        for (keyword, spec_fn) in &variants {
            let probe = format!("{} ", keyword);
            if line == keyword.as_str() || line.starts_with(&probe) {
                let record = semio_framework_dsl_record::parse(line, &(spec_fn.ordinary)(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Inline })?;
                return <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record);
            }
        }
        Err(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue,(format!("unknown mutation line '{line}'")).to_string(),semio_framework_diagnostic::TextSpan::at(1,1)))
    }
    fn print_op(&self) -> String {
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let spec_fn = variants.iter().find(|(k, _)| k == &keyword).map(|(_, s)| *s).expect("variant spec must exist for its own keyword");
        semio_framework_dsl_record::print(&record, &(spec_fn.ordinary)(), semio_framework_dsl_record::JoinMode::Inline)
    }
}

/// 🎯️ Handcrafted OpBinary (P6).
impl protocol::OpBinary for TrinityRewritingCommand {
    const TOOL_JOB_IDS: &'static [&'static str] = &["nodeGraphEdit", "nodeGraphViewport", "setLodMode", "resetRule", "setActiveExample", "reorganize", "patchNodes", "addWorkingNode", "addRuleNode", "addConnectedNode", "connectSelected", "setRole", "deleteRuleElements", "renameVariable", "changeKind", "toggleDirected", "toggleEnsure", "addPort", "removePort", "setPort", "setAssignment", "removeAssignment", "setCondition", "editExpression", "textEdit", "textSelect", "submit", "revertExpression", "setStrategy", "setParameter", "addParameter", "removeParameter", "ruleFromSelection", "selectMatch", "scrubStep", "cancelPreview", "restartPreview", "applyRewrite", "exportGraph", "importGraphRequest", "importGraph"];

    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        const OP_BINARY_FORMAT: u8 = 1;
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let ordinal = variants.iter().position(|(k, _)| *k == keyword).ok_or(protocol::ProtocolError::Malformed { what: "op variant", offset: 0, detail: format!("keyword {keyword:?} is not a declared variant") })?;
        let spec = (variants[ordinal].1.ordinary)();
        let body = store::pack_rt::encode_record_body(&spec, &record, &store::PackEncodeOptions::default()).map_err(protocol::ProtocolError::from)?;
        let mut out = Vec::with_capacity(body.len() + 3);
        out.push(OP_BINARY_FORMAT);
        store::pack_rt::write_varint_u64(&mut out, ordinal as u64);
        out.extend_from_slice(&body);
        Ok(out)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        const OP_BINARY_FORMAT: u8 = 1;
        let mut reader = store::pack_rt::ByteReader::new(bytes);
        let format = reader.read_u8()?;
        if format != OP_BINARY_FORMAT {
            return Err(protocol::ProtocolError::Malformed { what: "op format", offset: 0, detail: format!("unsupported op format {format}") });
        }
        let ordinal = reader.read_varint_u64()?;
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let (keyword, spec_fn) = variants.get(ordinal as usize).ok_or(protocol::ProtocolError::Malformed { what: "op variant", offset: 1, detail: format!("ordinal {ordinal} out of range for {} declared variants", variants.len()) })?;
        let spec = (spec_fn.ordinary)();
        let body = &bytes[reader.position()..];
        let (record, _report) = store::pack_rt::decode_record_body(body, &spec, &store::PackDecodeOptions::default()).map_err(protocol::ProtocolError::from)?;
        <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record).map_err(|error| protocol::ProtocolError::Malformed { what: "op record", offset: reader.position() as u64, detail: error.to_string() })
    }
}

//#endregion 🔖️OpCodec

//#endregion 🔖️TrinityRewritingCommand

//#region 🔖️ActionBridge
/// 🎯️ Folds the host's `{action, args}` vocabulary into `TrinityRewritingCommand`.
#[path = "🌉️args-bridge/🦀️.rs"]
pub mod args_bridge;
//#endregion 🔖️ActionBridge

//#region 🧵️RetainedDocumentCommands
#[path = "🪆️child-edit/🦀️.rs"]
pub mod child_edit;
#[path = "🧵️retained-document-commands/🦀️.rs"]
pub mod retained_document_commands;
use retained_document_commands::*;
//#endregion 🧵️RetainedDocumentCommands

//#region 🔖️TrinityRewritingPlayApp
#[path = "🕹️play-app/🦀️.rs"]
mod play_app;
pub use play_app::*;
//#endregion 🔖️TrinityRewritingPlayApp

//#region 🔖️Manifest
use crate::editor::rewriting::modes::edit;

#[path = "📋️manifest/🦀️.rs"]
pub mod manifest;
pub use manifest::*;
//#endregion 🔖️Manifest
