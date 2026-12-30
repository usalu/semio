//! ✏️ DWG AC1024 editor — a 2D CAD editor over the logical drawing: the [canvas window](modes::edit::windows::main), tools run by
//! the [engine](interaction), granular [commands](commands), the [side panels](panels) and the shared Details and Source windows.

use crate::editor::dwg_ac1024::commands::{self, DOMAIN, GRANULARITY, SPACE_DOMAIN, SPACE_GRANULARITY};
use crate::editor::dwg_ac1024::modes::edit;
use crate::editor::dwg_ac1024::{clipboard, interaction, labels, panels};
use crate::editor::dwg_ac1024::modes::edit::windows::main;
use crate::editor::dwg_ac1024::session::DwgSession;
use crate::viewer::dwg_ac1024::canvas;
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_plugin::{built_to_component_tree, AppDefinition, ArtifactView, ComponentTree, Editor, InteractionDefinition, UiAssemblyResult};
use semio_s_artifact_stdio_contract::editing;
use semio_ui_locale::{Label, Locale};

pub use semio_s_artifact_stdio_dwg_mutations::standards::v_ac1024::subsets::any::schema::mutations::DwgMutation;
pub use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;

//#region 🔖️Dialect
pub const DWG_AC1024_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dwg", standard: StandardId("ac1024"), subset: SubsetId::ANY };
pub const DOCUMENT_SCHEMA: &str = "stdio.dwg";
pub const DWG_AC1024_DOCUMENT_SCHEMA: &str = DOCUMENT_SCHEMA;
//#endregion 🔖️Dialect

/// 📚️ The snapshot an example id loads.
pub fn example_snapshot(example_id: &str) -> DwgSnapshot {
    use semio_s_artifact_stdio_dwg_examples::examples::{architectural, demo};
    if example_id == architectural::ID {
        architectural::snapshot()
    } else if example_id == demo::ID {
        demo::snapshot()
    } else {
        new_drawing()
    }
}

/// 🆕️ An empty drawing that is a complete document: layer `0`, the standard styles and both spaces, ready to save as DWG.
pub fn new_drawing() -> DwgSnapshot {
    use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgDrawing;
    DwgSnapshot::from_drawing(&DwgDrawing::default()).expect("the empty drawing is a document")
}

#[derive(Default, Clone, Copy)]
pub struct DwgAc1024Editor;

/// 🧬️ Implements the DWG editor of one standard for `$editor`; both standards share every tool, panel and codec.
#[macro_export]
macro_rules! dwg_editor {
    (editor: $editor:ident, dialect: $dialect:ident, format_kind: $format_kind:literal, controller: $controller:literal, owner_file: $owner_file:literal, edit_rules: $edit_rules:path) => {
const _: () = {
use semio_framework_2d_compute::EngineHandles;
use semio_plugin::{ArtifactEditor, ArtifactView, ComponentTree, ConfigView, DraftView, Effect, Emit, Fault, NoConfig, NoConfigMutation, NoDraft, NoDraftMutation, NoPresence, NoPresenceMutation, UiAssemblyResult};
use semio_s_artifact_stdio_contract::editing::{self, BoundedNativeEditingEditor, SnapshotEditingCommand};
impl $crate::editor::dwg_ac1024::commands::DwgCommandCarrier for $editor {
    fn dwg_command(command: &Self::Command) -> Option<&$crate::editor::dwg_ac1024::commands::DwgEditorCommand> {
        match command {
            SnapshotEditingCommand::Native(command) => Some(command),
            SnapshotEditingCommand::Edit(_) => None,
        }
    }
    fn dwg_mutation(mutation: $crate::editor::dwg_ac1024::DwgMutation) -> Self::Mutation {
        mutation
    }
    fn dwg_example(example_id: &str) -> Vec<Effect> {
        vec![semio_s_artifact_stdio_contract::load_example_effect(&$crate::editor::dwg_ac1024::example_snapshot(example_id), $crate::editor::dwg_ac1024::DOCUMENT_SCHEMA)]
    }
}

impl ArtifactEditor for $editor {
    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        use semio_s_artifact_stdio_dwg_examples::examples::{architectural, demo};
        vec![architectural::source(), demo::source()]
    }
    type Snapshot = $crate::editor::dwg_ac1024::DwgSnapshot;
    type Mutation = $crate::editor::dwg_ac1024::DwgMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = semio_plugin::NoTransient;
    type TransientMutation = semio_plugin::NoTransientMutation;
    type Command = SnapshotEditingCommand<$crate::editor::dwg_ac1024::commands::DwgEditorCommand>;

    fn register_window_transient_owners(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), semio_plugin::Fault> {
        $crate::editor::dwg_ac1024::transient::register(registry)
    }

    fn retained_window_transient_target<'a>(command: &'a Self::Command, view: Option<&'a semio_plugin::ViewModel>) -> Result<Option<(&'a str, &'static str)>, semio_plugin::Fault> {
        Ok(match command {
            SnapshotEditingCommand::Native(_) => view.and_then($crate::editor::dwg_ac1024::commands::canvas_window).map(|id| (id, $crate::editor::dwg_ac1024::commands::WINDOW_KIND_ID)),
            _ => None,
        })
    }

    fn render_window_transient_target<'a>(body_key: &str, view_state: &'a semio_plugin::ViewModel) -> Option<(&'a str, &'static str)> {
        match body_key {
            $crate::editor::dwg_ac1024::panels::LAYERS_WINDOW_KIND_ID | $crate::editor::dwg_ac1024::panels::PROPERTIES_WINDOW_KIND_ID | $crate::editor::dwg_ac1024::panels::DRAWING_WINDOW_KIND_ID =>
                $crate::editor::dwg_ac1024::commands::canvas_window(view_state).map(|id| (id, $crate::editor::dwg_ac1024::commands::WINDOW_KIND_ID)),
            _ => None,
        }
    }

    const DIALECT: Dialect = $dialect;
    const DOCUMENT_SCHEMA: &'static str = $crate::editor::dwg_ac1024::DOCUMENT_SCHEMA;

    /// 📂️ Opening a natural file or a document pack is the whole-document LOAD (genesis path), never a history mutation.
    fn import_media(port: &str, media: &semio_plugin::app::Media, _doc: &ArtifactView<'_, Self::Snapshot>) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, semio_plugin::MediaError> {
        semio_s_artifact_stdio_contract::import_media_as_load::<Self>(port, media)
    }

    fn natural_file_codec() -> Option<semio_plugin::NaturalFileCodec> {
        Some(semio_plugin::NaturalFileCodec { format_kind: $format_kind, extension: ".dwg", media_type: "image/vnd.dwg", binary: true })
    }

    fn encode_natural_file(snapshot: &Self::Snapshot) -> Result<Vec<u8>, semio_plugin::MediaError> {
        if let Some(refusal) = $crate::editor::dwg_ac1024::overwrite_refusal(snapshot) {
            return Err(semio_plugin::MediaError::Payload("artifact:native".into(), refusal));
        }
        semio_s_artifact_stdio_dwg_write::standards::v_ac1024::subsets::any::io::export::encode_dwg(snapshot).map_err(|error| semio_plugin::MediaError::Payload("artifact:native".into(), error.to_string()))
    }

    fn decode_natural_file(bytes: &[u8]) -> Result<Self::Snapshot, semio_plugin::MediaError> {
        semio_s_artifact_stdio_dwg_read::standards::v_ac1024::subsets::any::io::import::decode_dwg(bytes).map_err(|error| semio_plugin::MediaError::Payload("artifact:native".into(), error))
    }

    semio_s_artifact_stdio_contract::snapshot_details_editor_support! {
        owner_file: $owner_file,
        controller: $controller,
        artifact_schema: "stdio.dwg",
        preparation: "stdio-dwg-snapshot-edit",
        bounded_native: true
    }

    fn fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
        $crate::editor::dwg_ac1024::commands::fault_notices()
    }

    fn command_id(command: &Self::Command) -> &'static str {
        editing::snapshot_editing_command_id(command, |native| $crate::editor::dwg_ac1024::commands::action_id(&native.action).unwrap_or("unknown-action"))
    }

    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        editing::snapshot_editing_command_from_action(action, args.as_ref(), $crate::editor::dwg_ac1024::commands::DwgEditorCommand::new)
    }

    fn clipboard_media_type() -> Option<semio_plugin::MediaType> {
        Some($crate::editor::dwg_ac1024::clipboard::media_type())
    }

    fn copy_fragment(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, interaction: &semio_plugin::app::InteractionView<'_>) -> Result<semio_plugin::kernel::ClipboardFragment, semio_plugin::kernel::ClipboardError> {
        $crate::editor::dwg_ac1024::clipboard::copy(doc.snapshot, &interaction.selection($crate::editor::dwg_ac1024::commands::DOMAIN).ids, $controller)
    }

    fn cut_operations(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, interaction: &semio_plugin::app::InteractionView<'_>) -> Vec<Self::Mutation> {
        $crate::editor::dwg_ac1024::clipboard::cut(doc.snapshot, &interaction.selection($crate::editor::dwg_ac1024::commands::DOMAIN).ids).unwrap_or_default()
    }

    fn paste_placement(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, interaction: &semio_plugin::app::InteractionView<'_>, placement: semio_plugin::kernel::PastePlacement) -> Result<semio_plugin::kernel::PastePlacement, semio_plugin::kernel::ClipboardError> {
        let shown = interaction.selection($crate::editor::dwg_ac1024::commands::SPACE_DOMAIN).ids.first().and_then(|id| id.parse().ok());
        Ok($crate::editor::dwg_ac1024::clipboard::place(doc.snapshot, &interaction.selection($crate::editor::dwg_ac1024::commands::DOMAIN).ids, shown, placement))
    }

    fn paste_operations(doc: &ArtifactView<'_, Self::Snapshot>, fragment: &semio_plugin::kernel::ClipboardFragment, placement: &semio_plugin::kernel::PastePlacement) -> Result<Vec<Self::Mutation>, semio_plugin::kernel::ClipboardError> {
        $crate::editor::dwg_ac1024::clipboard::paste(doc.snapshot, fragment, placement)
    }

    fn context_menu_with_request_context(request: &semio_plugin::ContextMenuRequest, _doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel, interaction: &semio_plugin::app::InteractionView<'_>, registry: &semio_plugin::AppActionRegistry) -> Vec<semio_plugin::ContextMenuItemSpec> {
        $crate::editor::dwg_ac1024::context_rows(request, &interaction.selection($crate::editor::dwg_ac1024::commands::DOMAIN).ids, view_state, registry)
    }

    fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<semio_plugin::InteractionTopology, semio_framework_value::ValueError> {
        Ok($crate::editor::dwg_ac1024::topology(doc.snapshot))
    }

    fn reference_birth() -> Option<fn() -> Result<$crate::editor::dwg_ac1024::DwgSnapshot, semio_plugin::Fault>> {
        Some(|| Ok($crate::editor::dwg_ac1024::new_drawing()))
    }

    fn handle(
        command: &Self::Command,
        doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        interaction: &semio_plugin::app::InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, Fault> {
        match command {
            SnapshotEditingCommand::Edit(event) => <Self as editing::SnapshotEditingEditor>::snapshot_edit_emit(event, doc.snapshot),
            SnapshotEditingCommand::Native(command) if command.action == "setActiveExample" => {
                let id = command.arguments().and_then(|args| $crate::editor::dwg_ac1024::interaction::DwgArgs(Some(&args)).text("exampleId").map(str::to_string)).unwrap_or_default();
                Ok(Emit { effects: <Self as $crate::editor::dwg_ac1024::commands::DwgCommandCarrier>::dwg_example(&id), ..Default::default() })
            }
            SnapshotEditingCommand::Native(command) => {
                let selection: Vec<u64> = interaction.selection($crate::editor::dwg_ac1024::commands::DOMAIN).ids.iter().filter_map(|id| id.parse().ok()).collect();
                let outcome = $crate::editor::dwg_ac1024::commands::run(doc.snapshot, &selection, &mut $crate::editor::dwg_ac1024::session::DwgSession::default(), None, command).map_err(|fault| $crate::editor::dwg_ac1024::commands::refuse(&fault))?;
                Ok($crate::editor::dwg_ac1024::commands::emission(outcome, None, |mutation| mutation))
            }
        }
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> UiAssemblyResult<ComponentTree> {
        $crate::editor::dwg_ac1024::render_body($controller, body_key, doc, view_state, &$crate::editor::dwg_ac1024::session::DwgSession::default(), &[], &[])
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        view_state: &semio_plugin::ViewModel,
        transient_view: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &semio_plugin::app::InteractionView<'_>,
        _cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<ComponentTree> {
        let session_text = transient_view.window::<$crate::editor::dwg_ac1024::transient::DwgCanvasTransientOwner>()
            .or_else(|| doc.linked_window_transient().and_then(|window| window.get::<$crate::editor::dwg_ac1024::transient::DwgCanvasTransientOwner>()))
            .map_or("", |state| state.session.as_str());
        let session = $crate::editor::dwg_ac1024::session::DwgSession::decode(session_text);
        let selection: Vec<u64> = interaction.selection($crate::editor::dwg_ac1024::commands::DOMAIN).ids.iter().filter_map(|id| id.parse().ok()).collect();
        let active = $crate::editor::dwg_ac1024::commands::active_gesture(view_state);
        let peers = $crate::viewer::dwg_ac1024::canvas::peer_selections(interaction, $crate::editor::dwg_ac1024::commands::DOMAIN);
        let mut session = session;
        let document = $crate::editor::dwg_ac1024::commands::document_of(doc.snapshot);
        if session.document != 0 && session.document != document { session.reset(document); }
        session.adopt_tool(active.as_deref().unwrap_or("select"));
        let revision = doc.render_operation_ref().filter(|_| doc.provisional_generation() == 0).map(|operation| operation.canonical_base_revision);
        $crate::viewer::dwg_ac1024::canvas::pinned(revision, || $crate::editor::dwg_ac1024::render_body($controller, body_key, doc, view_state, &session, &selection, &peers)).map(Some).map_err(Into::into)
    }
}

impl editing::SnapshotEditingEditor for $editor {
    fn snapshot_edit_event(command: &Self::Command) -> Option<&editing::SnapshotEditEvent> {
        match command { SnapshotEditingCommand::Edit(event) => Some(event), _ => None }
    }
    fn snapshot_edit_rules() -> &'static editing::EditRules {
        &$edit_rules
    }
}

impl BoundedNativeEditingEditor for $editor {
    const NATIVE_TOOL_IDS: &'static [&'static str] = $crate::editor::dwg_ac1024::commands::TOOL_IDS;
    const NATIVE_PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = $crate::editor::dwg_ac1024::commands::PUBLICATION_CONTRACTS;
    const NATIVE_PAYLOAD_SCHEMA: &'static str = $crate::editor::dwg_ac1024::commands::PAYLOAD_SCHEMA;
    const NATIVE_MAXIMUM_WORK_ITEMS: usize = 8;

    fn native_edit_mutations(_command: &Self::Command, _snapshot: &Self::Snapshot) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, Fault> {
        Err(Fault::from("stdio-dwg-native-work-required"))
    }

    fn native_edit_work(tool_id: &'static str) -> Box<dyn semio_plugin::retained_command::ArtifactCommandWork<semio_plugin::EditorApp<Self>>> {
        Box::new($crate::editor::dwg_ac1024::commands::DwgEditorWork::<Self>::new(tool_id))
    }
}
};
    };
}

crate::dwg_editor!(editor: DwgAc1024Editor, dialect: DWG_AC1024_DIALECT, format_kind: "s.stdio.dwg@ac1024", controller: "s.stdio.dwg@ac1024/*#editor", owner_file: "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🦀️.rs", edit_rules: crate::editor::dwg_ac1024::edit_rules::EDIT_RULES);

/// 🛑️ Why saving over the file this document was read from is refused: it holds content that was never loaded.
pub fn overwrite_refusal(snapshot: &DwgSnapshot) -> Option<String> {
    let missing = snapshot.not_loaded();
    if missing.is_empty() { return None; }
    let listed = missing.iter().map(|(kind, count)| format!("{kind} ×{count}")).collect::<Vec<_>>().join(", ");
    Some(format!(
        "Not saved: saving would delete content of this file that was not loaded ({listed}). Use “Save Copy Without Missing Content” in Sheets and Blocks.\nNicht gespeichert: Speichern würde nicht geladene Inhalte dieser Datei löschen ({listed}). Verwenden Sie „Kopie ohne fehlende Inhalte speichern“ unter Blätter und Blöcke."
    ))
}

/// 🖼️ Every body of a DWG editor addressed as `controller`.
pub fn render_body(controller: &'static str, body_key: &str, doc: &ArtifactView<'_, DwgSnapshot>, view_state: &semio_plugin::ViewModel, session: &DwgSession, selection: &[u64], peers: &[(u8, Vec<u64>)]) -> UiAssemblyResult<ComponentTree> {
    let locale: Locale = view_state.locale;
    match body_key {
        main::BODY_KEY => main::render(controller, doc.snapshot, session, selection, peers, view_state).map(built_to_component_tree),
        panels::LAYERS_WINDOW_KIND_ID => panels::layers(controller, doc.snapshot, session, selection, locale).map(built_to_component_tree),
        panels::PROPERTIES_WINDOW_KIND_ID => panels::properties(controller, doc.snapshot, session, selection, locale).map(built_to_component_tree),
        panels::DRAWING_WINDOW_KIND_ID => panels::drawing(controller, doc.snapshot, session, locale).map(built_to_component_tree),
        editing::ARTIFACT_TREE_BODY_KEY => editing::render_artifact_tree_snapshot(doc, view_state, controller).map(built_to_component_tree),
        editing::SNAPSHOT_DETAILS_BODY_KEY => editing::render_snapshot_details(doc, locale, controller, &semio_plugin::TreeWindows::for_body(view_state, editing::SNAPSHOT_DETAILS_BODY_KEY)).map(built_to_component_tree),
        editing::SNAPSHOT_SOURCE_BODY_KEY => editing::render_snapshot_source(doc, locale).map(built_to_component_tree),
        _ => semio_plugin::built_text_to_component_tree(Label::data(format!("{}: {body_key}", labels::pick(locale, "Unknown body", "Unbekannter Bereich")))),
    }
}

/// 🖱️ The rows of a right click or menu key: clipboard and object commands for the selection, view commands otherwise.
pub fn context_rows(request: &semio_plugin::ContextMenuRequest, selection: &[String], view_state: &semio_plugin::ViewModel, registry: &semio_plugin::AppActionRegistry) -> Vec<semio_plugin::ContextMenuItemSpec> {
    if !request.surface.as_ref().is_some_and(|surface| surface.kind == "canvas2d") { return Vec::new(); }
    let groups: &[&[&str]] = if selection.is_empty() {
        &[&["paste"], &["select-all-objects", "zoom-extents"], &["toggle-grid", "toggle-object-snap", "toggle-ortho", "toggle-lineweights", "cycle-background"]]
    } else {
        &[&["cut", "copy", "paste"], &["duplicate-selection", "erase-selection"], &["explode-selection", "join-selection", "reverse-selection", "bring-to-front", "send-to-back", "hide-selection", "match-properties"], &["select-similar", "invert-selection", "zoom-selection"]]
    };
    let mut menu = semio_plugin::Menu::of(registry, view_state);
    for (at, group) in groups.iter().enumerate() {
        if at > 0 { menu = menu.separator(); }
        for &command in *group { menu = menu.command(command); }
    }
    menu.build()
}

/// 🗺️ The selectable objects of every space, and the spaces that can be shown. Both domains are flat, so the framework asks
/// only to select everything and a pick or an edit never lists the drawing.
pub fn topology(snapshot: &DwgSnapshot) -> semio_plugin::InteractionTopology {
    let node = |handle: u64, granularity: &str| semio_plugin::TopologyNode { id: handle.to_string(), granularity: granularity.into(), parent: None };
    let ordered = canvas::selectable_objects(snapshot).map(|handle| node(handle, GRANULARITY)).collect();
    let spaces = std::iter::once(0).chain(panels::layouts(snapshot).into_iter().map(|(handle, _)| handle)).map(|handle| node(handle, SPACE_GRANULARITY)).collect();
    semio_plugin::InteractionTopology { domains: std::collections::BTreeMap::from([(DOMAIN.to_string(), semio_plugin::DomainTopology { ordered }), (SPACE_DOMAIN.to_string(), semio_plugin::DomainTopology { ordered: spaces })]) }
}

//#region 🔖️Manifest
/// 🕹️ Declares the selection domain of drawing objects.
pub fn interaction_definitions() -> Vec<InteractionDefinition> {
    vec![InteractionDefinition {
        id: DOMAIN.into(),
        label: labels::label("Drawing Objects", "Zeichnungsobjekte"),
        granularities: vec![semio_plugin::GranularityDefinition { id: GRANULARITY.into(), label: labels::label("Object", "Objekt"), icon_id: "square".into() }],
        hierarchy: semio_plugin::HierarchyProvider::Flat,
        hover: semio_plugin::HoverSpec::default(),
        selection: semio_plugin::SelectionSpec {
            modes: vec![semio_plugin::SelectionMode::Multiple, semio_plugin::SelectionMode::Single],
            methods: vec![semio_plugin::SelectionMethod::Pick, semio_plugin::SelectionMethod::Rectangle],
            merges: vec![semio_plugin::MergeMode::Replace, semio_plugin::MergeMode::Additive, semio_plugin::MergeMode::Subtractive, semio_plugin::MergeMode::Invertive],
            transitive: false,
            broadcast: true,
        },
    },
    InteractionDefinition {
        id: SPACE_DOMAIN.into(),
        label: labels::label("Shown Space", "Gezeigter Bereich"),
        granularities: vec![semio_plugin::GranularityDefinition { id: SPACE_GRANULARITY.into(), label: labels::label("Model or Layout", "Modell oder Layout"), icon_id: "square".into() }],
        hierarchy: semio_plugin::HierarchyProvider::Flat,
        hover: semio_plugin::HoverSpec::default(),
        selection: semio_plugin::SelectionSpec {
            modes: vec![semio_plugin::SelectionMode::Single],
            methods: vec![semio_plugin::SelectionMethod::Pick],
            merges: vec![semio_plugin::MergeMode::Replace],
            transitive: false,
            broadcast: false,
        },
    }]
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn create_dwg_ac1024_editor() -> AppDefinition {
    editor_definition(Editor::builder(DWG_AC1024_DIALECT).document(["stdio", "dwgac1024"]))
}

/// 🧱️ The editor manifest over a builder carrying the dialect of either standard.
pub fn editor_definition(builder: semio_plugin::app::EditorBuilder) -> AppDefinition {
    use semio_s_artifact_stdio_dwg_examples::examples::{architectural, demo};
    let mut builder = builder.icon_id("box").mode_def(edit::definition()).default_mode_id(edit::DWG_AC1024_EDIT_MODE_ID).window_kind_def(main::definition());
    for window in panels::definitions() {
        builder = builder.window_kind_def(window);
    }
    builder = builder.window_kind_def(editing::snapshot_details_window_definition()).window_kind_def(editing::snapshot_source_window_definition()).default_layout(edit::layout());
    for interaction in interaction_definitions() {
        builder = builder.interaction(interaction);
    }
    for tool in commands::tools() {
        builder = builder.tool(tool);
    }
    for utility in commands::utilities() {
        builder = builder.utility(utility);
    }
    builder = builder.command(semio_s_artifact_stdio_contract::set_active_example_command())
        .command_args(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, semio_s_artifact_stdio_contract::set_active_example_args(&[(architectural::ID, architectural::label()), (demo::ID, demo::label())], architectural::ID))
        .action_destructive(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID)
        .action_describe(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, semio_s_artifact_stdio_contract::set_active_example_description())
        .action_interactive_job(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, semio_plugin::InteractiveJobClassification::Migrated);
    for command in commands::commands() {
        builder = builder.command(command);
    }
    for id in ["erase-selection", "delete-layer", "delete-block", "delete-layout", "purge-unused"] {
        builder = builder.action_destructive(id);
    }
    for &(keys, action) in commands::KEYBINDINGS {
        builder = builder.keybinding(keys, action);
    }
    let mut definition = editing::snapshot_edit_commands_with(builder).build_definition();
    for action in semio_plugin::interaction_action_definitions(&definition) {
        if !definition.actions.iter().any(|declared| declared.id == action.id) {
            definition.actions.push(action);
        }
    }
    definition
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

#[cfg(test)]
mod artifact_tree_contract {
    /// 🧪️ The manifest declares the artifact tab and the editor renders its tree of entity rows.
    #[test]
    fn declares_the_artifact_tab_and_renders_a_non_empty_entity_tree() {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let definition = super::create_dwg_ac1024_editor();
        let tree = semio_s_artifact_stdio_contract::editing::check_artifact_tree_contract::<super::DwgAc1024Editor>(&definition, &(<super::DwgAc1024Editor as semio_plugin::ArtifactEditor>::reference_birth().expect("reference birth"))().expect("reference document")).unwrap_or_else(|reason| panic!("{reason}"));
        let projection = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap_or_else(|reason| panic!("artifact tree projection: {reason}"));
        semio_plugin::artifact_app_laws::assert_artifact_panel_tree(&definition, &projection);
    }
}
