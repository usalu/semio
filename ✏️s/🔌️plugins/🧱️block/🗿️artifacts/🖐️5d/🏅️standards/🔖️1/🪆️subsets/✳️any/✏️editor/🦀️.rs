//! 👯️ Block 5D play app — the `ArtifactEditor` impl (dispatch-only), the aggregated command enum and
//! the manifest stitch.
//!
//! Everything substantive lives in a taxonomy node: command bodies in `🎮️commands/*`, the board/world
//! windows in `🎭️modes/✏️edit/🪟️windows/*`, panel trees in `📌️panels/*`, labels in `🦀️terminology.rs`,
//! view state in `🦀️config.rs`, document-side compute in `crate::standards::v1::subsets::any::schema`/
//! `crate::standards::v1::subsets::any::schema::inferences`, and this app's own typed media I/O surface (below —
//! constitutional: general, an artifact must never depend on an app, so it lives here rather than under
//! `🗿️artifacts`).

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_artifact_block_5d_mutations::Block5dMutation;
use semio_s_artifact_block_5d_model::{artifact_kind, Block5dSnapshot, BLOCK_5D_SCHEMA};
use crate::commands::patch_part_kind;
use crate::commands::{export_snapshot, import_snapshot, open_import_snapshot};
use semio_s_plugin_block_exchange::Publication;
use crate::commands::{add_grip, remove_grip};
use crate::commands::{add_grip_kind, remove_grip_kind};
use crate::commands::{edit, set_active_example};
use crate::commands::{add_attribute, add_author, add_compatibility_rule, add_representation, delete_selection, duplicate_selection, patch_entity, remove_entity, set_camera};
use crate::commands::{focus_selection, import_mesh, open_import_mesh, rotate_selection, translate_selection};
use crate::config::{Block5dConfig, Block5dConfigMutation};
use crate::modes::edit as edit_mode;
use crate::modes::edit::windows::{board, world};
use crate::panels::{document as document_panel, inspection as inspection_panel};
use crate::terminology::block5d_labels;
use crate::terminology::Block5dLabels;
use semio_framework::{DomainTopology, GranularityDefinition, HierarchyProvider, HoverSpec, InteractionDefinition, InteractionRef, InteractionTopology, InteractiveJobClassification, MergeMode, SelectionMethod, SelectionMode, SelectionSpec, ToolExecutionContract, ToolFactoryKey, ToolJobFactoryError, TopologyNode};
use semio_plugin::app::{Dialect, InteractionView};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactOwnedToolJobFactory;
use semio_plugin::ArtifactOwnedToolJobRequest;
use semio_plugin::ArtifactToolFactoryRegistry;
use semio_plugin::ArtifactToolPublicationContract;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactView;
use semio_plugin::AppActionRegistry;
use semio_plugin::CommandDefinition;
use semio_plugin::ContextMenuItemSpec;
use semio_plugin::ContextMenuRequest;
use semio_plugin::FaultCode;
use semio_plugin::FaultOrigin;
use semio_plugin::Menu;
use semio_plugin::ConfigView;
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::EditorApp;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::kernel::{ClipboardError, ClipboardFragment, PastePlacement};
use semio_plugin::Media;
use semio_plugin::MediaClass;
use semio_plugin::MediaError;
use semio_plugin::MediaForm;
use semio_plugin::MediaPayload;
use semio_plugin::MediaType;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_framework_pack_json::Value;
use std::collections::BTreeMap;
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Constants
pub const BLOCK5D_PLAY_APP_ID: &str = "block5d-play";
/// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: the framework-owned hover/selection
/// domain over this app's rim-grip templates ("grip" granularity, the default) and grip-kind catalog
/// ("gripKind" granularity) — replaces the deleted `Block5dConfig.selected_ids`.
pub const BLOCK5D_INTERACTION_GRIP: &str = "grip";
pub const BLOCK5D_GRANULARITY_GRIP: &str = "grip";
pub const BLOCK5D_GRANULARITY_GRIP_KIND: &str = "gripKind";
pub const BLOCK5D_GRANULARITY_REPRESENTATION: &str = "representation";
const BLOCK5D_CATALOG_KIND: &str = "kit.catalog.5d";
const BLOCK5D_CATALOG_BUNDLE_KIND: &str = "kit.catalog.5d.bundle";
const BLOCK5D_CATALOG_BUNDLE_OUTPUT: &str = "catalog-bundle:out";
const BLOCK5D_GEOMETRY_OUTPUT: &str = "geometry:out";

/// 🗂️ Declares the dimensional catalog media emitted by Block 5D.
fn block5d_catalog_artifact_kind() -> semio_framework::ArtifactKindSpec {
    let mut spec = semio_s_plugin_block_catalog::artifact_kind();
    spec.id = BLOCK5D_CATALOG_KIND.into();
    spec.label = LocalizedLabel::native("5D Kit Catalog", "5D-Kit-Katalog");
    spec.source_format = BLOCK5D_CATALOG_KIND.into();
    spec.schema = semio_s_artifact_block_5d_io_write::puzzle_catalog::PUZZLE5D_GEOMETRY_SCHEMA.into();
    spec.dimension = "5d".into();
    spec
}

/// 🎒️ Declares the separately negotiated intrinsic 5D catalog archive.
fn block5d_catalog_bundle_artifact_kind() -> semio_framework::ArtifactKindSpec {
    let mut spec = block5d_catalog_artifact_kind();
    spec.id = BLOCK5D_CATALOG_BUNDLE_KIND.into();
    spec.label = LocalizedLabel::native("5D Kit Catalog Bundle", "5D-Kit-Katalogpaket");
    spec.source_format = BLOCK5D_CATALOG_BUNDLE_KIND.into();
    spec.schema = semio_s_artifact_block_5d_io_write::puzzle_catalog::PUZZLE5D_BUNDLE_SCHEMA.into();
    spec
}

/// 🎯️ One action binding addressed at this app — the single factory every taxonomy node's chrome
/// (`📌️panels/*`, `🎮️commands/*`)? builds its `on_change`/item actions with.
pub fn block5d_action(action: &str, args: Option<semio_plugin::UiValue>) -> semio_plugin::UiAssemblyResult<(semio_plugin::ActionId, Option<semio_plugin::UiValue>)> {
    semio_plugin::ActionFactory::new(BLOCK5D_PLAY_APP_ID).action(action, args)
}

/// 🏷️ Admits one fixed UI contract label — the type every contract node builder takes, distinct from
/// the SDK's retained authoring `Label`.
pub fn ui_label(value: impl AsRef<str>) -> semio_plugin::UiAssemblyResult<semio_ui_contract::Label> {
    semio_ui_contract::Label::try_from(value.as_ref()).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "block5d UI label admission failed"))
}

/// 🧱️ Admits one fixed UI text action value without JSON staging.
pub fn ui_value_text(value: impl AsRef<str>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    semio_plugin::UiText::try_from_str(value.as_ref())
        .map(semio_plugin::UiValue::Text)
        .ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI text admission failed"))
}

/// 🔘️ Admits one boolean UI action value.
pub fn ui_value_bool(value: bool) -> semio_plugin::UiValue {
    semio_plugin::UiValue::Bool(value)
}

/// 🔢️ Admits one numeric UI action value.
pub fn ui_value_number(value: impl Into<f64>) -> semio_plugin::UiValue {
    semio_plugin::UiValue::Number(value.into())
}

/// 📚️ Admits one fixed UI list action value without dynamic staging.
pub fn ui_value_list(values: impl IntoIterator<Item = semio_plugin::UiValue>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    let mut builder = semio_plugin::UiListBuilder::try_new()
        .ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI list admission failed"))?;
    for value in values {
        builder
            .push(value)
            .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI list item admission failed"))?;
    }
    Ok(semio_plugin::UiValue::List(builder.finish()))
}

/// 🗺️ Admits one ordered fixed UI map action value without JSON staging.
pub fn ui_value_map(values: impl IntoIterator<Item = (&'static str, semio_plugin::UiValue)>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    let mut builder = semio_plugin::UiMapBuilder::try_new()
        .ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI map admission failed"))?;
    for (key, value) in values {
        builder
            .push(key.to_owned(), value)
            .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI map entry admission failed"))?;
    }
    Ok(semio_plugin::UiValue::Map(builder.finish()))
}

/// 📋️ The schema id of copied grips and grip kinds.
pub const BLOCK5D_CLIPBOARD_SCHEMA: &str = "block.5d.clipboard";

/// 📏️ The rows one menu level shows before the organizer folds the rest into a group it cannot name.
const BLOCK5D_MENU_ROWS: usize = 9;

/// 🎯️ The entry `id` names, whether written as a target, as a world marker `part:grip` or as a bare id.
fn menu_target(snapshot: &Block5dSnapshot, id: &str) -> Option<String> {
    let kind = [entities::GRIP_TARGET, entities::GRIP_KIND_TARGET, entities::REPRESENTATION_TARGET].into_iter().find(|prefix| id.starts_with(prefix));
    let bare = id.rsplit(':').next().unwrap_or(id);
    let fits = |prefix: &str| kind.is_none_or(|kind| kind == prefix);
    if fits(entities::GRIP_TARGET) && snapshot.grips.iter().any(|grip| grip.id == bare) {
        Some(format!("{}{bare}", entities::GRIP_TARGET))
    } else if fits(entities::GRIP_KIND_TARGET) && snapshot.grip_kinds.iter().any(|row| row.id == bare) {
        Some(format!("{}{bare}", entities::GRIP_KIND_TARGET))
    } else if fits(entities::REPRESENTATION_TARGET) && snapshot.representations.iter().any(|row| row.id == bare) {
        Some(format!("{}{bare}", entities::REPRESENTATION_TARGET))
    } else {
        None
    }
}

/// 🎯️ The entries a menu acts on: what the surface showed as selected when it was opened, else the interaction
/// selection; the pointed entry alone when it lies outside those, and none over the part body.
fn menu_targets(request: &ContextMenuRequest, snapshot: &Block5dSnapshot, selected: &[String]) -> Vec<String> {
    let surface = request.surface.as_ref();
    let mut held: Vec<String> = surface.map_or_else(Vec::new, |surface| surface.selection.iter().flat_map(|group| group.ids.iter().filter_map(|id| menu_target(snapshot, id))).collect());
    if held.is_empty() {
        held = selected.iter().filter_map(|id| menu_target(snapshot, id)).collect();
    }
    match surface.and_then(|surface| surface.hits.first()) {
        Some(hit) => match menu_target(snapshot, &hit.id) {
            Some(hit) if held.contains(&hit) => held,
            Some(hit) => vec![hit],
            None => Vec::new(),
        },
        None => held,
    }
}

fn menu_row(id: impl Into<String>, label: impl Into<String>, icon: &str, action: &str, args: Option<Value>, destructive: bool) -> ContextMenuItemSpec {
    ContextMenuItemSpec {
        id: id.into(),
        label: Some(label.into()),
        icon: Some(icon.into()),
        action: Some(action.into()),
        args: args.map(|value| semio_framework_pack_json::to_dsl_value(&value)),
        destructive: destructive.then_some(true),
        ..Default::default()
    }
}

/// 🗑️ What the delete row says it removes, with the number when there are several.
fn delete_label(targets: &[String], labels: &Block5dLabels) -> String {
    let count = targets.len();
    let all = |prefix: &str| targets.iter().all(|target| target.starts_with(prefix));
    let (one, many) = if all(entities::GRIP_TARGET) {
        (&labels.delete_grip, &labels.delete_grips)
    } else if all(entities::GRIP_KIND_TARGET) {
        (&labels.delete_grip_kind, &labels.delete_grip_kinds)
    } else if all(entities::REPRESENTATION_TARGET) {
        (&labels.delete_representation, &labels.delete_representations)
    } else {
        (&labels.delete_entries, &labels.delete_entries)
    };
    if count == 1 { one.as_str().to_string() } else { format!("{} ({count})", many.as_str()) }
}

/// 🎨️ One row per grip kind for the targeted grips; past [`BLOCK5D_MENU_ROWS`] the list continues in a submenu.
fn kind_rows<'a>(menu: Menu<'a>, kinds: &[semio_s_artifact_block_5d_model::Block5dGripKind], grips: &[String], labels: &Block5dLabels) -> Menu<'a> {
    use semio_framework_pack_json::json;
    let direct = if kinds.len() > BLOCK5D_MENU_ROWS { BLOCK5D_MENU_ROWS - 1 } else { kinds.len() };
    let menu = kinds[..direct].iter().fold(menu, |menu, kind| {
        let label = [&kind.label, &kind.name, &kind.id].into_iter().find(|text| !text.is_empty()).map_or("", String::as_str);
        menu.item(menu_row(format!("kind:{}", kind.id), label, "circle-dot", "patchEntity", Some(json!({ "entity": "grip", "ids": grips.to_vec(), "field": "gripKind", "value": kind.id.as_str() })), false))
    });
    if direct == kinds.len() {
        return menu;
    }
    menu.submenu("more-kinds", labels.more_kinds.as_str(), "circle-dot", |more| kind_rows(more, &kinds[direct..], grips, labels))
}

/// 📤️ One export entry per format, mesh formats first and the other formats in their own submenu.
fn export_menu<'a>(menu: Menu<'a>, labels: &Block5dLabels, view_state: &semio_plugin::ViewModel) -> Menu<'a> {
    use semio_framework_pack_json::json;
    let format = semio_s_plugin_block_exchange::puzzle_format_arg();
    let semio_framework::ArgSchema::String { options, .. } = &format.schema else { return menu };
    let mesh = |value: &str| semio_s_plugin_block_exchange::mesh_export::MESH_FILE_FORMATS.contains(&value);
    let entry = |menu: Menu<'a>, option: &semio_framework::ActionArgOption| {
        menu.item(menu_row(format!("export:{}", option.value), option.label.resolve(view_state.terminology, view_state.locale), "download", "exportSnapshot", Some(json!({ "format": option.value.as_str() })), false))
    };
    menu.submenu("export", labels.export_file.as_str(), "download", |submenu| {
        options.iter().filter(|option| mesh(&option.value)).fold(submenu, entry)
            .submenu("export-more", labels.more_formats.as_str(), "download", |more| options.iter().filter(|option| !mesh(&option.value)).fold(more, entry))
    })
}

/// 🖱️ The rows of both windows' context menu. Every row that acts on entries carries the targets the menu was opened
/// for, so a later selection change cannot redirect it. Copy and cut act on the live selection, so they are offered only
/// while that is exactly the menu's targets.
fn block5d_context_menu(registry: &AppActionRegistry, view_state: &semio_plugin::ViewModel, snapshot: &Block5dSnapshot, request: &ContextMenuRequest, selected: &[String]) -> Vec<ContextMenuItemSpec> {
    use semio_framework_pack_json::json;
    let labels = block5d_labels(view_state);
    let targets = menu_targets(request, snapshot, selected);
    let command = |id: &str| {
        let (label, icon) = match id {
            "addGrip" => (labels.add_grip.as_str(), "circle-dot"),
            "addGripKind" => (labels.add_grip_kind.as_str(), "plus"),
            "addRepresentation" => (labels.add_representation.as_str(), "box"),
            "addCompatibilityRule" => (labels.add_rule.as_str(), "plus"),
            "openImportMesh" => (labels.import_mesh.as_str(), "upload"),
            "openImportSnapshot" => (labels.import_file.as_str(), "upload"),
            "paste" => (labels.paste.as_str(), "copy"),
            "copy" => (labels.copy.as_str(), "copy"),
            "cut" => (labels.cut.as_str(), "scissors"),
            "duplicateSelection" => (labels.duplicate.as_str(), "copy"),
            "focusSelection" if targets.is_empty() => (labels.frame_grips.as_str(), "crosshair"),
            "focusSelection" => (labels.focus.as_str(), "crosshair"),
            _ => (labels.delete.as_str(), "trash"),
        };
        let args = matches!(id, "duplicateSelection" | "focusSelection" | "deleteSelection").then(|| json!({ "ids": targets.clone() }));
        menu_row(id, label, icon, id, args, id == "deleteSelection")
    };
    let menu = Menu::of(registry, view_state);
    if targets.is_empty() {
        let menu = menu
            .item(command("addGrip"))
            .item(command("addGripKind"))
            .item(command("addRepresentation"))
            .item(command("addCompatibilityRule"))
            .submenu("import", LocalizedLabel::native("Import", "Importieren").resolve(view_state.terminology, view_state.locale), "upload", |submenu| submenu.item(command("openImportMesh")).item(command("openImportSnapshot")).command("openImportBrep"))
            .item(command("focusSelection"))
            .item(command("paste"));
        return export_menu(menu, labels, view_state).build();
    }
    let grips: Vec<String> = targets.iter().filter(|target| target.starts_with(entities::GRIP_TARGET)).cloned().collect();
    let count = targets.len();
    let numbered = |word: &str| if count == 1 { word.to_string() } else { format!("{word} ({count})") };
    let clipboard = count == selected.len() && targets.iter().all(|target| selected.contains(target));
    let mut menu = menu;
    if !grips.is_empty() && !snapshot.grip_kinds.is_empty() {
        menu = menu.submenu("kind", labels.kind.as_str(), "circle-dot", |submenu| kind_rows(submenu, &snapshot.grip_kinds, &grips, labels));
    }
    menu = menu.item(ContextMenuItemSpec { label: Some(numbered(labels.duplicate.as_str())), ..command("duplicateSelection") });
    if clipboard {
        menu = menu
            .item(ContextMenuItemSpec { label: Some(numbered(labels.copy.as_str())), args: None, ..command("copy") })
            .item(ContextMenuItemSpec { label: Some(numbered(labels.cut.as_str())), args: None, ..command("cut") });
    }
    if !grips.is_empty() {
        menu = menu.item(command("focusSelection"));
    }
    if targets.iter().all(|target| target.starts_with(entities::REPRESENTATION_TARGET)) {
        menu = menu.item(command("addGrip"));
    }
    menu.separator().item(ContextMenuItemSpec { label: Some(delete_label(&targets, labels)), ..command("deleteSelection") }).build()
}
//#endregion 🔖️Constants

//#region 🔖️Io
/// 🔌️ `Block5dPlayApp`'s typed media I/O surface (`AppDefinition.io`) — the implicit document ports
/// (`Kit×Type`, matching the `"5d.block"` artifact kind) plus a `"catalog:out"` port giving
/// `puzzle5d_catalog_fragment` a real caller (see `export_media` below).
pub fn block5d_io() -> semio_plugin::AppIo {
    let io = ::semio_framework_async::poll::resolve_ready(semio_plugin::AppIo::from_artifact(
        BLOCK_5D_SCHEMA,
        MediaType { class: MediaClass::Kit, form: MediaForm::Type },
        semio_plugin::ArtifactPresentation { id: "5d.block".into(), name: "Part Kind".into(), dimension: "5d".into(), component_kind: "block5d".into() },
    ));
    ::semio_framework_async::poll::resolve_ready(io.with_ports(vec![semio_plugin::MediaPortSpec {
        id: "catalog:out".into(),
        label: LocalizedLabel::native("Kit Catalog", "Kit-Katalog"),
        direction: semio_plugin::MediaPortDirection::Out,
        media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type },
        kind_id: Some(BLOCK5D_CATALOG_KIND.into()),
        required: false,
        multiplicity: semio_plugin::PortMultiplicity::Many,
    }, semio_plugin::MediaPortSpec {
        id: BLOCK5D_GEOMETRY_OUTPUT.into(),
        label: LocalizedLabel::native("Puzzle Geometry Catalog", "Puzzle-Geometriekatalog"),
        direction: semio_plugin::MediaPortDirection::Out,
        media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type },
        kind_id: Some(BLOCK5D_CATALOG_KIND.into()),
        required: false,
        multiplicity: semio_plugin::PortMultiplicity::Many,
    }, semio_plugin::MediaPortSpec {
        id: BLOCK5D_CATALOG_BUNDLE_OUTPUT.into(),
        label: LocalizedLabel::native("Puzzle Catalog Bundle", "Puzzle-Katalogpaket"),
        direction: semio_plugin::MediaPortDirection::Out,
        media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type },
        kind_id: Some(BLOCK5D_CATALOG_BUNDLE_KIND.into()),
        required: false,
        multiplicity: semio_plugin::PortMultiplicity::Many,
    }]))
}
//#endregion 🔖️Io

//#region 🔖️Commands
#[path = "🎮️commands/📤️export-puzzle-catalog/🦀️.rs"]
mod export_puzzle_catalog;
#[path = "🎮️commands/📤️export-brep-source/🦀️.rs"]
mod export_brep_source;

#[path = "🎮️commands/🗂️open-import-brep/🦀️.rs"] mod open_import_brep;
#[path = "📂️brep-import/🦀️.rs"] mod brep_import;
use brep_import::{Block5dBrepPickerWork, Block5dBrepPickerJobFactory, picker_contract};

semio_plugin::app_commands! {
    /// 🎯️ `Block5dPlayApp::Command` — the SOLE dispatch surface for block5d's own behavior, covering
    /// every action `create_block5d_app` declares. Row order is the binary variant ordinal: appending
    /// is safe, reordering is a wire-format break. Every id/key pair here is IDENTICAL (the pre-migration
    /// `#[dsl(key)]` already used the camelCase action id, not kebab-case) — preserved verbatim.
    pub enum Block5dCommand for Block5dSnapshot, Block5dMutation, Block5dConfig, Block5dConfigMutation {
        "patchPartKind" as "patchPartKind" => patch_part_kind::PatchPartKind,
        "addGripKind" as "addGripKind" => add_grip_kind::AddGripKind,
        "removeGripKind" as "removeGripKind" => remove_grip_kind::RemoveGripKind,
        "addGrip" as "addGrip" => add_grip::AddGrip,
        "removeGrip" as "removeGrip" => remove_grip::RemoveGrip,
        "setActiveExample" as "setActiveExample" => set_active_example::SetActiveExample,
        "edit" as "edit" => edit::Edit,
        "exportSnapshot" as "exportSnapshot" => export_snapshot::ExportSnapshot,
        "openImportSnapshot" as "openImportSnapshot" => open_import_snapshot::OpenImportSnapshot,
        "importSnapshot" as "importSnapshot" => import_snapshot::ImportSnapshot,
        "exportPuzzleCatalog" as "exportPuzzleCatalog" => export_puzzle_catalog::ExportPuzzleCatalog,
        "patchEntity" as "patchEntity" => patch_entity::PatchEntity,
        "removeEntity" as "removeEntity" => remove_entity::RemoveEntity,
        "deleteSelection" as "deleteSelection" => delete_selection::DeleteSelection,
        "duplicateSelection" as "duplicateSelection" => duplicate_selection::DuplicateSelection,
        "addRepresentation" as "addRepresentation" => add_representation::AddRepresentation,
        "addCompatibilityRule" as "addCompatibilityRule" => add_compatibility_rule::AddCompatibilityRule,
        "addAttribute" as "addAttribute" => add_attribute::AddAttribute,
        "addAuthor" as "addAuthor" => add_author::AddAuthor,
        "setCamera" as "setCamera" => set_camera::SetCamera,
        "translateSelection" as "translateSelection" => translate_selection::TranslateSelection,
        "rotateSelection" as "rotateSelection" => rotate_selection::RotateSelection,
        "focusSelection" as "focusSelection" => focus_selection::FocusSelection,
        "openImportMesh" as "openImportMesh" => open_import_mesh::OpenImportMesh,
        "openImportBrep" as "openImportBrep" => open_import_brep::OpenImportBrep,
        "importMesh" as "importMesh" => import_mesh::ImportMesh,
        "exportBrepSource" as "exportBrepSource" => export_brep_source::ExportBrepSource,
    }
}
//#endregion 🔖️Commands

//#region 🧵️RetainedCommands
const BLOCK5D_RETAINED_TOOL_IDS: &[&str] = &["patchPartKind", "addGripKind", "removeGripKind", "addGrip", "removeGrip", "setActiveExample", "edit", "exportSnapshot", "openImportSnapshot", "importSnapshot", "exportPuzzleCatalog", "patchEntity", "removeEntity", "deleteSelection", "duplicateSelection", "addRepresentation", "addCompatibilityRule", "addAttribute", "addAuthor", "setCamera", "translateSelection", "rotateSelection", "focusSelection", "openImportMesh", "importMesh"];
const BLOCK5D_RETAINED_PAYLOAD_SCHEMA: &str = "block.5d.tool-command.v1";
const BLOCK5D_RETAINED_RAW_BYTES: usize = 65_536;
const BLOCK5D_RETAINED_WORK_ITEMS: usize = 4_096;
const BLOCK5D_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    ArtifactToolPublicationContract { tool_id: "patchPartKind", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addGripKind", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Interaction] },
    ArtifactToolPublicationContract { tool_id: "removeGripKind", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addGrip", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Interaction] },
    ArtifactToolPublicationContract { tool_id: "removeGrip", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "edit", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "exportSnapshot", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "exportPuzzleCatalog", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "openImportSnapshot", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "importSnapshot", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "patchEntity", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "removeEntity", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "deleteSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "duplicateSelection", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Interaction] },
    ArtifactToolPublicationContract { tool_id: "addRepresentation", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addCompatibilityRule", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addAttribute", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addAuthor", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setCamera", lanes: &[ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "translateSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "rotateSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "focusSelection", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "openImportMesh", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "importMesh", lanes: &[ArtifactToolPublicationLane::Artifact] },
];

fn block5d_retained_extent(command: &Block5dCommand, _snapshot: &Block5dSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    BLOCK5D_RETAINED_TOOL_IDS.contains(&command.command_id()).then_some(1)
}

/// 📏️ The entries a document edit has to copy; past [`BLOCK5D_RETAINED_WORK_ITEMS`] an edit is refused with a notice.
fn block5d_items(snapshot: &Block5dSnapshot) -> usize {
    [snapshot.representations.len(), snapshot.grip_kinds.len(), snapshot.grips.len(), snapshot.compatibility.len(), snapshot.attributes.len(), snapshot.authors.len()].into_iter().fold(0, usize::saturating_add)
}

/// 🎯️ A selection verb without explicit targets acts on the live grip selection.
fn with_selection(command: &Block5dCommand, selected: &[String]) -> Block5dCommand {
    match command {
        Block5dCommand::DeleteSelection(payload) if payload.ids.is_empty() => Block5dCommand::DeleteSelection(delete_selection::DeleteSelection { ids: selected.to_vec() }),
        Block5dCommand::DuplicateSelection(payload) if payload.entity.is_empty() && payload.ids.is_empty() => Block5dCommand::DuplicateSelection(duplicate_selection::DuplicateSelection { entity: String::new(), id: String::new(), ids: selected.to_vec() }),
        Block5dCommand::TranslateSelection(payload) if payload.ids.is_empty() => Block5dCommand::TranslateSelection(translate_selection::TranslateSelection { ids: selected.to_vec(), ..payload.clone() }),
        Block5dCommand::RotateSelection(payload) if payload.ids.is_empty() => Block5dCommand::RotateSelection(rotate_selection::RotateSelection { ids: selected.to_vec(), ..payload.clone() }),
        Block5dCommand::FocusSelection(payload) if payload.ids.is_empty() => Block5dCommand::FocusSelection(focus_selection::FocusSelection { ids: selected.to_vec() }),
        other => other.clone(),
    }
}

/// 🚫️ The stable code of why a command would otherwise do nothing, so the host can say so in the user's language.
pub fn refusal(command: &Block5dCommand, snapshot: &Block5dSnapshot) -> Option<&'static str> {
    let edits = !matches!(command, Block5dCommand::SetCamera(_) | Block5dCommand::FocusSelection(_) | Block5dCommand::OpenImportMesh(_) | Block5dCommand::SetActiveExample(_) | Block5dCommand::Edit(_) | Block5dCommand::ExportSnapshot(_) | Block5dCommand::OpenImportSnapshot(_) | Block5dCommand::ImportSnapshot(_) | Block5dCommand::ExportPuzzleCatalog(_) | Block5dCommand::ExportBrepSource(_));
    if edits && block5d_items(snapshot) > BLOCK5D_RETAINED_WORK_ITEMS {
        return Some(entities::REFUSAL_TOO_LARGE);
    }
    let missing = |found: bool| (!found).then_some(entities::REFUSAL_MISSING_TARGET);
    match command {
        Block5dCommand::PatchPartKind(payload) => (!matches!(payload.field.as_str(), "name" | "label" | "variant" | "description" | "icon" | "unit")).then_some(entities::REFUSAL_UNKNOWN_FIELD),
        Block5dCommand::PatchEntity(payload) => entities::patch_targets(snapshot, &payload.entity, &payload.id, &payload.ids, &payload.field, &payload.value).err(),
        Block5dCommand::RemoveEntity(payload) => entities::remove(snapshot, &payload.entity, &payload.id).err(),
        Block5dCommand::TranslateSelection(payload) => entities::translate(snapshot, &payload.mode, &payload.ids, [payload.dx, payload.dy, payload.dz]).err(),
        Block5dCommand::RotateSelection(payload) => entities::rotate(snapshot, &payload.mode, &payload.ids, [payload.ax, payload.ay, payload.az], payload.angle).err(),
        Block5dCommand::FocusSelection(_) => snapshot.grips.is_empty().then_some(entities::REFUSAL_EMPTY_SELECTION),
        Block5dCommand::RemoveGrip(payload) => missing(snapshot.grips.iter().any(|grip| grip.id == payload.id)),
        Block5dCommand::RemoveGripKind(payload) => missing(snapshot.grip_kinds.iter().any(|kind| kind.id == payload.id)),
        Block5dCommand::DeleteSelection(payload) => entities::delete_selection(snapshot, &payload.ids).is_empty().then_some(entities::REFUSAL_EMPTY_SELECTION),
        Block5dCommand::DuplicateSelection(payload) if payload.entity.is_empty() => entities::duplicate_selection(snapshot, &payload.ids).mutations.is_empty().then_some(entities::REFUSAL_EMPTY_SELECTION),
        Block5dCommand::DuplicateSelection(payload) => entities::duplicate(snapshot, &payload.entity, &payload.id).err(),
        Block5dCommand::SetActiveExample(payload) => (!matches!(payload.id.as_str(), "" | set_active_example::BLOCK5D_EXAMPLE_FOREST_LEFT | set_active_example::BLOCK5D_EXAMPLE_CAPSULE)).then_some(entities::REFUSAL_UNKNOWN_EXAMPLE),
        Block5dCommand::Edit(payload) => semio_framework_pack_json::from_json_str::<Block5dSnapshot>(&payload.text, semio_framework_pack_json::JsonMemberPolicy::Reject).is_err().then_some(entities::REFUSAL_INVALID_JSON),
        Block5dCommand::SetCamera(payload) => payload.camera.as_ref().is_some_and(|camera| camera.position == camera.target).then_some(entities::REFUSAL_INVALID_VALUE),
        _ => None,
    }
}

/// 🧮️ The one reducer of the retained and the direct route.
fn block5d_reduce(command: &Block5dCommand, selected: &[String], doc: &ArtifactView<'_, Block5dSnapshot>, cfg: &ConfigView<'_, Block5dConfig>, view: Option<&semio_plugin::ViewModel>) -> Result<Emit<Block5dMutation, Block5dConfigMutation, NoDraftMutation>, Fault> {
    let command = with_selection(command, selected);
    if let Some(code) = refusal(&command, doc.snapshot) {
        return Err(Fault::new(FaultOrigin::App, FaultCode::new(code), code.to_string()));
    }
    if let Block5dCommand::SetCamera(set_camera::SetCamera { board: Some(published), .. }) = &command {
        let revision = semio_s_artifact_block_5d_model::plan_framing_revision(doc.snapshot);
        return Ok(Emit { window_config_mutations: crate::board_view::keep(view, *published, revision), ..Default::default() });
    }
    if matches!(command, Block5dCommand::ExportBrepSource(_)) {
        return export_brep_source::inline(doc.snapshot, selected, view.map_or("", |view| view.locale.as_str()));
    }
    command.dispatch(doc, cfg)
}

#[expect(clippy::too_many_arguments, reason = "ArtifactCommandReducer requires the eight operation, document, configuration, history, and interaction inputs.")]
fn block5d_retained_reduce(
    command: &Block5dCommand,
    snapshot: &Block5dSnapshot,
    config: &Block5dConfig,
    history: &semio_plugin::HistoryView,
    interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Block5dPlayApp>>>,
    operation: &AppOperationContext,
) -> Result<Emit<Block5dMutation, Block5dConfigMutation, NoDraftMutation>, Fault> {
    let selected = interaction.selection.get(BLOCK5D_INTERACTION_GRIP).map_or(&[][..], |domain| domain.ids.as_slice());
    block5d_reduce(command, selected, &ArtifactView::with_operation(snapshot, history, operation.clone()), &ConfigView { snapshot: config, window: None }, context.and_then(|context| context.view_state.as_deref()))
}

/// 📁️ The file commands: the export needs the view's locale for its notice and may stream, the import needs it for a refusal.
struct Block5dFileWork {
    tool_id: &'static str,
    consumed: bool,
}

impl Block5dFileWork {
    fn new(tool_id: &'static str) -> Self {
        Self { tool_id, consumed: false }
    }
}

impl ArtifactCommandWork<EditorApp<Block5dPlayApp>> for Block5dFileWork {
    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(::core::mem::size_of::<Self>())
    }

    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(&self, command: &Block5dCommand, _snapshot: &Block5dSnapshot, _interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Block5dPlayApp>>>) -> Option<usize> {
        (command.command_id() == self.tool_id).then_some(1)
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Block5dPlayApp>>, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<Block5dPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
            if self.consumed {
                return Err(Fault::from("block5d-file-work-repeated"));
            }
            self.consumed = true;
            let catalog_transport = match input.command {
                Block5dCommand::ExportPuzzleCatalog(payload) => payload.retained_zip_transport.as_deref(),
                Block5dCommand::ExportSnapshot(payload) if payload.format.eq_ignore_ascii_case("puzzle-catalog") => payload.retained_zip_transport.as_deref(),
                _ => None,
            };
            match catalog_transport {
                Some("retained-zip-v1") => {
                    if let Some(publication) = export_puzzle_catalog::retained_publication(input.snapshot, input.operation.canonical_base_revision)? {
                        return Ok(match publication {
                            Publication::Inline(effects) => ArtifactCommandWorkStep::Complete(Emit { effects, ..Default::default() }),
                            Publication::Segmented(download) => ArtifactCommandWorkStep::CompleteDownload { download, ephemeral: Default::default() },
                            Publication::Refused(message) => ArtifactCommandWorkStep::Complete(Emit::effect(semio_framework::kernel::Effect::Notify { message })),
                        });
                    }
                }
                Some(_) => return Err(Fault::from("invalid-catalog-transport")),
                None => {}
            }
            let locale = input.context.and_then(|context| context.view_state.as_deref()).map_or("", |view| view.locale.as_str());
            let format = match input.command {
                Block5dCommand::ExportSnapshot(payload) => Some(payload.format.as_str()),
                Block5dCommand::ExportPuzzleCatalog(_) => Some("puzzle-catalog"),
                _ => None,
            };
            if let Some(format) = format {
                return Ok(match export_snapshot::export_publication_at_revision(input.snapshot, format, locale, input.operation.canonical_base_revision)? {
                    Publication::Inline(effects) => ArtifactCommandWorkStep::Complete(Emit { effects, ..Default::default() }),
                    Publication::Segmented(download) => ArtifactCommandWorkStep::CompleteDownload { download, ephemeral: Default::default() },
                    Publication::Refused(message) => ArtifactCommandWorkStep::Complete(Emit::effect(semio_framework::kernel::Effect::Notify { message })),
                });
            }
            Ok(match input.command {
                Block5dCommand::OpenImportSnapshot(_) => ArtifactCommandWorkStep::Complete(Emit::effect(semio_s_plugin_block_exchange::open_effect(open_import_snapshot::BLOCK5D_IMPORT_REQUEST, &semio_s_plugin_block_exchange::DOCUMENT_EXTENSIONS))),
                Block5dCommand::ImportSnapshot(payload) => ArtifactCommandWorkStep::Complete(import_snapshot::import_answer(payload, input.snapshot, locale)?),
                Block5dCommand::OpenImportMesh(_) => ArtifactCommandWorkStep::Complete(Emit::effect(semio_s_plugin_block_exchange::mesh_open_effect(open_import_mesh::BLOCK5D_MESH_REQUEST))),
                Block5dCommand::ImportMesh(payload) => ArtifactCommandWorkStep::Complete(import_mesh::import_mesh_answer(payload, input.snapshot, locale)),
                _ => return Err(Fault::from("block5d-file-route-mismatch")),
            })
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }
}

struct Block5dRetainedCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl Block5dRetainedCommandJobFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: BLOCK5D_RETAINED_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for Block5dRetainedCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<Block5dPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<Block5dPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { BLOCK5D_RETAINED_PAYLOAD_SCHEMA }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { ToolExecutionContract::resumable(semio_s_plugin_block_exchange::IMPORT_RAW_BYTES, 4_096, 1, semio_s_plugin_block_exchange::EXPORT_BYTES, 7_500, 1, 1) }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: semio_s_plugin_block_exchange::IMPORT_RAW_BYTES, checkpoint_resume: false);

}

impl ArtifactOwnedToolJobFactory for Block5dRetainedCommandJobFactory {
    type Owner = EditorApp<Block5dPlayApp>;
    const TOOL_IDS: &'static [&'static str] = BLOCK5D_RETAINED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = BLOCK_5D_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = BLOCK5D_PUBLICATION_CONTRACTS;
}
//#endregion 🧵️RetainedCommands

//#region 📬️StorePreparation
#[derive(semio_framework_value::FactoryPayloadRetirement)]
struct Block5dStorePreparationFactory;

struct Block5dStorePreparation {
    owners: store::OneItemOwners<Block5dSnapshot, Block5dMutation>,
    checkpoint: store::os_store::one_item::ArtifactStoreOneItemCheckpoint,
    cancelled: bool,
    last_work: u64,
}

impl store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Block5dSnapshot, Block5dMutation> for Block5dStorePreparationFactory {
    fn begin_batch_digest(&self, edit: &mut Option<Box<protocol::Edit<Block5dMutation>>>, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<Option<(Box<dyn store::ArtifactStoreBatchDigest<Block5dMutation>>, semio_framework_value::retained_clone::RetainedCloneProgress)>, semio_framework_value::ValueError> { store::admit_artifact_batch_digest(edit, grant) }

    fn preflight(&self, mutation: &Block5dMutation, lane: store::os_store::store_schema::HistoryLane) -> Result<store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
        if lane != store::os_store::store_schema::HistoryLane::Document {
            return Err("Block5d Store preparation rejected its lane".into());
        }
        Ok(store::os_store::one_item::ArtifactStoreOneItemFootprint::for_leaf(mutation, store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES))
    }

    fn begin_demand(&self, _mutation: &Block5dMutation, _lane: store::os_store::store_schema::HistoryLane) -> Result<semio_framework_value::retained_clone::RetainedCloneBirthDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: size_of::<Block5dStorePreparation>(), depth: 1 })
    }

    fn begin_copy_byte_demand(&self, mutation: &Block5dMutation, lane: store::os_store::store_schema::HistoryLane) -> Result<usize, semio_framework_value::ValueError> {
        let demand = self.begin_demand(mutation, lane)?;
        size_of::<store::os_store::one_item_publication::ArtifactStoreOneItemPreparationRequest<Block5dSnapshot, Block5dMutation, Block5dMutation>>()
            .checked_add(demand.capacity_bytes)
            .ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, "Block5d preparation header quote overflow"))
    }

    fn begin(&self, request: store::os_store::one_item_publication::ArtifactStoreOneItemPreparationRequest<Block5dSnapshot, Block5dMutation, Block5dMutation>, grant: store::os_store::one_item::ArtifactStoreOneItemGrant) -> Result<(Box<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparation<Block5dSnapshot, Block5dMutation>>, semio_framework_value::retained_clone::RetainedCloneProgress), (semio_framework_value::ValueError, store::os_store::one_item_publication::ArtifactStoreOneItemPreparationRequest<Block5dSnapshot, Block5dMutation, Block5dMutation>)> {
        let demand = match self.begin_demand(&request.mutation, request.lane) { Ok(demand) => demand, Err(error) => return Err((error, request)) };
        let progress = match demand.admit(grant.retained_grant()) { Ok(progress) => progress, Err(error) => return Err((error, request)) };
        let item_count = request
            .base
            .get()
            .representations
            .len()
            .saturating_add(request.base.get().grip_kinds.len())
            .saturating_add(request.base.get().grips.len())
            .saturating_add(request.base.get().compatibility.len())
            .saturating_add(request.base.get().attributes.len())
            .saturating_add(request.base.get().authors.len());
        if request.lane != store::os_store::store_schema::HistoryLane::Document
            || request.operation != request.authority.operation()
            || request.generation != request.authority.generation()
            || request.base_revision != request.authority.base_revision()
            || request.authority.actor().len() > store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_ID_BYTES
            || item_count > BLOCK5D_RETAINED_WORK_ITEMS
        {
            return Err((semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "preparation rejected original publication authority"), request));
        }
        Ok((Box::new(Block5dStorePreparation {
            owners: store::OneItemOwners::from_request(request),

            checkpoint: store::os_store::one_item::ArtifactStoreOneItemCheckpoint::default(),
            cancelled: false,
            last_work: 0,
        }), progress))
    }
}

impl Block5dStorePreparation {
    fn advance_owned(&mut self) -> Result<store::os_store::one_item::ArtifactStoreOneItemPreparationStep, semio_framework_value::ValueError> {
        use protocol::ColdMutation as _;
        let base = self.owners.base.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "Block5d preparation lost its exact base root"))?;
        let mutation = self.owners.mutation.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "Block5d preparation lost its mutation owner"))?;
        let inverse = mutation.inverse(base.get())?;
        let post = protocol::apply_diff_cold(mutation.diff(base.get()).diff(), base.get()).map_err(|_| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "preparation could not apply its original mutation"))?;
        let authority = self.owners.authority.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "Block5d preparation lost its Store authority"))?;
        let forward = self.owners.mutation.take().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "Block5d preparation lost its mutation owner"))?;
        let edit = authority.next_edit(forward, inverse);
        let prepared = match authority.prepare_one_item(edit, std::sync::Arc::new(post)) {
            Ok(prepared) => prepared,
            Err((error, edit, post)) => {
                *self.owners.refused = Some((edit, post));
                return Err(error);
            }
        };
        self.checkpoint = store::os_store::one_item::ArtifactStoreOneItemCheckpoint { cursor: 1, completed_items: 1, completed_bytes: 1, digest: prepared.edit_digest() };
        *self.owners.prepared = Some(prepared);
        Ok(store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Prepared(self.checkpoint, semio_framework_value::retained_clone::RetainedCloneProgress { copied_items: 1, copied_bytes: 0, ..Default::default() }))
    }
}

impl store::os_store::one_item_publication::ArtifactStoreOneItemPreparation<Block5dSnapshot, Block5dMutation> for Block5dStorePreparation {
    fn advance(&mut self, _body: usize, grant: store::os_store::one_item::ArtifactStoreOneItemGrant, receiving: &mut store::MemberNativeDecodeControl<'_>) -> Result<store::os_store::one_item::ArtifactStoreOneItemPreparationStep, semio_framework_value::OriginalReceivingPrimary> {
        self.last_work = 0;
        if !grant.permits_one() || self.cancelled || self.owners.is_closing() {
            return Ok(store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Blocked);
        }
        if self.owners.refused.is_some() {
            return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "preparation retains its original semantic refusal").into());
        }
        if self.owners.prepared.is_some() {
            return Ok(store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Prepared(self.checkpoint, Default::default()));
        }
        if !receiving.prepare_work(1)? {
            return Ok(store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Blocked);
        }
        self.last_work = 1;
        let outcome = self.advance_owned();
        receiving.commit_work(u128::from(self.last_work))?;
        outcome.map_err(Into::into)
    }

    fn last_turn_work(&self) -> u64 { self.last_work }
    fn has_pending_receiving_recovery(&self) -> bool { false }
    fn pending_receiving_demand(&self) -> Option<semio_framework_value::RetirementDemand> { None }
    fn pending_receiving_recovery(&mut self) -> Option<semio_framework_value::native_decoding::construction::NativeRecoveryLoan<'_>> { None }
    fn finish_receiving_recovery(&mut self, _body: usize, _control: &mut semio_framework_value::native_decoding::NativeRetirementDecodeControl<'_, '_>) -> semio_framework_value::RetainedWorkOutcome<semio_framework_value::retained_clone::RetainedCloneProgress, semio_framework_value::OriginalReceivingPrimary> {
        semio_framework_value::RetainedWorkOutcome { result: Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "Block5d preparation has no pending receiving recovery").into()), work: 0 }
    }

    fn checkpoint(&self) -> store::os_store::one_item::ArtifactStoreOneItemCheckpoint { self.checkpoint }
    fn prepared(&self) -> Option<&store::os_store::one_item_publication::ArtifactStoreOneItemPrepared<Block5dSnapshot, Block5dMutation>> { self.owners.prepared.as_ref() }
    fn take_prepared(&mut self) -> Option<store::os_store::one_item_publication::ArtifactStoreOneItemPrepared<Block5dSnapshot, Block5dMutation>> { self.owners.prepared.take() }
    fn cancel(&mut self) { self.cancelled = true; }
    fn begin_close(&mut self) { self.owners.begin_close(); }
    fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { self.owners.close_step(effect) }
    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.owners.close_demands(0)?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, maximum_copy_bytes: usize) -> Result<usize, semio_framework_value::ValueError> { Ok(self.owners.close_demands(maximum_copy_bytes)?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.owners.close_demands(0)?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.owners.close_demands(0)?.depth) }
    fn terminal_is_empty(&self) -> bool { self.owners.terminal_is_empty() }
}

fn block5d_config_mutation_retained_bytes(mutation: &Block5dConfigMutation) -> Result<usize, String> {
    ::protocol::OpBinary::encode_op(mutation).map(|bytes| bytes.len()).map_err(|_| "block5d-config-mutation-encode-failed".to_string())
}

fn admit_block5d_config_mutation(mutation: &Block5dConfigMutation) -> Result<store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
    let retained_bytes = block5d_config_mutation_retained_bytes(mutation)?;
    if retained_bytes > store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES {
        return Err("block5d-config-mutation-envelope".into());
    }
    Ok(store::os_store::one_item::ArtifactStoreOneItemFootprint::for_leaf(mutation, retained_bytes))
}

#[derive(semio_framework_value::FactoryPayloadRetirement)]
struct Block5dConfigStorePreparationFactory;

struct Block5dConfigStorePreparation {
    owners: store::OneItemOwners<Block5dConfig, Block5dConfigMutation>,
    retained_bytes: usize,
    checkpoint: store::os_store::one_item::ArtifactStoreOneItemCheckpoint,
    cancelled: bool,
    last_work: u64,
}

impl store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Block5dConfig, Block5dConfigMutation> for Block5dConfigStorePreparationFactory {
    fn begin_batch_digest(&self, edit: &mut Option<Box<protocol::Edit<Block5dConfigMutation>>>, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<Option<(Box<dyn store::ArtifactStoreBatchDigest<Block5dConfigMutation>>, semio_framework_value::retained_clone::RetainedCloneProgress)>, semio_framework_value::ValueError> { store::admit_artifact_batch_digest(edit, grant) }

    fn preflight(&self, mutation: &Block5dConfigMutation, lane: store::os_store::store_schema::HistoryLane) -> Result<store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
        if lane != store::os_store::store_schema::HistoryLane::Document {
            return Err("block5d-config-lane".into());
        }
        admit_block5d_config_mutation(mutation)
    }

    fn begin_demand(&self, _mutation: &Block5dConfigMutation, _lane: store::os_store::store_schema::HistoryLane) -> Result<semio_framework_value::retained_clone::RetainedCloneBirthDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: size_of::<Block5dConfigStorePreparation>(), depth: 1 })
    }

    fn begin_copy_byte_demand(&self, mutation: &Block5dConfigMutation, lane: store::os_store::store_schema::HistoryLane) -> Result<usize, semio_framework_value::ValueError> {
        let demand = self.begin_demand(mutation, lane)?;
        size_of::<store::os_store::one_item_publication::ArtifactStoreOneItemPreparationRequest<Block5dConfig, Block5dConfigMutation, Block5dConfigMutation>>()
            .checked_add(demand.capacity_bytes)
            .ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, "block5d preparation header quote overflow"))
    }

    fn begin(&self, request: store::os_store::one_item_publication::ArtifactStoreOneItemPreparationRequest<Block5dConfig, Block5dConfigMutation, Block5dConfigMutation>, grant: store::os_store::one_item::ArtifactStoreOneItemGrant) -> Result<(Box<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparation<Block5dConfig, Block5dConfigMutation>>, semio_framework_value::retained_clone::RetainedCloneProgress), (semio_framework_value::ValueError, store::os_store::one_item_publication::ArtifactStoreOneItemPreparationRequest<Block5dConfig, Block5dConfigMutation, Block5dConfigMutation>)> {
        let demand = match self.begin_demand(&request.mutation, request.lane) { Ok(demand) => demand, Err(error) => return Err((error, request)) };
        let progress = match demand.admit(grant.retained_grant()) { Ok(progress) => progress, Err(error) => return Err((error, request)) };
        let retained_bytes = block5d_config_mutation_retained_bytes(&request.mutation).unwrap_or(store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES.saturating_add(1));
        if request.lane != store::os_store::store_schema::HistoryLane::Document
            || request.operation != request.authority.operation()
            || request.generation != request.authority.generation()
            || request.base_revision != request.authority.base_revision()
            || request.authority.actor().len() > store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_ID_BYTES
            || retained_bytes > store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES
        {
            return Err((semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "preparation rejected original publication authority"), request));
        }
        Ok((Box::new(Block5dConfigStorePreparation {
            owners: store::OneItemOwners::from_request(request),
            retained_bytes,
            checkpoint: store::os_store::one_item::ArtifactStoreOneItemCheckpoint::default(),
            cancelled: false,
            last_work: 0,
        }), progress))
    }
}

impl Block5dConfigStorePreparation {
    fn advance_owned(&mut self) -> Result<store::os_store::one_item::ArtifactStoreOneItemPreparationStep, semio_framework_value::ValueError> {
        use protocol::ColdMutation as _;
        let base = self.owners.base.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "block5d-config-base-owner-missing"))?;
        let mutation = self.owners.mutation.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "block5d-config-mutation-owner-missing"))?;
        let inverse = mutation.inverse(base.get())?;
        let post = protocol::apply_diff_cold(mutation.diff(base.get()).diff(), base.get()).map_err(|_| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "preparation could not apply its original mutation"))?;
        let authority = self.owners.authority.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "block5d-config-authority-missing"))?;
        let forward = self.owners.mutation.take().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "block5d-config-mutation-owner-missing"))?;
        let edit = authority.next_edit(forward, inverse);
        let prepared = match authority.prepare_one_item(edit, std::sync::Arc::new(post)) {
            Ok(prepared) => prepared,
            Err((error, edit, post)) => {
                *self.owners.refused = Some((edit, post));
                return Err(error);
            }
        };
        self.checkpoint = store::os_store::one_item::ArtifactStoreOneItemCheckpoint { cursor: 1, completed_items: 1, completed_bytes: self.retained_bytes as u64, digest: prepared.edit_digest() };
        *self.owners.prepared = Some(prepared);
        Ok(store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Prepared(self.checkpoint, semio_framework_value::retained_clone::RetainedCloneProgress { copied_items: 1, copied_bytes: self.retained_bytes, ..Default::default() }))
    }
}

impl store::os_store::one_item_publication::ArtifactStoreOneItemPreparation<Block5dConfig, Block5dConfigMutation> for Block5dConfigStorePreparation {
    fn advance(&mut self, _body: usize, grant: store::os_store::one_item::ArtifactStoreOneItemGrant, receiving: &mut store::MemberNativeDecodeControl<'_>) -> Result<store::os_store::one_item::ArtifactStoreOneItemPreparationStep, semio_framework_value::OriginalReceivingPrimary> {
        use protocol::ColdMutation as _;
        self.last_work = 0;
        if !grant.permits_one() || self.cancelled || self.owners.is_closing() {
            return Ok(store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Blocked);
        }
        if self.owners.refused.is_some() {
            return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "preparation retains its original semantic refusal").into());
        }
        if self.owners.prepared.is_some() {
            return Ok(store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Prepared(self.checkpoint, Default::default()));
        }
        if grant.maximum_copy_bytes < self.retained_bytes || !receiving.prepare_work(1)? {
            return Ok(store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Blocked);
        }
        self.last_work = 1;
        let outcome = self.advance_owned();
        receiving.commit_work(u128::from(self.last_work))?;
        outcome.map_err(Into::into)
    }

    fn last_turn_work(&self) -> u64 { self.last_work }
    fn has_pending_receiving_recovery(&self) -> bool { false }
    fn pending_receiving_demand(&self) -> Option<semio_framework_value::RetirementDemand> { None }
    fn pending_receiving_recovery(&mut self) -> Option<semio_framework_value::native_decoding::construction::NativeRecoveryLoan<'_>> { None }
    fn finish_receiving_recovery(&mut self, _body: usize, _control: &mut semio_framework_value::native_decoding::NativeRetirementDecodeControl<'_, '_>) -> semio_framework_value::RetainedWorkOutcome<semio_framework_value::retained_clone::RetainedCloneProgress, semio_framework_value::OriginalReceivingPrimary> {
        semio_framework_value::RetainedWorkOutcome { result: Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "block5d preparation has no pending receiving recovery").into()), work: 0 }
    }


    fn checkpoint(&self) -> store::os_store::one_item::ArtifactStoreOneItemCheckpoint { self.checkpoint }
    fn prepared(&self) -> Option<&store::os_store::one_item_publication::ArtifactStoreOneItemPrepared<Block5dConfig, Block5dConfigMutation>> { self.owners.prepared.as_ref() }
    fn take_prepared(&mut self) -> Option<store::os_store::one_item_publication::ArtifactStoreOneItemPrepared<Block5dConfig, Block5dConfigMutation>> { self.owners.prepared.take() }
    fn cancel(&mut self) { self.cancelled = true; }
    fn begin_close(&mut self) { self.owners.begin_close(); }
    fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { self.owners.close_step(effect) }
    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.owners.close_demands(0)?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, maximum_copy_bytes: usize) -> Result<usize, semio_framework_value::ValueError> { Ok(self.owners.close_demands(maximum_copy_bytes)?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.owners.close_demands(0)?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.owners.close_demands(0)?.depth) }
    fn terminal_is_empty(&self) -> bool { self.owners.terminal_is_empty() }
}
//#endregion 📬️StorePreparation

//#region 🔖️Block5dPlayApp
/// 🧪️ B1: unit struct — the former `selected_ids` `RefCell` field now lives in
/// `crate::editor::block5d::config::Block5dConfig`, written through `Block5dConfigMutation`s.
#[derive(Default)]
pub struct Block5dPlayApp;

impl ArtifactEditor for Block5dPlayApp {
    fn snapshot_byte_references(snapshot: &Block5dSnapshot, output: &mut [semio_os_kernel::ByteReference], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> {
        let count = snapshot.representations.len();
        if count > 1024 || !admit(u64::try_from(count).ok()?.checked_mul(256)?.checked_add(1)?) { return None; }
        let mut written = 0;
        for representation in &snapshot.representations {
            let Some(line) = representation.mesh_url.as_deref().and_then(|url| url.strip_prefix("semio-blob:")) else { continue };
            if line.len() > 76 { return None; }
            let parsed = semio_os_kernel::StoredReference::parse(line);
            let Some([semio_os_kernel::StoredReference::Bytes(reference)]) = parsed.as_deref() else { return None };
            *output.get_mut(written)? = *reference; written += 1;
        }
        output[..written].sort_unstable();
        if output[..written].windows(2).any(|pair| pair[0].root == pair[1].root && pair[0].byte_size != pair[1].byte_size) { return None; }
        Some(written)
    }

    fn mutation_byte_references(mutation: &Block5dMutation, output: &mut [semio_os_kernel::ByteReference], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> {
        if !admit(1) { return None; }
        let url = match mutation {
            Block5dMutation::CreateRepresentation(value) => value.representation.mesh_url.as_deref(),
            Block5dMutation::ChangeRepresentationMeshUrl(value) => value.new_mesh_url.as_deref(),
            Block5dMutation::RenamePartKind(_) |
            Block5dMutation::ChangePartKindLabel(_) |
            Block5dMutation::ChangePartKindVariant(_) |
            Block5dMutation::ChangePartKindDescription(_) |
            Block5dMutation::ChangePartKindIcon(_) |
            Block5dMutation::ChangePartKindUnit(_) |
            Block5dMutation::UpdatePart2d(_) |
            Block5dMutation::UpdatePart3d(_) |
            Block5dMutation::DeleteRepresentation(_) |
            Block5dMutation::RenameRepresentation(_) |
            Block5dMutation::ChangeRepresentationLod(_) |
            Block5dMutation::ChangeRepresentationDescription(_) |
            Block5dMutation::AddRepresentationTag(_) |
            Block5dMutation::RemoveRepresentationTag(_) |
            Block5dMutation::AddRepresentationAttribute(_) |
            Block5dMutation::RemoveRepresentationAttribute(_) |
            Block5dMutation::CreateGripKind(_) |
            Block5dMutation::DeleteGripKind(_) |
            Block5dMutation::RenameGripKind(_) |
            Block5dMutation::ChangeGripKindLabel(_) |
            Block5dMutation::ChangeGripKindColor(_) |
            Block5dMutation::ChangeGripKindDefaultRopeKind(_) |
            Block5dMutation::CreateGrip(_) |
            Block5dMutation::DeleteGrip(_) |
            Block5dMutation::MoveGrip2d(_) |
            Block5dMutation::MoveGrip3d(_) |
            Block5dMutation::ResizeGrip3d(_) |
            Block5dMutation::ChangeGripGripKind(_) |
            Block5dMutation::AddCompatibilityRule(_) |
            Block5dMutation::RemoveCompatibilityRule(_) |
            Block5dMutation::AddAttribute(_) |
            Block5dMutation::RemoveAttribute(_) |
            Block5dMutation::AddAuthor(_) |
            Block5dMutation::RemoveAuthor(_) |
            Block5dMutation::MoveCamera2d(_) |
            Block5dMutation::ScaleCamera2d(_) |
            Block5dMutation::MoveCamera3d(_) |
            Block5dMutation::ScaleCamera3d(_) |
            Block5dMutation::ChangeMetaDescription(_) => None,
        };
        let Some(line) = url.and_then(|url| url.strip_prefix("semio-blob:")) else { return Some(0) };
        if line.len() > 76 { return None; }
        let parsed = semio_os_kernel::StoredReference::parse(line);
        let Some([semio_os_kernel::StoredReference::Bytes(reference)]) = parsed.as_deref() else { return None };
        *output.first_mut()? = *reference; Some(1)
    }

    fn document_query(snapshot: &Block5dSnapshot, _revision: u64, capability: &str, payload: &[u8], output: &mut [u8], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> {
        if capability != "archive-byte-references-v1" || !payload.is_empty() { return None; }
        let count = snapshot.representations.len();
        if count.checked_mul(std::mem::size_of::<semio_os_kernel::ByteReference>())? > output.len() || !admit(u64::try_from(count).ok()?.checked_mul(256)?.checked_add(1)?) { return None; }
        let mut references = Vec::new();
        let mut invalid = false;
        for representation in &snapshot.representations {
            let Some(line) = representation.mesh_url.as_deref().and_then(|url| url.strip_prefix("semio-blob:")) else { continue };
            if line.len() > 76 { invalid = true; break; }
            match semio_os_kernel::StoredReference::parse(line).as_deref() {
                Some([semio_os_kernel::StoredReference::Bytes(reference)]) => references.push(*reference),
                _ => { invalid = true; break; }
            }
        }
        references.sort_unstable();
        references.dedup();
        invalid |= references.windows(2).any(|pair| pair[0].root == pair[1].root);
        let reply = if invalid { String::from("{\"version\":1,\"error\":\"invalid-reference\"}") } else {
            let mut text = String::from("{\"version\":1,\"references\":[");
            for (index, reference) in references.into_iter().enumerate() {
                let line = semio_os_kernel::StoredReference::line(&[reference.into()])?;
                if text.len().checked_add(line.len())?.checked_add(3)? > output.len() { return None; }
                if index > 0 { text.push(','); }
                text.push('"'); text.push_str(&line); text.push('"');
            }
            text.push_str("]}"); text
        };
        output.get_mut(..reply.len())?.copy_from_slice(reply.as_bytes());
        Some(reply.len())
    }
    type Snapshot = Block5dSnapshot;
    type Mutation = Block5dMutation;
    type Config = Block5dConfig;
    type ConfigMutation = Block5dConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = crate::presence::Block5dPresence;
    type PresenceMutation = crate::presence::Block5dPresenceMutation;
    type Transient = semio_plugin::NoTransient;
    type TransientMutation = semio_plugin::NoTransientMutation;

    type Command = Block5dCommand;

    const DIALECT: Dialect = semio_s_artifact_block_5d_model::BLOCK5D_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = BLOCK_5D_SCHEMA;

    /// 🗃️ The exact retirement catalog every retained publication folds against — without it the first
    /// durable gesture faults with `batched fold lacks exact snapshot or mutation retirement
    /// authority`, which the host only ever reports afterwards as a sticky
    /// `plugin.internal.prior-outcome` on the live-cleanup pump.
    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    /// 🔁️ A saved document may hold history without a head, as an undone example switch does, so the store replays it.
    fn build_document_store_owners(grant: semio_plugin::__value::retained_clone::RetainedCloneGrant) -> Option<Result<(semio_os_kernel::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress), semio_os_kernel::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(semio_plugin::cold_replay_document_store_owners(grant))
    }

    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(Box::new(semio_plugin::ArtifactDocumentStoreDisposer::<Self::Snapshot, Self::Mutation>::new()))
    }

    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(semio_plugin::bounded_config_store_disposer::<Self::Config, Self::ConfigMutation>())
    }

    fn build_draft_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::DraftStore<Self::Draft, Self::DraftMutation>>>> {
        Some(semio_plugin::no_draft_store_disposer())
    }

    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Presence>())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Presence>())
    }

    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(Box::new(
            semio_plugin::PresenceStoreOwnedDisposer::new(std::sync::Arc::new(Self::Presence::default()), |value| value == &Self::Presence::default())
                .expect("default Block5d presence is the exact empty terminal"),
        ))
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::no_transient_store_disposer())
    }

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(std::sync::Arc::new(Block5dStorePreparationFactory))
    }

    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        Some(std::sync::Arc::new(Block5dConfigStorePreparationFactory))
    }

    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        static NOTICES: std::sync::LazyLock<[(&str, LocalizedLabel); 8]> = std::sync::LazyLock::new(|| {
            [
                {
                    let (code, en, de) = semio_s_plugin_block_exchange::PUZZLE_CATALOG_ARCHIVE_LIMIT_NOTICE;
                    (code, LocalizedLabel::native(en, de))
                },
                (entities::REFUSAL_UNKNOWN_FIELD, LocalizedLabel::native("This property cannot be changed.", "Diese Eigenschaft lässt sich nicht ändern.")),
                (entities::REFUSAL_INVALID_VALUE, LocalizedLabel::native("This value is not valid.", "Dieser Wert ist ungültig.")),
                (entities::REFUSAL_MISSING_TARGET, LocalizedLabel::native("That entry no longer exists.", "Dieser Eintrag existiert nicht mehr.")),
                (entities::REFUSAL_INVALID_JSON, LocalizedLabel::native("This text is not a valid 5D block.", "Dieser Text ist kein gültiger 5D-Block.")),
                (entities::REFUSAL_UNKNOWN_EXAMPLE, LocalizedLabel::native("This example does not exist.", "Dieses Beispiel gibt es nicht.")),
                (entities::REFUSAL_TOO_LARGE, LocalizedLabel::native("This block has more than 4096 entries and can only be viewed and exported.", "Dieser Block hat mehr als 4096 Einträge und kann nur angesehen und exportiert werden.")),
                (entities::REFUSAL_EMPTY_SELECTION, LocalizedLabel::native("Select a grip or grip kind first.", "Zuerst einen Griff oder eine Griffart auswählen.")),
            ]
        });
        NOTICES.as_slice()
    }

    fn clipboard_media_type() -> Option<MediaType> {
        Some(MediaType { class: MediaClass::Kit, form: MediaForm::Type })
    }

    fn copy_fragment(doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>, interaction: &InteractionView<'_>) -> Result<ClipboardFragment, ClipboardError> {
        let fragment = entities::fragment(doc.snapshot, &interaction.selection(BLOCK5D_INTERACTION_GRIP).ids).ok_or(ClipboardError::EmptySelection)?;
        Ok(ClipboardFragment {
            schema: BLOCK5D_CLIPBOARD_SCHEMA.into(),
            media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type },
            label: format!("{} grips / Griffe", fragment.grips.len()),
            dsl_text: semio_framework_pack_json::to_json_string(&fragment),
            pack_bytes: None,
            source_app: BLOCK5D_PLAY_APP_ID.into(),
        })
    }

    fn cut_operations(doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>, interaction: &InteractionView<'_>) -> Vec<Block5dMutation> {
        entities::delete_selection(doc.snapshot, &interaction.selection(BLOCK5D_INTERACTION_GRIP).ids)
    }

    fn paste_operations(doc: &ArtifactView<'_, Block5dSnapshot>, fragment: &ClipboardFragment, _placement: &PastePlacement) -> Result<Vec<Block5dMutation>, ClipboardError> {
        if fragment.schema != BLOCK5D_CLIPBOARD_SCHEMA {
            return Err(ClipboardError::ParseFailed("the clipboard holds no copied grips".into()));
        }
        let copied = semio_framework_pack_json::from_json_str::<Block5dSnapshot>(&fragment.dsl_text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| ClipboardError::ParseFailed("the copied grips are not readable".into()))?;
        Ok(entities::paste(doc.snapshot, &copied).mutations)
    }

    fn context_menu(request: &ContextMenuRequest, doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>, view_state: &semio_plugin::ViewModel, registry: &AppActionRegistry) -> Vec<ContextMenuItemSpec> {
        block5d_context_menu(registry, view_state, doc.snapshot, request, &[])
    }

    fn context_menu_with_request_context(request: &ContextMenuRequest, doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>, view_state: &semio_plugin::ViewModel, interaction: &InteractionView<'_>, registry: &AppActionRegistry) -> Vec<ContextMenuItemSpec> {
        block5d_context_menu(registry, view_state, doc.snapshot, request, &interaction.selection(BLOCK5D_INTERACTION_GRIP).ids)
    }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        use semio_plugin::ArtifactBoundedFirstStepProof;
        let owner = "✏️s/🔌️plugins/🧱️block/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs";
        let controller = "s.block.block5d@1/*#editor";
        let contract = ToolExecutionContract::resumable(semio_s_plugin_block_exchange::IMPORT_RAW_BYTES, 4_096, 1, semio_s_plugin_block_exchange::EXPORT_BYTES, 7_500, 1, 1);
        let standard = BLOCK5D_RETAINED_TOOL_IDS.iter().map(|tool| ArtifactBoundedFirstStepProof::new::<EditorApp<Self>>(owner, controller, "Block5dRetainedCommandJobFactory", tool, BLOCK_5D_SCHEMA, contract).with_factory_type::<EditorApp<Self>, Block5dRetainedCommandJobFactory>());
        let picker = ArtifactBoundedFirstStepProof::new::<EditorApp<Self>>(owner, controller, "Block5dBrepPickerJobFactory", "openImportBrep", BLOCK_5D_SCHEMA, picker_contract()).with_factory_type::<EditorApp<Self>, Block5dBrepPickerJobFactory>();
        let source_export = ArtifactBoundedFirstStepProof::new::<EditorApp<Self>>(owner, controller, "Block5dBrepExportFactory", export_brep_source::COMMAND, BLOCK_5D_SCHEMA, export_brep_source::contract()).with_factory_type::<EditorApp<Self>, export_brep_source::ExportFactory>();
        standard.chain([picker, source_export]).collect()
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        crate::board_view::register(registry)
    }

    fn retained_window_config_target<'a>(verb: &str, view: Option<&'a semio_plugin::ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        crate::board_view::window_target(verb, view)
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller_id = registry.controller_id().to_string();
        registry.register(Block5dRetainedCommandJobFactory::new(&controller_id))?;
        registry.register(Block5dBrepPickerJobFactory::new(&controller_id))?;
        registry.register(export_brep_source::ExportFactory::new(&controller_id))
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if original.tool_id == "openImportBrep" && original.command.command_id() == "openImportBrep" {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, Block5dCommand::command_id, 4096, 1, false, |_| Block5dBrepPickerWork);
        }
        if original.tool_id == export_brep_source::COMMAND && original.command.command_id() == export_brep_source::COMMAND {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, Block5dCommand::command_id, export_brep_source::RAW_BYTES, 1, false, |_| export_brep_source::ExportWork::default());
        }
        if !BLOCK5D_RETAINED_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if original.command.command_id() != original.tool_id || block5d_retained_extent(&original.command, &original.snapshot, &original.interaction_state) != Some(1) {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "block5d-retained-command-tool-mismatch").into());
        }
        let tool_id = original.command.command_id();
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, Block5dCommand::command_id, if matches!(tool_id, "importSnapshot" | "importMesh") { semio_s_plugin_block_exchange::IMPORT_RAW_BYTES } else { BLOCK5D_RETAINED_RAW_BYTES }, BLOCK5D_RETAINED_WORK_ITEMS, false, |request| -> Box<dyn ArtifactCommandWork<EditorApp<Self>>> { match tool_id {
            "exportSnapshot" | "exportPuzzleCatalog" | "openImportSnapshot" | "importSnapshot" | "openImportMesh" | "importMesh" => Box::new(Block5dFileWork::new(tool_id)),
            _ => Box::new(BoundedArtifactCommandWork::new(tool_id, block5d_retained_reduce, block5d_retained_extent)),
        } })
    }

    fn build_original_picker_job(request: &mut Option<semio_plugin::ArtifactReservedToolJobRequest<EditorApp<Self>>>, body: &mut Option<Box<dyn semio_plugin::ArtifactReservedJob + Send>>, construction: &mut semio_framework_job::OriginalConstructionAdmission, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        semio_plugin::plugin_app_close_prelude::admit_reserved_work::<EditorApp<Self>, brep_import::Block5dPickedBrepWork>(request, body, construction, cx)
    }

    fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        Some(crate::config::schema::app_schema_descriptor())
    }

    /// 📄️ Boots on the bundled `hexagonal-cut-concrete-forest-left` example document (the same DSL
    /// `setActiveExample` parses), so the board window shows a part kind and the World3d window a
    /// `mesh_url` instead of the all-`Default` empty part kind — see
    /// `crate::standards::v1::subsets::any::io::text::snapshot::default_block5d_snapshot`.
    fn reference_birth()->Option<fn()->Result<Block5dSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(semio_s_artifact_block_5d_io::text::snapshot::default_block5d_snapshot())
    })}

    fn io() -> Option<semio_plugin::AppIo> {
        Some(block5d_io())
    }

    fn command_id(command: &Block5dCommand) -> &'static str {
        command.command_id()
    }

    /// 🎯️ Maps host action id + JSON args onto `Block5dCommand` — React/wgpu still speak the stringly
    /// `{action,args}` wire; this is the typed-command bridge until those call sites send `OpBinary`
    /// bytes directly.
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        let args = args.map(semio_framework_pack_json::from_dsl_value);
        let str_field = |key: &str| args.as_ref().and_then(|value| value.get(key)).and_then(Value::as_str).map(str::to_string);
        let text = |key: &str| args.as_ref().and_then(|value| value.get(key)).and_then(|value| value.as_str().map(str::to_string).or_else(|| value.as_f64().map(|number| number.to_string())).or_else(|| value.as_bool().map(|flag| flag.to_string()))).unwrap_or_default();
        let ids = || args.as_ref().and_then(|value| value.get("ids")).and_then(Value::as_array).map(|rows| rows.iter().filter_map(|row| row.as_str().map(str::to_string)).collect::<Vec<_>>()).unwrap_or_default();
        let number = |key: &str| args.as_ref().and_then(|value| value.get(key)).and_then(Value::as_f64).unwrap_or(0.0);
        let pose = args.as_ref().and_then(|value| value.get("camera").or(Some(value)));
        let point = |key: &str| {
            let axes = pose.and_then(|value| value.get(key)).and_then(Value::as_array);
            std::array::from_fn::<f64, 3, _>(|axis| axes.and_then(|rows| rows.get(axis)).and_then(Value::as_f64).unwrap_or(0.0))
        };
        match action {
            "patchPartKind" => Ok(Block5dCommand::PatchPartKind(patch_part_kind::PatchPartKind { field: text("field"), value: text("value") })),
            "patchEntity" => Ok(Block5dCommand::PatchEntity(patch_entity::PatchEntity { entity: text("entity"), id: text("id"), ids: ids(), field: text("field"), value: text("value") })),
            "removeEntity" => Ok(Block5dCommand::RemoveEntity(remove_entity::RemoveEntity { entity: text("entity"), id: text("id") })),
            "deleteSelection" => Ok(Block5dCommand::DeleteSelection(delete_selection::DeleteSelection { ids: ids() })),
            "duplicateSelection" => Ok(Block5dCommand::DuplicateSelection(duplicate_selection::DuplicateSelection { entity: text("entity"), id: text("id"), ids: ids() })),
            "addRepresentation" => Ok(Block5dCommand::AddRepresentation(add_representation::AddRepresentation {})),
            "addCompatibilityRule" => Ok(Block5dCommand::AddCompatibilityRule(add_compatibility_rule::AddCompatibilityRule {})),
            "addAttribute" => Ok(Block5dCommand::AddAttribute(add_attribute::AddAttribute {})),
            "addAuthor" => Ok(Block5dCommand::AddAuthor(add_author::AddAuthor {})),
            "setCamera" => {
                let axis = |key: &str| pose.and_then(|value| value.get(key)).and_then(Value::as_f64);
                let zoom = axis("zoom");
                Ok(Block5dCommand::SetCamera(match axis("x") {
                    Some(x) => set_camera::SetCamera { camera: None, board: Some(crate::board_view::BlockBoardView { x, y: axis("y").unwrap_or_default(), zoom: zoom.unwrap_or_default(), revision: 0, fitted: args.as_ref().and_then(|value| value.get("fitted")).and_then(Value::as_bool).unwrap_or_default() }) },
                    None => set_camera::SetCamera { camera: Some(semio_s_plugin_block::BlockCamera3d { position: point("position"), target: point("target"), zoom: zoom.unwrap_or(1.0) }), board: None },
                }))
            }
            "translateSelection" => Ok(Block5dCommand::TranslateSelection(translate_selection::TranslateSelection { mode: text("mode"), ids: ids(), dx: number("dx"), dy: number("dy"), dz: number("dz") })),
            "rotateSelection" => Ok(Block5dCommand::RotateSelection(rotate_selection::RotateSelection { mode: text("mode"), ids: ids(), ax: number("ax"), ay: number("ay"), az: number("az"), angle: number("angle") })),
            "focusSelection" => Ok(Block5dCommand::FocusSelection(focus_selection::FocusSelection { ids: ids() })),
            "openImportMesh" => Ok(Block5dCommand::OpenImportMesh(open_import_mesh::OpenImportMesh {})),
            "openImportBrep" => Ok(Block5dCommand::OpenImportBrep(open_import_brep::OpenImportBrep {})),
            "exportBrepSource" => Ok(Block5dCommand::ExportBrepSource(export_brep_source::ExportBrepSource {
                retained_byte_range_transport: match args.as_ref().and_then(|value| value.get("retainedByteRangeTransport")) {
                    None | Some(Value::Null) => None,
                    Some(value) => Some(value.as_str().ok_or_else(|| Fault::from("invalid-range-transport"))?.to_string()),
                },
            })),
            "importMesh" => Ok(Block5dCommand::ImportMesh(import_mesh::ImportMesh { name: str_field("name").unwrap_or_default(), payload: str_field("payload").unwrap_or_default() })),
            "addGripKind" => Ok(Block5dCommand::AddGripKind(add_grip_kind::AddGripKind {})),
            "removeGripKind" => Ok(Block5dCommand::RemoveGripKind(remove_grip_kind::RemoveGripKind { id: str_field("id").unwrap_or_default() })),
            "addGrip" => Ok(Block5dCommand::AddGrip(add_grip::AddGrip {})),
            "removeGrip" => Ok(Block5dCommand::RemoveGrip(remove_grip::RemoveGrip { id: str_field("id").unwrap_or_default() })),
            "setActiveExample" => Ok(Block5dCommand::SetActiveExample(set_active_example::SetActiveExample { id: str_field("exampleId").or_else(|| str_field("id")).unwrap_or_default() })),
            "edit" => Ok(Block5dCommand::Edit(edit::Edit { text: str_field("text").unwrap_or_default() })),
            "exportSnapshot" => Ok(Block5dCommand::ExportSnapshot(export_snapshot::ExportSnapshot { format: str_field("format").unwrap_or_default(), retained_zip_transport: match args.as_ref().and_then(|value| value.get("retainedZipTransport")) { None | Some(Value::Null) => None, Some(value) => Some(value.as_str().ok_or_else(|| Fault::from("invalid-catalog-transport"))?.to_string()) } })),
            "exportPuzzleCatalog" => Ok(Block5dCommand::ExportPuzzleCatalog(export_puzzle_catalog::ExportPuzzleCatalog { retained_zip_transport: match args.as_ref().and_then(|value| value.get("retainedZipTransport")) { None | Some(Value::Null) => None, Some(value) => Some(value.as_str().ok_or_else(|| Fault::from("invalid-catalog-transport"))?.to_string()) } })),
            "openImportSnapshot" => Ok(Block5dCommand::OpenImportSnapshot(open_import_snapshot::OpenImportSnapshot {})),
            "importSnapshot" => Ok(Block5dCommand::ImportSnapshot(import_snapshot::ImportSnapshot { name: str_field("name").unwrap_or_default(), payload: str_field("payload").unwrap_or_default() })),
            other => Err(Fault::from(format!(
                "action '{other}' is not a framework-reserved action (history/clipboard/revert/filter/noteShellCommand) — \
                 app actions are dispatched exclusively through the typed command channel now (see `dispatch_typed_command`)"
            ))),
        }
    }

    /// 📥️ Only an import carries a whole file over the wire.
    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<Self::Command>> {
        Some(&semio_plugin::OriginalActionCommandBridge(Self::command_from_action, |command| if matches!(command.command_id(), "importSnapshot" | "importMesh") { semio_s_plugin_block_exchange::IMPORT_RAW_BYTES } else { semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM }))
    }

    fn handle(
        command: &Block5dCommand,
        doc: &ArtifactView<'_, Block5dSnapshot>,
        cfg: &ConfigView<'_, Block5dConfig>,
        interaction: &InteractionView<'_>, view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Block5dMutation, Block5dConfigMutation, Self::DraftMutation>, Fault> {
        if let Block5dCommand::ImportSnapshot(payload) = command {
            return import_snapshot::import_answer(payload, doc.snapshot, view_state.map_or("", |view| view.locale.as_str()));
        }
        if let Block5dCommand::ImportMesh(payload) = command {
            return Ok(import_mesh::import_mesh_answer(payload, doc.snapshot, view_state.map_or("", |view| view.locale.as_str())));
        }
        block5d_reduce(command, &interaction.selection(BLOCK5D_INTERACTION_GRIP).ids, doc, cfg, view_state)
    }

    /// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: the `grip` domain's
    /// `HierarchyProvider::Topology` — every grip-kind is a root (`gripKind` granularity), every grip
    /// nests under its own `grip_kind` (`grip` granularity), so a stale selection is pruned the moment
    /// `removeGripKind`/`removeGrip` deletes its target, and hovering/selecting a kind can transitively
    /// reach its grips.
    fn interaction_topology(doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>) -> Result<InteractionTopology, semio_framework_value::ValueError> {
 Ok((||{
        let mut ordered: Vec<TopologyNode> = Vec::new();
        for kind in &doc.snapshot.grip_kinds {
            ordered.push(TopologyNode { id: format!("gripKind:{}", kind.id), granularity: BLOCK5D_GRANULARITY_GRIP_KIND.into(), parent: None });
        }
        for grip in &doc.snapshot.grips {
            ordered.push(TopologyNode { id: format!("grip:{}", grip.id), granularity: BLOCK5D_GRANULARITY_GRIP.into(), parent: Some(format!("gripKind:{}", grip.grip_kind)) });
        }
        for representation in &doc.snapshot.representations {
            ordered.push(TopologyNode { id: format!("representation:{}", representation.id), granularity: BLOCK5D_GRANULARITY_REPRESENTATION.into(), parent: None });
        }
        let mut domains = BTreeMap::new();
        domains.insert(BLOCK5D_INTERACTION_GRIP.to_string(), DomainTopology { ordered });
        InteractionTopology { domains }
    
})())
}

    fn render(body_key: &str, doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let labels = block5d_labels(view_state);
        let node = match body_key {
            board::BLOCK5D_BODY_BOARD => board::render(doc.snapshot, labels)?,
            world::BLOCK5D_BODY_WORLD => world::render_with_camera(doc.snapshot, labels, &[], _cfg.snapshot.camera.as_ref(), doc.committed_render_operation().map(|operation| operation.canonical_base_revision))?,
            document_panel::BLOCK5D_BODY_ARTIFACT => document_panel::render(doc.snapshot, labels, &semio_plugin::TreeWindows::for_body(view_state, document_panel::BLOCK5D_BODY_ARTIFACT))?,
            inspection_panel::BLOCK5D_BODY_INSPECTOR => inspection_panel::render(doc.snapshot, labels, &semio_plugin::TreeWindows::for_body(view_state, inspection_panel::BLOCK5D_BODY_INSPECTOR))?,
            _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}")))
                .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "block5d unknown-body label admission failed"))?,
        };
        Ok(semio_plugin::built_to_component_tree(node))
    }

    /// 🎯️ Render the world from the shared grip-domain selection.
    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Block5dSnapshot>,
        cfg: &ConfigView<'_, Block5dConfig>,
        view_state: &semio_plugin::ViewModel,
        _transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
        _cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let ids = &interaction.selection(BLOCK5D_INTERACTION_GRIP).ids;
        let labels = block5d_labels(view_state);
        let rendered = match body_key {
            world::BLOCK5D_BODY_WORLD => world::render_with_camera(doc.snapshot, labels, ids, cfg.snapshot.camera.as_ref(), doc.committed_render_operation().map(|operation| operation.canonical_base_revision)).map(semio_plugin::built_to_component_tree),
            board::BLOCK5D_BODY_BOARD => board::render_kept(doc.snapshot, labels, ids, &crate::board_view::current(cfg)).map(semio_plugin::built_to_component_tree),
            document_panel::BLOCK5D_BODY_ARTIFACT => document_panel::render_with_selection(doc.snapshot, labels, &semio_plugin::TreeWindows::for_body(view_state, document_panel::BLOCK5D_BODY_ARTIFACT), ids).map(semio_plugin::built_to_component_tree),
            inspection_panel::BLOCK5D_BODY_INSPECTOR => inspection_panel::render_with_selection(doc.snapshot, labels, &semio_plugin::TreeWindows::for_body(view_state, inspection_panel::BLOCK5D_BODY_INSPECTOR), ids).map(semio_plugin::built_to_component_tree),
            _ => Self::render(body_key, doc, cfg, view_state),
        };
        rendered.map(Some).map_err(Into::into)
    }

    /// 🌉️ Exports the bounded exact 5D catalog or the whole Block document.
    fn export_media(port: &str, doc: &ArtifactView<'_, Block5dSnapshot>) -> Result<Media, MediaError> {
        if port == BLOCK5D_GEOMETRY_OUTPUT || port == "catalog:out" {
            use semio_s_artifact_block_5d_io_write::puzzle_catalog::{PUZZLE5D_GEOMETRY_SCHEMA, puzzle5d_geometry_json};
            let invalid = |error: &'static str| MediaError::Payload(port.into(), error.into());
            let json = puzzle5d_geometry_json(doc.snapshot).map_err(invalid)?;
            let payload = MediaPayload::Intrinsic {
                schema: PUZZLE5D_GEOMETRY_SCHEMA.into(),
                value: semio_framework_value::DslValue::String(json),
            };
            return Ok(Media { media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type }, payload });
        }
        if port == BLOCK5D_CATALOG_BUNDLE_OUTPUT {
            use semio_s_artifact_block_5d_io_write::puzzle_catalog::{PUZZLE5D_BUNDLE_SCHEMA, puzzle5d_geometry_bundle};
            let bytes = puzzle5d_geometry_bundle(doc.snapshot).map_err(|error| MediaError::Payload(port.into(), error.into()))?;
            return Ok(Media { media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type }, payload: MediaPayload::Intrinsic { schema: PUZZLE5D_BUNDLE_SCHEMA.into(), value: semio_framework_value::DslValue::Bytes(bytes) } });
        }
        if port != "artifact:out" { return Err(MediaError::NotImplemented); }
        let media_type = Self::io().map_or(MediaType { class: MediaClass::Kit, form: MediaForm::Type }, |io| io.artifact_media_type);
        let bytes = pack::snapshot::ArtifactPack::encode_pack(doc.snapshot);
        Ok(Media { media_type, payload: MediaPayload::Structured { schema: Self::DOCUMENT_SCHEMA.to_string(), json: store::pack_rt::pack_value_to_base64(&bytes) } })
    }
}
//#endregion 🔖️Block5dPlayApp

//#region 🔖️Manifest
/// 🎯️ Ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.4: `Editor::builder`
/// takes only `BLOCK5D_DIALECT` (the surface id/label are derived, never hand-written) and the
/// chain ends with `.build_definition()` returning `AppDefinition` directly — no more
/// `App::from_builder(...)` wrapper. `EditorBuilder` has neither `.example(...)` nor `.workflow(...)`
/// (contract §2.4's `App { definition, examples }` split — `.editor::<E>(def)` only ever takes the
/// bare definition), so the two `.example(BLOCK5D_EXAMPLE_*, …)` calls and the no-op
/// `.workflow("block5d", …)` call this app used to end with are DROPPED here, not silently ported —
/// the subset's own `📚️examples/🎬️{hexagonal-cut-concrete-forest-left,nakagin-capsule}` facet
/// (untouched, already wired in `🦀️.rs`'s Examples region) is the modern, role-agnostic
/// replacement surface for app-level example registration.
pub fn create_block5d_app() -> semio_plugin::AppDefinition {
    let mut definition = Editor::builder(semio_s_artifact_block_5d_model::BLOCK5D_DIALECT)
            .document(["semio", "block", "5d"])
            .artifact_kind(artifact_kind())
            .artifact_kind(block5d_catalog_artifact_kind())
            .artifact_kind(block5d_catalog_bundle_artifact_kind())
            .icon_id("layers")
            .mode_def(edit_mode::definition())
            .default_mode_id(edit_mode::BLOCK5D_PLAY_MODE_EDIT)
            .window_kind_def(board::definition())
            .window_kind_def(world::definition())
            .interaction(InteractionDefinition {
                id: BLOCK5D_INTERACTION_GRIP.into(),
                label: LocalizedLabel::native("Grips", "Griffe"),
                granularities: vec![
                    GranularityDefinition { id: BLOCK5D_GRANULARITY_GRIP.into(), label: LocalizedLabel::native("Grip", "Griff"), icon_id: "circle-dot".into() },
                    GranularityDefinition { id: BLOCK5D_GRANULARITY_GRIP_KIND.into(), label: LocalizedLabel::native("Grip Kind", "Griffart"), icon_id: "circle".into() },
                    GranularityDefinition { id: BLOCK5D_GRANULARITY_REPRESENTATION.into(), label: LocalizedLabel::native("Representation", "Darstellung"), icon_id: "box".into() },
                ],
                hierarchy: HierarchyProvider::Topology,
                hover: HoverSpec { transitive: true, ..HoverSpec::default() },
                selection: SelectionSpec { modes: vec![SelectionMode::Multiple, SelectionMode::Single], methods: vec![SelectionMethod::Pick], merges: vec![MergeMode::Replace, MergeMode::Additive], transitive: false, broadcast: true },
            })
            .window_kind_interactions(board::BLOCK5D_WINDOW_BOARD, vec![InteractionRef::new(BLOCK5D_INTERACTION_GRIP)])
            .window_kind_interactions(world::BLOCK5D_WINDOW_WORLD, vec![InteractionRef::new(BLOCK5D_INTERACTION_GRIP)])
            .panel_tab_def(document_panel::definition())
            .panel_tab_def(inspection_panel::definition())
            .command(CommandDefinition::bounded_catalog("patchPartKind", LocalizedLabel::native("Edit Part Field", "Teilfeld bearbeiten"), "document", semio_plugin::ActionKind::Mutation).with_in_palette(false))
            .command(CommandDefinition::bounded_catalog("patchEntity", LocalizedLabel::native("Edit Field", "Feld bearbeiten"), "document", semio_plugin::ActionKind::Mutation).with_in_palette(false))
            .command(CommandDefinition::bounded_catalog("removeEntity", LocalizedLabel::native("Remove Entry", "Eintrag entfernen"), "document", semio_plugin::ActionKind::Mutation).with_in_palette(false))
            .action_destructive("removeEntity")
            .app_command("addGripKind", LocalizedLabel::native("Add Grip Kind", "Griffart hinzufügen"), "document", semio_plugin::ActionKind::Mutation)
            .command(CommandDefinition::bounded_catalog("removeGripKind", LocalizedLabel::native("Remove Grip Kind", "Griffart entfernen"), "document", semio_plugin::ActionKind::Mutation).with_in_palette(false))
            .action_destructive("removeGripKind")
            .app_command("addGrip", LocalizedLabel::native("Add Grip", "Griff hinzufügen"), "document", semio_plugin::ActionKind::Mutation)
            .command(CommandDefinition::bounded_catalog("removeGrip", LocalizedLabel::native("Remove Grip", "Griff entfernen"), "document", semio_plugin::ActionKind::Mutation).with_in_palette(false))
            .action_destructive("removeGrip")
            .app_command("addRepresentation", LocalizedLabel::native("Add Representation", "Darstellung hinzufügen"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("addCompatibilityRule", LocalizedLabel::native("Add compatibility rule", "Kompatibilitätsregel hinzufügen"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("addAttribute", LocalizedLabel::native("Add Attribute", "Attribut hinzufügen"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("addAuthor", LocalizedLabel::native("Add Author", "Autor hinzufügen"), "document", semio_plugin::ActionKind::Mutation)
            .app_command("duplicateSelection", LocalizedLabel::native("Duplicate Selection", "Auswahl duplizieren"), "edit", semio_plugin::ActionKind::Mutation)
            .app_command("deleteSelection", LocalizedLabel::native("Delete Selection", "Auswahl löschen"), "edit", semio_plugin::ActionKind::Mutation)
            .action_destructive("deleteSelection")
            .command(CommandDefinition::new("setActiveExample", LocalizedLabel::native("Load Example", "Beispiel laden"), "document", "panel-left", semio_plugin::ActionKind::Mutation).with_in_palette(false))
            .action_destructive("setActiveExample")
            .command(CommandDefinition::bounded_catalog("edit", LocalizedLabel::native("Replace from JSON", "Aus JSON ersetzen"), "document", semio_plugin::ActionKind::Mutation).with_in_palette(false))
            .window_kind_actions(world::BLOCK5D_WINDOW_WORLD, vec![semio_plugin::ActionDefinition::new("setCamera", LocalizedLabel::native("Set Camera", "Kamera festlegen"), semio_plugin::ActionKind::View, "camera")])
            .window_kind_actions(board::BLOCK5D_WINDOW_BOARD, vec![semio_plugin::ActionDefinition { in_palette: false, ..semio_plugin::ActionDefinition::new("setCamera", LocalizedLabel::native("Keep Canvas View", "Zeichenflächenansicht merken"), semio_plugin::ActionKind::View, "camera") }])
            .action_audience("setCamera", semio_plugin::CapabilityAudience::Chrome)
            .command(CommandDefinition::bounded_catalog("translateSelection", LocalizedLabel::native("Move Grips", "Griffe verschieben"), "edit", semio_plugin::ActionKind::Mutation).with_in_palette(false))
            .command(CommandDefinition::bounded_catalog("rotateSelection", LocalizedLabel::native("Rotate Grips", "Griffe drehen"), "edit", semio_plugin::ActionKind::Mutation).with_in_palette(false))
            .app_command("focusSelection", LocalizedLabel::native("Focus Selection", "Auswahl fokussieren"), "view", semio_plugin::ActionKind::View)
            .keybinding("f", "focusSelection")
            .keybinding("mod+i", "openImportMesh")
            .keybinding("g", "addGrip")
            .keybinding("shift+g", "addGripKind")
            .keybinding("mod+d", "duplicateSelection")
            .keybinding("delete", "deleteSelection")
            .keybinding("backspace", "deleteSelection")
            .action_interactive_job("patchPartKind", InteractiveJobClassification::Migrated)
            .action_interactive_job("addGripKind", InteractiveJobClassification::Migrated)
            .action_interactive_job("removeGripKind", InteractiveJobClassification::Migrated)
            .action_interactive_job("addGrip", InteractiveJobClassification::Migrated)
            .action_interactive_job("removeGrip", InteractiveJobClassification::Migrated)
            .action_interactive_job("setActiveExample", InteractiveJobClassification::Migrated)
            .action_interactive_job("edit", InteractiveJobClassification::Migrated)
            .action_interactive_job("patchEntity", InteractiveJobClassification::Migrated)
            .action_interactive_job("removeEntity", InteractiveJobClassification::Migrated)
            .action_interactive_job("deleteSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("duplicateSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("addRepresentation", InteractiveJobClassification::Migrated)
            .action_interactive_job("addCompatibilityRule", InteractiveJobClassification::Migrated)
            .action_interactive_job("addAttribute", InteractiveJobClassification::Migrated)
            .action_interactive_job("addAuthor", InteractiveJobClassification::Migrated)
            .action_interactive_job("setCamera", InteractiveJobClassification::Migrated)
            .action_interactive_job("translateSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("rotateSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("focusSelection", InteractiveJobClassification::Migrated)
            .default_layout(edit_mode::layout())
            .io(block5d_io())
            .action_describe("patchPartKind", LocalizedLabel::native("Sets one field of the 5D block's part kind: its name, label, variant, description or icon.", "Setzt ein Feld der Teilart des 5D-Blocks: Name, Bezeichnung, Variante, Beschreibung oder Symbol."))
            .action_describe("addGripKind", LocalizedLabel::native("Adds a new grip kind (a named, coloured connector type with a default rope kind) to the 5D block.", "Fügt dem 5D-Block eine neue Griffart hinzu (einen benannten, farbigen Verbindertyp mit Standard-Seilart)."))
            .action_describe("removeGripKind", LocalizedLabel::native("Removes one grip kind by id together with its grips.", "Entfernt eine Griffart anhand ihrer Id samt ihren Griffen."))
            .action_describe("addGrip", LocalizedLabel::native("Adds a new grip of the first grip kind on the rim of the part, creating a grip kind if there is none.", "Fügt einen neuen Griff der ersten Griffart am Rand des Teils hinzu und legt bei Bedarf eine Griffart an."))
            .action_describe("removeGrip", LocalizedLabel::native("Removes one grip by id from the 5D block.", "Entfernt einen Griff anhand seiner Id aus dem 5D-Block."))
            .action_describe("setActiveExample", LocalizedLabel::native("Loads one of the plugin's bundled 5D block examples into the document, replacing what differs, by example id.", "Lädt eines der mitgelieferten 5D-Block-Beispiele in das Dokument und ersetzt Abweichendes, anhand der Beispiel-Id."))
            .action_describe("edit", LocalizedLabel::native("Replaces the whole 5D block document with one parsed from the given JSON text; invalid or identical JSON changes nothing.", "Ersetzt das gesamte 5D-Block-Dokument durch eines aus dem angegebenen JSON-Text; ungültiges oder identisches JSON ändert nichts."))
            .app_command("exportSnapshot", LocalizedLabel::native("Export Mesh or Block File…", "Netz oder Blockdatei exportieren…"), "transfer", semio_plugin::ActionKind::Shell)
            .command_args("exportSnapshot", vec![semio_s_plugin_block_exchange::puzzle_format_arg(), semio_plugin::ActionArgDef::text("retainedZipTransport", LocalizedLabel::native("Retained ZIP transport", "Retained-ZIP-Transport")).hidden()])
            .command(CommandDefinition::bounded_catalog("openImportBrep", LocalizedLabel::native("Import Semio BRep", "Semio-BRep importieren"), "transfer", semio_plugin::ActionKind::Shell))
            .action_interactive_job("openImportBrep", InteractiveJobClassification::Migrated)
            .app_command("exportBrepSource", LocalizedLabel::native("Export Semio BRep", "Semio-BRep exportieren"), "transfer", semio_plugin::ActionKind::Shell)
            .action_interactive_job("exportBrepSource", InteractiveJobClassification::Migrated)
            .command_args("exportBrepSource", vec![semio_plugin::ActionArgDef::text("retainedByteRangeTransport", LocalizedLabel::native("Retained byte range transport", "Transport gespeicherter Bytebereiche")).hidden()])
            .action_describe("exportBrepSource", LocalizedLabel::native("Downloads the original BRep for the selected representation or the only original in the block.", "Lädt das ursprüngliche BRep der gewählten Darstellung oder das einzige Original im Block herunter."))
            .app_command("openImportMesh", LocalizedLabel::native("Import Mesh…", "Netz importieren…"), "transfer", semio_plugin::ActionKind::Shell)
            .action_interactive_job("openImportMesh", InteractiveJobClassification::Migrated)
            .command(CommandDefinition::bounded_catalog("importMesh", LocalizedLabel::native("Add Mesh File", "Netzdatei hinzufügen"), "transfer", semio_plugin::ActionKind::Mutation).with_in_palette(false))
            .command_args("importMesh", block5d_mesh_args())
            .action_interactive_job("importMesh", InteractiveJobClassification::Migrated)
            .app_command("openImportSnapshot", LocalizedLabel::native("Import Block File…", "Blockdatei importieren…"), "transfer", semio_plugin::ActionKind::Shell)
            .command(CommandDefinition::bounded_catalog("importSnapshot", LocalizedLabel::native("Import File", "Datei importieren"), "transfer", semio_plugin::ActionKind::Mutation).with_in_palette(false))
            .command_args("importSnapshot", semio_plugin::ActionArgDef::file_drop(&semio_s_plugin_block_exchange::DOCUMENT_EXTENSIONS, semio_s_plugin_block_exchange::IMPORT_FILE_BYTES as u32))
            .action_interactive_job("exportSnapshot", InteractiveJobClassification::Migrated)
            .app_command("exportPuzzleCatalog", LocalizedLabel::native("Export Puzzle Catalog", "Puzzle-Katalog exportieren"), "transfer", semio_plugin::ActionKind::Shell)
            .action_interactive_job("exportPuzzleCatalog", InteractiveJobClassification::Migrated)
            .command_args("exportPuzzleCatalog", vec![semio_plugin::ActionArgDef::text("retainedZipTransport", LocalizedLabel::native("Retained ZIP transport", "Retained-ZIP-Transport")).hidden()])
            .action_describe("exportPuzzleCatalog", LocalizedLabel::native("Downloads a part catalog for importing into Puzzle 5D.", "Lädt einen Teilekatalog zum Import in Puzzle 5D herunter."))
            .action_interactive_job("openImportSnapshot", InteractiveJobClassification::Migrated)
            .action_interactive_job("importSnapshot", InteractiveJobClassification::Migrated)
            .action_describe("exportSnapshot", LocalizedLabel::native("Downloads the whole block, a Puzzle geometry catalog, or all its representations as one mesh or picture file.", "Lädt den gesamten Block, einen Puzzle-Geometriekatalog oder alle seine Darstellungen als eine Netz- oder Bilddatei herunter."))
            .action_describe("openImportSnapshot", LocalizedLabel::native("Opens the file picker: a JSON, text or ZIP file of up to 4 MiB replaces the block.", "Öffnet die Dateiauswahl: eine JSON-, Text- oder ZIP-Datei bis 4 MiB ersetzt den Block."))
            .action_describe("openImportMesh", LocalizedLabel::native("Import a GLB, glTF, OBJ, STL or PLY file up to 64 MiB. In the browser, select the glTF with its BIN and images together (8 MiB total).", "Importiert GLB, glTF, OBJ, STL oder PLY bis 64 MiB. Wähle im Browser die glTF-Datei zusammen mit BIN-Datei und Bildern aus (insgesamt 8 MiB)."))
            .action_describe("translateSelection", LocalizedLabel::native("Moves the selected grips as one edit: without a selection mode in the plan by dx and dy, with one in the world by dx, dy and dz.", "Verschiebt die ausgewählten Griffe in einem Schritt: ohne Auswahlmodus im Grundriss um dx und dy, mit Auswahlmodus in der Welt um dx, dy und dz."))
            .action_describe("rotateSelection", LocalizedLabel::native("Turns the selected grips about their common centre by an angle in radians, as one edit.", "Dreht die ausgewählten Griffe in einem Schritt um einen Winkel in Radiant um ihre gemeinsame Mitte."))
            .action_describe("focusSelection", LocalizedLabel::native("Frames the selected grips, or all grips, in the world window.", "Rahmt die ausgewählten oder alle Griffe im Weltfenster ein."))
            .action_describe("importSnapshot", LocalizedLabel::native("Reads an opened or dropped file: JSON, text or ZIP of up to 4 MiB replaces the block.", "Liest eine geöffnete oder abgelegte Datei: JSON, Text oder ZIP bis 4 MiB ersetzt den Block."))
            .action_describe("importMesh", LocalizedLabel::native("Adds an opened or dropped GLB, glTF, OBJ, STL or PLY file of up to 64 MiB as one representation that can be undone.", "Fügt eine geöffnete oder abgelegte GLB-, glTF-, OBJ-, STL- oder PLY-Datei bis 64 MiB als eine Darstellung hinzu, die sich rückgängig machen lässt."))
            .action_destructive("edit")
            .action_describe("patchEntity", LocalizedLabel::native("Sets one field of a grip, grip kind, representation, compatibility rule, attribute, author or of the part's presentation.", "Setzt ein Feld eines Griffs, einer Griffart, Darstellung, Kompatibilitätsregel, eines Attributs, Autors oder der Teildarstellung."))
            .action_describe("removeEntity", LocalizedLabel::native("Removes one entry of the block by its id or key.", "Entfernt einen Eintrag des Blocks anhand seiner Id oder seines Schlüssels."))
            .action_describe("deleteSelection", LocalizedLabel::native("Removes the selected grips, grip kinds and representations; a removed kind takes its grips with it.", "Entfernt die ausgewählten Griffe, Griffarten und Darstellungen; eine entfernte Art nimmt ihre Griffe mit."))
            .action_describe("duplicateSelection", LocalizedLabel::native("Copies the selected grips and grip kinds, or one representation or rule.", "Kopiert die ausgewählten Griffe und Griffarten oder eine Darstellung oder Regel."))
            .action_describe("addRepresentation", LocalizedLabel::native("Adds an empty representation to the block.", "Fügt dem Block eine leere Darstellung hinzu."))
            .action_describe("addCompatibilityRule", LocalizedLabel::native("Adds a compatibility rule between grip kinds.", "Fügt eine Kompatibilitätsregel zwischen Griffarten hinzu."))
            .action_describe("addAttribute", LocalizedLabel::native("Adds an attribute to the block.", "Fügt dem Block ein Attribut hinzu."))
            .action_describe("addAuthor", LocalizedLabel::native("Adds an author to the block.", "Fügt dem Block einen Autor hinzu."))
            .action_describe("setCamera", LocalizedLabel::native("Keeps the camera of the world window, or the pan and zoom of the plan window; the block is not changed.", "Behält die Kamera des Weltfensters oder Ausschnitt und Zoom des Grundrissfensters; der Block ändert sich nicht."))
            .build_definition();
    if let Some(command) = definition.commands.iter_mut().find(|command| command.id == "openImportBrep") { command.required_host_ingress = Some(semio_framework::manifest::HostIngress::OriginalMedia); }
    definition
}
/// 🐘️ What the mesh picker and a mesh drop take: files above the inline size stay beside the document as GLB.
fn block5d_mesh_args() -> Vec<semio_plugin::ActionArgDef> {
    let inline = f64::from(semio_s_plugin_block_exchange::MESH_INLINE_BYTES as u32);
    let above = semio_plugin::ActionArgDef::with_schema("fileReferenceAbove", LocalizedLabel::native("Mesh kept beside the document above", "Netz ab dieser Größe neben dem Dokument"), semio_framework::ArgSchema::number(None, Some(inline), None, true)).hidden();
    let glb = semio_plugin::ActionArgDef::toggle("fileModelAsGlb", LocalizedLabel::native("Model files as GLB", "Modelldateien als GLB")).hidden();
    let mut args = semio_plugin::ActionArgDef::file_drop(&semio_s_plugin_block_exchange::MESH_EXTENSIONS, semio_s_plugin_block_exchange::MESH_FILE_BYTES as u32);
    let set = semio_plugin::ActionArgDef::toggle("fileModelSetAsGlb", LocalizedLabel::native("Selected glTF resources as GLB", "Ausgewählte glTF-Ressourcen als GLB")).hidden();
    let obj = semio_plugin::ActionArgDef::toggle("fileObjSetAsGlb", LocalizedLabel::native("Selected OBJ resources as GLB", "Ausgewählte OBJ-Ressourcen als GLB")).hidden();
    args.extend([above, glb, set, obj]);
    args
}

#[cfg(test)]
#[test]
fn obj_companion_marker_is_a_single_hidden_boolean() {
    let args = block5d_mesh_args();
    let markers: Vec<_> = args.iter().filter(|arg| arg.id == "fileObjSetAsGlb").collect();
    assert_eq!(markers.len(), 1);
    assert!(matches!(&markers[0].schema, semio_framework::ArgSchema::Boolean));
    assert_eq!(markers[0].presentation, Some(semio_framework::ArgPresentation::Hidden));
    assert!(!markers[0].required);
}
//#endregion 🔖️Manifest

//#region 🧪️UnitTests
#[cfg(test)]
#[path = "🧪️tests/🖱️context-menu/🦀️.rs"]
mod context_menu_tests;
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
pub(crate) mod unit_tests;
//#endregion 🧪️UnitTests

//#region 🪢️Mounts
pub use semio_s_artifact_block_5d_editor_state::config;
/// 🪟️ The window whose canvas view [`board_view`] keeps.
pub const BLOCK_BOARD_VIEW_WINDOW_KIND: &str = board::BLOCK5D_WINDOW_BOARD;
#[path = "../../../../../../../🔨️modules/🪟️board-view/🦀️.rs"]
pub mod board_view;
pub use semio_s_artifact_block_5d_editor_state::presence;
#[path = "🗣️terminology/🦀️.rs"]
pub mod terminology;
#[path = "🧩️entities/🦀️.rs"]
pub mod entities;
#[path = "."]
pub mod commands {
    #[path = "🎮️commands/🗂️open-import-mesh/🦀️.rs"]
    pub mod open_import_mesh;
    #[path = "🎮️commands/📤️export-snapshot/🦀️.rs"]
    pub mod export_snapshot;
    #[path = "🎮️commands/📥️import-snapshot/🦀️.rs"]
    pub mod import_snapshot;
    #[path = "🎮️commands/🧊️import-mesh/🦀️.rs"]
    pub mod import_mesh;
    #[path = "🎮️commands/🗂️open-import-snapshot/🦀️.rs"]
    pub mod open_import_snapshot;
    #[path = "🎮️commands/selection_commands.rs"]
    mod selection_commands;
    pub use selection_commands::{focus_selection, translate_selection, rotate_selection, delete_selection, duplicate_selection};
    #[path = "🎮️commands/grip_commands.rs"]
    mod grip_commands;
    pub use grip_commands::{add_grip, add_grip_kind, remove_grip, remove_grip_kind, patch_part_kind};
    #[path = "🎮️commands/entity_commands.rs"]
    mod entity_commands;
    pub use entity_commands::{add_attribute, add_author, add_compatibility_rule, add_representation, patch_entity, remove_entity};
    #[path = "🎮️commands/utility_commands.rs"]
    mod utility_commands;
    pub use utility_commands::{set_camera, edit, set_active_example};
}
#[path = "."]
pub mod modes {
    #[path = "🎭️modes/✏️edit/🦀️.rs"]
    pub mod edit;
}
#[path = "."]
pub mod panels {
    #[path = "📌️panels/🗿️artifact/🦀️.rs"]
    pub mod document;
    #[path = "📌️panels/🔍️inspection/🦀️.rs"]
    pub mod inspection;
}
//#endregion 🪢️Mounts

#[cfg(test)]
mod byte_reference_query_tests {
    use super::*;

    #[test]
    fn snapshot_references_are_closed_and_admitted() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️byte-references.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let mut snapshot = Block5dSnapshot::default();
            for (index, url) in row["urls"].as_array().unwrap().iter().enumerate() {
                snapshot.representations.push(semio_s_plugin_block::BlockRepresentation { id: index.to_string(), name: String::new(), mesh_url: Some(url.as_str().unwrap().into()), tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() });
            }
            let mut output = [0u8; 4096];
            let len = <Block5dPlayApp as ArtifactEditor>::document_query(&snapshot, 1, "archive-byte-references-v1", &[], &mut output, &mut |_| true).unwrap();
            let actual: serde_json::Value = serde_json::from_slice(&output[..len]).unwrap();
            let expected = if row["expected"].is_null() { serde_json::json!({"version":1,"error":"invalid-reference"}) } else { serde_json::json!({"version":1,"references":row["expected"]}) };
            assert_eq!(actual, expected);
            assert!(<Block5dPlayApp as ArtifactEditor>::document_query(&snapshot, 1, "archive-byte-references-v1", &[], &mut output, &mut |_| false).is_none());
            assert!(<Block5dPlayApp as ArtifactEditor>::document_query(&snapshot, 1, "archive-byte-references-v1", b"x", &mut output, &mut |_| true).is_none());
        }
    }
    #[test]
    fn typed_history_keeps_forward_and_inverse_mesh_roots() {
        let root = format!("semio-blob:{}:3b", "a".repeat(64));
        let representation = semio_s_plugin_block::BlockRepresentation { id: "one".into(), name: String::new(), mesh_url: Some(root.clone()), tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() };
        let create = Block5dMutation::CreateRepresentation(semio_s_artifact_block_5d_mut_representations::create_representation::CreateRepresentation { representation, index: None });
        let change = Block5dMutation::ChangeRepresentationMeshUrl(semio_s_artifact_block_5d_mut_representations::change_representation_mesh_url::ChangeRepresentationMeshUrl { id: "one".into(), new_mesh_url: Some(root) });
        let mut output = [semio_os_kernel::ByteReference { root: [0; 32], byte_size: 0 }];
        for mutation in [create, change] {
            assert_eq!(<Block5dPlayApp as ArtifactEditor>::mutation_byte_references(&mutation, &mut output, &mut |_| true), Some(1));
            assert_eq!(output[0].root, [0xaa; 32]); assert_eq!(output[0].byte_size, 3);
            assert_eq!(<Block5dPlayApp as ArtifactEditor>::mutation_byte_references(&mutation, &mut [], &mut |_| true), None);
            assert_eq!(<Block5dPlayApp as ArtifactEditor>::mutation_byte_references(&mutation, &mut output, &mut |_| false), None);
        }
    }

}
