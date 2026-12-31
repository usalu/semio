//! 📤️ Remodeling play app panel — the Export tab: the unit, up axis and texture size once for every file, then one row
//! per file kind with one button. The panel stays the same size whatever the document holds.

use semio_s_artifact_remodel_remodeling_cmd_ingest::editor::remodeling::commands::export_model::{ORIGINAL_ASSEMBLY_DE, ORIGINAL_ASSEMBLY_EN, ORIGINAL_ASSEMBLY_FORMAT};
use semio_plugin::plugin_app_close_prelude::{Buildable, HasBase, HasChildren, HasStackLayout};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::{remodeling_action, ui_label, ui_value_map, ui_value_text, REMODELING_PLAY_APP_ID};
use semio_s_artifact_remodel_remodeling_mesh_export::editor::remodeling::mesh_files::{MeshFileKind, MESH_FILE_AUTO, MESH_FILE_KINDS, MESH_FILE_UNITS, MESH_FILE_UPS, MESH_TEXTURE_EDGES, MESH_TEXTURE_ORIGINAL};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{MeshSource, RemodelingSnapshot};
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::transient::RemodelingTransient;
use semio_plugin::BuiltNode;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::Trigger;
use semio_plugin::UiAssemblyResult;
use semio_ui_contract as ui;
use semio_ui_locale::{Locale, LocalizedLabel, Terminology};

//#region 🔖️Constants
pub const REMODELING_PANEL_EXPORT_ID: &str = "remodeling.export";
pub const REMODELING_PLAY_BODY_EXPORT: &str = "remodeling.play.export";
const ACTION: &str = "exportMeshFile";
const CHOOSE: &str = "setExportOption";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(REMODELING_PANEL_EXPORT_ID.into()), label: LocalizedLabel::native("Export", "Export"), group: PanelGroup::Workbench, body_key: Some(REMODELING_PLAY_BODY_EXPORT.into()), children: Vec::new() }
}
//#endregion 🔖️Definition

//#region 🔖️Render
fn localized(en: &str, de: &str, locale: Locale) -> String {
    LocalizedLabel::native(en, de).resolve(Terminology::Native, locale).to_string()
}

fn failed() -> semio_plugin::PluginAssemblyError {
    semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "the export panel exceeded a fixed UI capacity")
}

fn text(value: &str) -> UiAssemblyResult<semio_plugin::UiText> {
    semio_plugin::UiText::try_from_str(value).ok_or_else(failed)
}

/// 🎚️ One shared choice: a select that keeps the picked value in the editor.
fn choice(option: &str, label: &str, current: &str, choices: &[(&str, String)]) -> UiAssemblyResult<BuiltNode> {
    let id = format!("remodeling-export.{option}");
    let (action, args) = remodeling_action(CHOOSE, Some(ui_value_map([("option", ui_value_text(option)?)])?))?;
    let mut select = ui::select(text(current)?).try_id(format!("{id}.control")).map_err(|_| failed())?;
    for (value, name) in choices {
        select = select.try_item(text(value)?, ui_label(name)?).map_err(|_| failed())?;
    }
    let mut control = select.try_on_with(Trigger::Change, action, args.ok_or_else(failed)?).map_err(|_| failed())?.try_build().map_err(|_| failed())?;
    control.accessibility.label = Some(ui_label(label)?);
    ui::tree_item(ui_label(label)?).try_id(id).map_err(|_| failed())?.try_child(control).map_err(|_| failed())?.try_build().map_err(|_| failed())
}

/// 📥️ The row of one file kind in the chosen unit, up axis and texture size; a choice the kind cannot be written with
/// leaves it its own. Without its data it is disabled and says why.
fn row(kind: &MeshFileKind, chosen: &RemodelingTransient, missing: Option<&str>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let unit = MESH_FILE_UNITS.iter().find(|(id, _)| *id == chosen.export_unit);
    let up = MESH_FILE_UPS.iter().find(|(id, up)| *id == chosen.export_up && kind.allows(*up));
    let texture = MESH_TEXTURE_EDGES.iter().find(|(id, _)| kind.is_textured() && *id == chosen.export_texture);
    let shown_unit = unit.map_or_else(|| MESH_FILE_UNITS.iter().find(|(_, value)| *value == kind.unit).map_or("m", |(id, _)| *id), |(id, _)| *id);
    let shown_up = match up.map_or(kind.up, |(_, up)| *up) {
        semio_s_artifact_remodel_remodeling_mesh_export::editor::remodeling::mesh_files::MeshFileUp::Y => localized("Y up", "Y oben", locale),
        semio_s_artifact_remodel_remodeling_mesh_export::editor::remodeling::mesh_files::MeshFileUp::Z => localized("Z up", "Z oben", locale),
    };
    let label = format!("{} · {shown_unit}, {shown_up}", localized(kind.en, kind.de, locale));
    let mut action = semio_plugin::row_action("download", &localized("Export", "Exportieren", locale), ACTION, semio_plugin::RowActionPlacement::Row)?;
    if let Some(reason) = missing {
        action = action.disabled_because(reason.try_into().map_err(|_| failed())?);
    }
    let arguments = ui_value_map([
        ("format", ui_value_text(kind.id)?),
        ("unit", ui_value_text(unit.map_or(MESH_FILE_AUTO, |(id, _)| *id))?),
        ("up", ui_value_text(up.map_or(MESH_FILE_AUTO, |(id, _)| *id))?),
        ("texture", ui_value_text(texture.map_or(MESH_TEXTURE_ORIGINAL, |(id, _)| *id))?),
    ])?;
    ui::tree_item(ui_label(&label)?)
        .try_id(format!("remodeling-export.{}", kind.id))
        .map_err(|_| failed())?
        .target(semio_plugin::row_target(REMODELING_PLAY_APP_ID, Some(arguments), missing.is_none().then_some(ACTION))?)
        .try_row_action(action)
        .map_err(|(_, _)| failed())?
        .try_build()
        .map_err(|_| failed())
}

/// 🏘️ Downloads the unchanged, instanced authored example independently of the open document.
fn original_example(locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let label = localized(ORIGINAL_ASSEMBLY_EN, ORIGINAL_ASSEMBLY_DE, locale);
    let action = semio_plugin::row_action("download", &localized("Download original", "Original herunterladen", locale), "exportModel", semio_plugin::RowActionPlacement::Row)?;
    let args = ui_value_map([("format", ui_value_text(ORIGINAL_ASSEMBLY_FORMAT)?)])?;
    ui::tree_item(ui_label(&label)?).try_id("remodeling-export.original-assembly").map_err(|_| failed())?.target(semio_plugin::row_target(REMODELING_PLAY_APP_ID, Some(args), Some("exportModel"))?).try_row_action(action).map_err(|(_, _)| failed())?.try_build().map_err(|_| failed())
}

/// 🧩️ Exports the current document's shared component assembly.
fn current_assembly(scene: &RemodelingSnapshot, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let present = scene.component_assembly.is_some();
    let mut action = semio_plugin::row_action("download", &localized("Export assembly", "Baugruppe exportieren", locale), "exportModel", semio_plugin::RowActionPlacement::Row)?;
    if !present {
        action = action.disabled_because(localized("No component assembly in this document.", "Keine Bauteilbaugruppe in diesem Dokument.", locale).try_into().map_err(|_| failed())?);
    }
    let args = ui_value_map([("format", ui_value_text("glb")?)])?;
    ui::tree_item(ui_label(&localized("Current component assembly · GLB", "Aktuelle Bauteilbaugruppe · GLB", locale))?)
        .try_id("remodeling-export.assembly-glb").map_err(|_| failed())?
        .target(semio_plugin::row_target(REMODELING_PLAY_APP_ID, Some(args), present.then_some("exportModel"))?)
        .try_row_action(action).map_err(|(_, _)| failed())?.try_build().map_err(|_| failed())
}

pub fn render(scene: &RemodelingSnapshot, chosen: &RemodelingTransient, operations: &[semio_plugin::ArtifactOperationProgress], locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let results = &scene.results;
    let has_mesh = results.mesh.source != MeshSource::Placeholder;
    let has_cloud = results.dense.as_ref().is_some_and(|cloud| !cloud.positions.is_empty()) || results.sparse.as_ref().is_some_and(|cloud| !cloud.points.is_empty());
    let has_cameras = results.trajectory.as_ref().is_some_and(|trajectory| !trajectory.poses.is_empty()) && results.sparse.as_ref().is_some_and(|cloud| !cloud.points.is_empty());
    let no_mesh = localized("No mesh yet. Run a reconstruction first.", "Noch kein Netz. Zuerst eine Rekonstruktion starten.", locale);
    let no_cloud = localized("No point cloud yet. Run a reconstruction first.", "Noch keine Punktwolke. Zuerst eine Rekonstruktion starten.", locale);
    let no_cameras = localized("No camera positions yet. Run a reconstruction first.", "Noch keine Kamerapositionen. Zuerst eine Rekonstruktion starten.", locale);
    let own = localized("Format default", "Standard des Formats", locale);
    let current = |value: &str, fallback: &str| if value.is_empty() { fallback.to_string() } else { value.to_string() };
    let units: Vec<(&str, String)> = std::iter::once((MESH_FILE_AUTO, own.clone())).chain(MESH_FILE_UNITS.iter().map(|(id, _)| (*id, id.to_string()))).collect();
    let ups: Vec<(&str, String)> = std::iter::once((MESH_FILE_AUTO, own)).chain(MESH_FILE_UPS.iter().map(|(id, _)| (*id, if *id == "y" { localized("Y up", "Y oben", locale) } else { localized("Z up", "Z oben", locale) }))).collect();
    let textures: Vec<(&str, String)> = std::iter::once((MESH_TEXTURE_ORIGINAL, localized("As stored", "Wie gespeichert", locale))).chain(MESH_TEXTURE_EDGES.iter().map(|(id, _)| (*id, format!("{id} px")))).collect();
    let choices = semio_plugin::ui_node_list([
        choice("unit", &localized("Unit", "Einheit", locale), &current(&chosen.export_unit, MESH_FILE_AUTO), &units),
        choice("up", &localized("Up axis", "Hochachse", locale), &current(&chosen.export_up, MESH_FILE_AUTO), &ups),
        choice("texture", &localized("Texture at most", "Textur höchstens", locale), &current(&chosen.export_texture, MESH_TEXTURE_ORIGINAL), &textures),
    ])?;
    let files = semio_plugin::ui_node_list(MESH_FILE_KINDS.iter().map(|kind| {
        let missing = match kind.id {
            "colmap" => (!has_cameras).then_some(no_cameras.as_str()),
            _ if kind.is_cloud() => (!has_cloud).then_some(no_cloud.as_str()),
            _ => (!has_mesh).then_some(no_mesh.as_str()),
        };
        row(kind, chosen, missing, locale)
    }))?;
    let tree = PanelTreeBuilder::new("remodeling-export")?.section("remodeling-export.options", None, true, choices)?.section("remodeling-export.files", None, true, files)?.section("remodeling-export.example", None, true, semio_plugin::ui_node_list([current_assembly(scene, locale), original_example(locale)])?)?;
    let failed = || semio_plugin::PluginAssemblyError::new("ui.export-progress", "the export progress could not be assembled");
    let progress = semio_plugin::app::operation_progress::operation_progress_controls(operations, "s.remodel.remodeling@1/*#editor", locale)?;
    ui::column().grow(true).try_id("remodeling-export.body").map_err(|_| failed())?.try_child(progress).map_err(|_| failed())?.try_child(tree.build()?).map_err(|_| failed())?.try_build().map_err(|_| failed())
}
//#endregion 🔖️Render
