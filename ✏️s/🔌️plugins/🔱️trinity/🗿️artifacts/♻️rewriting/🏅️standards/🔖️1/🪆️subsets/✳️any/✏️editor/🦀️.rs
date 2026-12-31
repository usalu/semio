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



pub use crate::editor::rewriting::TrinityRewritingCommand;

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
