//! 🧬️ Generation2d artifact schema — every field of the artifact with its state class.
#![allow(clippy::result_large_err)]
extern crate semio_os_kernel as protocol;
extern crate self as semio_s_artifact_procedural_2d_model;

use crate::snapshot::Generation2dSnapshot;
pub use semio_framework_artifact_playbook_playbook::{GenerationPlayRoot,GenerationPlayState,FormGeneration};

use ::semio_framework_schema::ArtifactSchema;
use semio_framework_artifact_flow_flow::Widget;
use {semio_plugin::ArtifactKindSpec,semio_framework_artifact_reference::Dialect,semio_plugin::MediaClass,semio_plugin::MediaForm,semio_plugin::MediaType,semio_plugin::OsMediaCapability,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_os_flow::{flow_host_with_session_cold, flow_neuron_kind_info_map, FlowEvalSession, FlowHost};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Generation2dArtifact
/// 🙂️ Generation2dArtifact facet type.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, ArtifactSchema, Default)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.procedural.generation2d")]
pub struct Generation2dArtifact {
    #[state(artifact)]
    pub host_snapshot: FlowHostSnapshot,
    #[state(artifact)]
    pub generation: GenerationPlayRoot,
}
//#endregion 🔖️Generation2dArtifact


impl Generation2dArtifact {
    /// 📸️ Persisted subset.
    pub fn to_snapshot(&self) -> Generation2dSnapshot {
        Generation2dSnapshot { host_snapshot: self.host_snapshot.clone(), generation: self.generation.clone() }
    }

    /// 🏗️ Builds the document artifact from its snapshot.
    pub fn from_snapshot(snapshot: Generation2dSnapshot) -> Self {
        Self { host_snapshot: snapshot.host_snapshot, generation: snapshot.generation }
    }

    /// 🔄 Writes persistent fields from a snapshot into this artifact.
    pub fn set_snapshot(&mut self, snapshot: Generation2dSnapshot) {
        self.host_snapshot = snapshot.host_snapshot;
        std::mem::replace(&mut self.generation, snapshot.generation).retire_cold();
    }
}

#[path = "📇️descriptor/🦀️.rs"]
pub mod descriptor;
pub use descriptor::generation2d_artifact_schema_descriptor;
//#region 🏗️DerivedConstruction

//#endregion 🏗️DerivedConstruction

//#region 🧐️DerivedAnalysis

//#endregion 🧐️DerivedAnalysis

//#region 🧬️DerivedArtifactFacets

//#endregion 🧬️DerivedArtifactFacets

//#region 🔖️DocumentHelpers
/// 🗑️ Rehomed from the deleted `⚙️engine` (ticket 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES) —
/// pure helpers over document types (`FlowHostSnapshot`/`DagHostSnapshot`/eval `Value`), not app-referencing.
/// 🏠️ Runs `body` against a catalogue-seeded host built from `fixture`, then retires that host.
///
/// A `FlowHost` owns a cloned `FlowHostSnapshot`, whose `layout: OrderedMap<WidgetLayout>` rejects a bare
/// drop (`ordered-map root must be explicitly retired before drop`,
/// `🧰️framework/🔨️modules/🌱️value/🗂️ordered/🦀️.rs:81`), so a host is CLOSED through
/// [`FlowHost::retire_cold`], never dropped.
pub fn with_host<R>(host_snapshot: &FlowHostSnapshot, body: impl FnOnce(&mut FlowHost) -> R) -> Result<R, semio_framework_value::ValueError> {
    closed(FlowHost::with_host_snapshot(host_snapshot, |host| {
        host.set_neuron_kind_info_map(flow_neuron_kind_info_map());
        body(host)
    }))
}

/// 🧊️ Closes a detached host cold; a refusal retries once and then parks its live custody for the next close.
pub fn close_host(host: FlowHost) -> Result<(), semio_framework_value::ValueError> {
    host.retire_cold_or_park()
}

/// 📦️ A refused cold close retries once, then parks its custody and surfaces as the scope's fault.
fn closed<R>(outcome: semio_os_flow::FlowHostScopeOutcome<R>) -> Result<R, semio_framework_value::ValueError> {
    let semio_os_flow::FlowHostScopeOutcome { output, close } = outcome;
    match close {
        Ok(()) => Ok(output),
        Err(refusal) => refusal.resolve().map(|()| output),
    }
}

/// 🏠️ [`with_host`]'s session-backed twin: the host shares `session`'s neural cache and converged
/// evaluation baseline, and is retired the same way. `body` receives the session back alongside the
/// host because every real caller needs it mutably (`sync`/`tick`).
pub fn host_with_session(host_snapshot: &FlowHostSnapshot, session: &FlowEvalSession, grant: semio_framework_value::RetainedCloneGrant) -> Result<FlowHost, (semio_framework_value::ValueError, FlowHost)> {
    match flow_host_with_session_cold(host_snapshot.clone(), session, grant) {
        Ok((host, _)) => Ok(host),
        Err((error, host)) => {
            Err((error, host))
        }
    }
}

pub fn with_host_session<R>(host_snapshot: &FlowHostSnapshot, session: &mut FlowEvalSession, grant: semio_framework_value::RetainedCloneGrant, body: impl FnOnce(&mut FlowHost, &mut FlowEvalSession) -> R) -> Result<R, semio_framework_value::ValueError> {
    let mut host = match host_with_session(host_snapshot, session, grant) {
        Ok(host) => host,
        Err((error, host)) => {
            close_host(host)?;
            return Err(error);
        }
    };
    let output = body(&mut host, session);
    closed(semio_os_flow::FlowHostScopeOutcome { output, close: host.retire_cold() })
}























pub fn empty_generation2d_snapshot() -> Generation2dSnapshot {
    Generation2dSnapshot::default()
}
//#endregion 🔖️DocumentHelpers

pub const GENERATION_2D_SCHEMA: &str = "generation.2d";

/// 🪪️ This artifact's canonical `s.procedural.generation2d@1/*` dialect — lives at the ARTIFACT level
/// (not under `editor`/`viewer`) so a viewer file can read it without ever importing through the
/// sibling editor module (ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.1).
/// `artifact_kind` matches `definition()`'s own `s.generation2d.schema.artifact` capability descriptor
/// (`s.procedural.generation2d`); `standard`/`subset` match this file's own
/// `🏅️standards/🔖️1/🪆️subsets/✳️any` location.
pub const GENERATION2D_DIALECT: Dialect = Dialect { artifact_kind: "s.procedural.generation2d", standard: StandardId("1"), subset: SubsetId::ANY };

/// 📤️ The refusal code of a document export that could not be written.
pub const GENERATION2D_IO_EXPORT: &str = "generation2d.io.export";

//#region 🔖️Helpers
/// 🌡️ A flow widget's stable id, across every widget variant (mirrors flow's private accessor).
pub fn widget_id(widget: &Widget) -> &str {
    match widget {
        Widget::Neuron { id, .. }
        | Widget::InputSlider { id, .. }
        | Widget::InputNote { id, .. }
        | Widget::InputImage { id, .. }
        | Widget::Variable { id, .. }
        | Widget::OutputPreview { id, .. }
        | Widget::OutputAction { id, .. }
        | Widget::OutputExport { id, .. }
        | Widget::Cluster { id, .. } => id,
    }
}

/// 🪢️ The synapses whose two ends are widgets of the graph, in list order.
pub fn live_synapses(host_snapshot: &FlowHostSnapshot) -> impl Iterator<Item = &semio_framework_artifact_flow_flow::SynapseSpec> {
    let widgets: std::collections::BTreeSet<&str> = host_snapshot.widgets.iter().map(widget_id).collect();
    host_snapshot.synapses.iter().filter(move |synapse| widgets.contains(synapse.from.as_str()) && widgets.contains(synapse.to.as_str()))
}

/// 🔁️ Whether wiring `from` into `to` would close a cycle, not counting the synapse `except` that the wire replaces.
pub fn closes_cycle(host_snapshot: &FlowHostSnapshot, from: &str, to: &str, except: &str) -> bool {
    let mut seen = std::collections::BTreeSet::new();
    let mut open = vec![to];
    while let Some(widget) = open.pop() {
        if widget == from {
            return true;
        }
        if seen.insert(widget) {
            open.extend(host_snapshot.synapses.iter().filter(|synapse| synapse.from == widget && synapse.id != except).map(|synapse| synapse.to.as_str()));
        }
    }
    false
}
//#endregion 🔖️Helpers

//#region 🔖️FaultNotices
/// 🪆️ The refusal code of a loaded parent whose composed children cannot be projected.
pub const GENERATION2D_CHILD_PROJECTION: &str = "generation2d.child.projection";

/// 📣️ The localized notices of the document-level refusals both surfaces raise (design §20.12).
pub fn generation2d_document_fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
    use semio_ui_locale::LocalizedLabel;
    static NOTICES: std::sync::LazyLock<[(&str, LocalizedLabel); 1]> = std::sync::LazyLock::new(|| [(GENERATION2D_CHILD_PROJECTION, LocalizedLabel::native("The document's composed parts cannot be restored.", "Die zusammengesetzten Teile des Dokuments können nicht wiederhergestellt werden."))]);
    &*NOTICES
}
//#endregion 🔖️FaultNotices

//#region 🔖️ArtifactKind
/// 📥️ The stdio kinds the artifact imports: its own carriers, and drawing files that become graph sources.
pub const GENERATION2D_IMPORT_STDIO_KINDS: &[&str] = &["stdio.dwg", "stdio.dxf", "stdio.json", "stdio.pdf", "stdio.svg", "stdio.txt"];
/// 📤️ The stdio kinds the artifact exports.
pub const GENERATION2D_EXPORT_STDIO_KINDS: &[&str] = &["stdio.dwg", "stdio.dxf", "stdio.json", "stdio.pdf", "stdio.png", "stdio.svg", "stdio.txt"];

/// 🗂️ This artifact's `ArtifactKindSpec` — stitched into the app manifest by
/// `crate::editor::generation2d::create_generation2d_app`'s `🔖️Manifest` region.
pub fn artifact_kind() -> ArtifactKindSpec {
    ArtifactKindSpec {
        id: "2d.generation".into(),
        label: semio_ui_locale::LocalizedLabel::native("2D Generation", "2D-Generierung"),
        source_format: "generation.2d".into(),
        component_kind: "generation2d".into(),
        dimension: "2d".into(),
        media_capability: OsMediaCapability::MeshOnly,
        media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Flow },
        schema: "generation.2d".into(),
        export_formats: vec![],
        import_formats: vec![],
        export_stdio_kinds: GENERATION2D_EXPORT_STDIO_KINDS.iter().map(|kind| (*kind).into()).collect(),
        import_stdio_kinds: GENERATION2D_IMPORT_STDIO_KINDS.iter().map(|kind| (*kind).into()).collect(),
    }
}
//#endregion 🔖️ArtifactKind

//#region 🔖️Constants
/// 🏷️ Plain string tag (NOT a trait const — `ArtifactEditor::DIALECT`+`ROLE` derive the real surface
/// id now, contract §2.1) reused wherever a window/panel needs a stable controller/action-factory id.
pub const GENERATION2D_PLAY_APP_ID: &str = "procedural2d-play";

/// 📝️ The editor surface id every tool transaction's `tool` is scoped by (`<appId>#<verb>`, design §2).
pub const GENERATION2D_EDITOR_APP_ID: &str = "s.procedural.generation2d@1/*#editor";

/// 🕹️ The framework interaction domain every generation2d window is bound to: the node graph and
/// both canvas previews read and write the same `graph` hover/selection.
pub const GENERATION2D_INTERACTION_DOMAIN: &str = "graph";

/// 🐁️ The channel a pointer hovers on.
pub const GENERATION2D_INTERACTION_CHANNEL: &str = "pointer";

/// 🎯️ Prefixes the node-graph canvas stamps onto pick targets — the twin of the flow plugin main
/// window's `NodeGraphInteractionDomain` prefixes.
pub const GENERATION2D_GRAPH_NODE_TARGET_PREFIX: &str = "generation2d-play-document.widget.";
pub const GENERATION2D_GRAPH_EDGE_TARGET_PREFIX: &str = "generation2d-play-document.synapse.";
pub const GENERATION2D_GRAPH_HANDLE_TARGET_PREFIX: &str = "generation2d-play-document.handle.";

//#region 🔖️Addressing
/// 🧱️ Resolves a widget's stable id to its BASE-state index in the fixture's widget list.
pub fn widget_index(host_snapshot: &FlowHostSnapshot, id: &str) -> Option<usize> {
    host_snapshot.widgets.iter().position(|widget| widget_id(widget) == id)
}

/// 📊️ Resolves a synapse's stable id to its BASE-state index in the fixture's synapse list.
pub fn synapse_index(host_snapshot: &FlowHostSnapshot, id: &str) -> Option<usize> {
    host_snapshot.synapses.iter().position(|synapse| synapse.id == id)
}
//#endregion 🔖️Addressing

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🔁️Re-exports
/// 🔁️ Entities this module's schema exports and its crate declares elsewhere.
pub use semio_framework_artifact_flow_flow::CameraJson;
pub use semio_framework_artifact_flow_flow::FlowHostSnapshot;
//#endregion 🔁️Re-exports

#[path = "."]
pub mod snapshot {
    #[path = "📸️snapshot/🦀️.rs"]
    mod component;
    pub use component::*;
}
#[path = "."]
pub mod inferences {
    #[path = "💡️inferences/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "."]
    pub mod topology {
        #[path = "💡️inferences/🧭topology/🦀️.rs"]
        mod component;
        pub use component::*;
    }
}
#[path = "."]
pub mod diff {
    #[path = "🔺️diff/🦀️.rs"]
    mod component;
    pub use component::*;
}

#[path = "../🚪️io/📝️text/📸️snapshot/🪞️dsl-mirror/🦀️.rs"]
pub mod dsl_mirror;

#[path = "../🚪️io/📝️text/🔺️diff/🦀️.rs"]
pub mod diff_text;

#[path = "../🚪️io/💾️binary/📸️snapshot/🪞️pack-codec/🦀️.rs"]
mod pack_codec;

#[path = "../🚪️io/🪶️sqlite/📸️snapshot/🪞️sqlite-codec/🦀️.rs"]
pub mod sqlite_codec;

#[path = "../🚪️io/💾️binary/🔺️diff/🦀️.rs"]
pub mod diff_binary;
