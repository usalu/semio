//! 👁️ DWG AC1024 viewer — the read-only counterpart of `✏️editor` for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `DwgAc1024Viewer`
//! implements `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<DwgAc1024Viewer>`
//! (framework SDK) is the sole runtime adapter, so this file can never structurally emit an artifact
//! or draft mutation. MUST NOT reference the sibling editor module.

use semio_s_artifact_stdio_dwg_mutations::standards::v_ac1024::subsets::any::schema::mutations::DwgMutation;
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;
use crate::viewer::dwg_ac1024::modes::view;
use crate::viewer::dwg_ac1024::modes::view::windows::main;
use crate::viewer::dwg_ac1024::canvas;
use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody;
use semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableRecordBody;
use semio_plugin::app::InteractionView;
use semio_plugin::ArtifactView;
use semio_plugin::ArtifactViewer;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::Fault;
use semio_ui_locale::Label;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoPresence;
use semio_plugin::NoPresenceMutation;
use semio_plugin::NoTransient;
use semio_plugin::NoTransientMutation;
use {semio_framework_artifact_reference::StandardId};
use {semio_framework_artifact_reference::SubsetId};
use semio_plugin::ViewEmit;
use semio_plugin::Viewer;
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Dialect
/// 🪪️ Verified against this artifact's own `📸️snapshot/🦀️.rs`
/// `impl ArtifactAnalysis for …AnalyzerAnalysis { const DIALECT }` row (read, not guessed) — see
/// the packet report for the exact grep evidence per subset.
pub const DWG_AC1024_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dwg", standard: StandardId("ac1024"), subset: SubsetId::ANY };
pub const DWG_AC1024_DOCUMENT_SCHEMA: &str = "stdio.dwg";
const CONTROLLER_ID: &str = "s.stdio.dwg@ac1024/*#viewer";
//#endregion 🔖️Dialect

//#region 🔖️Command
/// 👁️ The viewer declares no actions, so its typed command channel has exactly one inert variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum DwgAc1024ViewCommand {
    #[default]
    Noop,
}

impl protocol::OpBinary for DwgAc1024ViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(DwgAc1024ViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct DwgAc1024Viewer;

impl ArtifactViewer for DwgAc1024Viewer {
    type Snapshot = DwgSnapshot;
    type Mutation = DwgMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = DwgAc1024ViewCommand;

    const DIALECT: Dialect = DWG_AC1024_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = DWG_AC1024_DOCUMENT_SCHEMA;

    fn reference_birth()->Option<fn()->Result<DwgSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(DwgSnapshot::default())
    })}

    fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<protocol::InteractionTopology, semio_framework_value::ValueError> {
        Ok(topology(doc.snapshot))
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        view_state: &semio_plugin::ViewModel,
        _transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
        _cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let handles = |domain: &str| interaction.selection(domain).ids.iter().filter_map(|id| id.parse().ok()).collect::<Vec<u64>>();
        let revision = doc.render_operation_ref().filter(|_| doc.provisional_generation() == 0).map(|operation| operation.canonical_base_revision);
        canvas::pinned(revision, || render_body(CONTROLLER_ID, body_key, doc.snapshot, handles(main::SPACE_DOMAIN).first().copied().unwrap_or(0), &handles(main::OBJECT_DOMAIN), &handles(main::HIDDEN_DOMAIN), &canvas::peer_selections(interaction, main::OBJECT_DOMAIN), view_state)).map(Some).map_err(Into::into)
    }

    /// 👁️ Structurally read-only: the sole `Noop` variant never carries a config change.
    fn handle(
        _command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _engines: &EngineHandles,
    ) -> Result<ViewEmit<Self::ConfigMutation>, Fault> {
        Ok(ViewEmit::default())
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        render_body(CONTROLLER_ID, body_key, doc.snapshot, 0, &[], &[], &[], view_state)
    }
}

/// 🖼️ Every body of a DWG viewer addressed as `controller`.
pub fn render_body(controller: &str, body_key: &str, snapshot: &DwgSnapshot, space: u64, selection: &[u64], hidden: &[u64], peers: &[(u8, Vec<u64>)], view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    let locale = view_state.locale;
    match body_key {
        main::BODY_KEY => main::render(snapshot, space, selection, hidden, peers, view_state).map(semio_plugin::built_to_component_tree),
        main::LAYERS_WINDOW_KIND_ID => main::layers(controller, snapshot, space, selection, hidden, locale).map(semio_plugin::built_to_component_tree),
        _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
    }
}

/// 🗺️ Selectable objects, layers and layouts.
pub fn topology(snapshot: &DwgSnapshot) -> protocol::InteractionTopology {
    let node = |id: u64| semio_plugin::TopologyNode { id: id.to_string(), granularity: "object".into(), parent: None };
    let objects = canvas::selectable_objects(snapshot).map(node).collect();
    let of = |wanted: fn(&DwgLogicalObjectBody) -> bool| snapshot.drawing.objects.iter().filter(|object| object.body.as_ref().is_some_and(wanted)).map(|object| node(object.handle)).collect();
    let domains = [
        (main::OBJECT_DOMAIN, objects),
        (main::HIDDEN_DOMAIN, of(|body| matches!(body, DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::Layer(_))))),
        (main::SPACE_DOMAIN, of(|body| matches!(body, DwgLogicalObjectBody::Layout(_)))),
    ];
    protocol::InteractionTopology { domains: domains.into_iter().map(|(domain, ordered)| (domain.to_string(), semio_plugin::DomainTopology { ordered })).collect() }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn create_dwg_ac1024_viewer() -> semio_plugin::AppDefinition {
    viewer_definition(Viewer::builder(DWG_AC1024_DIALECT).document(["stdio", "dwgac1024"]))
}

/// 🧱️ The viewer manifest over a builder carrying the dialect of either standard.
pub fn viewer_definition(builder: semio_plugin::app::ViewerBuilder) -> semio_plugin::AppDefinition {
    let [canvas_window, layers_window] = main::definitions();
    let mut definition = builder.icon_id("box").mode_def(view::definition()).default_mode_id(view::DWG_AC1024_VIEW_MODE_ID).window_kind_def(canvas_window).window_kind_def(layers_window).default_layout(view::layout()).build_definition();
    for (id, en, de) in [(main::OBJECT_DOMAIN, "Drawing Objects", "Zeichnungsobjekte"), (main::HIDDEN_DOMAIN, "Hidden Layers", "Verborgene Layer"), (main::SPACE_DOMAIN, "Sheets", "Blätter")] {
        definition.interactions.push(semio_plugin::InteractionDefinition {
            id: id.into(),
            label: semio_ui_locale::LocalizedLabel::native(en, de),
            granularities: vec![semio_plugin::GranularityDefinition { id: "object".into(), label: semio_ui_locale::LocalizedLabel::native("Object", "Objekt"), icon_id: "square".into() }],
            hierarchy: semio_plugin::HierarchyProvider::Flat,
            hover: semio_plugin::HoverSpec::default(),
            selection: semio_plugin::SelectionSpec { modes: vec![semio_plugin::SelectionMode::Multiple], methods: vec![semio_plugin::SelectionMethod::Pick], merges: vec![semio_plugin::MergeMode::Replace, semio_plugin::MergeMode::Additive, semio_plugin::MergeMode::Invertive], transitive: false, broadcast: id == main::OBJECT_DOMAIN },
        });
    }
    for action in semio_plugin::interaction_action_definitions(&definition) {
        if !definition.actions.iter().any(|declared| declared.id == action.id) { definition.actions.push(action); }
    }
    definition
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
