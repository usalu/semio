//! 📤️ Remodeling play app panel — the Export tab: one row per file kind with its own unit and up axis, the other
//! combinations folded below it, and for textured kinds every combination again per smaller texture size. Every row is one
//! export command; nothing about the choice is stored.

use semio_plugin::plugin_app_close_prelude::{HasChildren, HasStackLayout};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::{ui_label, ui_value_map, ui_value_text, REMODELING_PLAY_APP_ID};
use semio_s_artifact_remodel_remodeling_mesh_export::editor::remodeling::mesh_files::{MeshFileKind, MeshFileUnit, MeshFileUp, MESH_FILE_AUTO, MESH_FILE_KINDS, MESH_FILE_UNITS, MESH_FILE_UPS, MESH_TEXTURE_EDGES, MESH_TEXTURE_ORIGINAL};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{MeshSource, RemodelingSnapshot};
use semio_plugin::tree_group;
use semio_plugin::{Buildable, HasBase};
use semio_plugin::BuiltNode;
use semio_ui_locale::{Locale, LocalizedLabel, Terminology};
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::UiAssemblyResult;

//#region 🔖️Constants
pub const REMODELING_PANEL_EXPORT_ID: &str = "remodeling.export";
pub const REMODELING_PLAY_BODY_EXPORT: &str = "remodeling.play.export";
const ACTION: &str = "exportMeshFile";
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

fn coordinates(unit: MeshFileUnit, up: MeshFileUp, locale: Locale) -> String {
    let unit = MESH_FILE_UNITS.iter().find(|(_, value)| *value == unit).map_or("m", |(id, _)| *id);
    let up = match up {
        MeshFileUp::Y => localized("Y up", "Y oben", locale),
        MeshFileUp::Z => localized("Z up", "Z oben", locale),
    };
    format!("{unit}, {up}")
}

/// 📥️ One export row; without its data it is disabled and says why.
fn row(id: &str, label: &str, arguments: [&str; 4], missing: Option<&str>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let mut action = semio_plugin::row_action("download", &localized("Export", "Exportieren", locale), ACTION, semio_plugin::RowActionPlacement::Row)?;
    if let Some(reason) = missing {
        action = action.disabled_because(reason.try_into().map_err(|_| failed())?);
    }
    let [format, unit, up, texture] = arguments;
    let arguments = ui_value_map([("format", ui_value_text(format)?), ("unit", ui_value_text(unit)?), ("up", ui_value_text(up)?), ("texture", ui_value_text(texture)?)])?;
    semio_ui_contract::tree_item(ui_label(label)?)
        .try_id(id)
        .map_err(|_| failed())?
        .target(semio_plugin::row_target(REMODELING_PLAY_APP_ID, Some(arguments), missing.is_none().then_some(ACTION))?)
        .try_row_action(action)
        .map_err(|(_, _)| failed())?
        .try_build()
        .map_err(|_| failed())
}

/// 🔢️ Every unit and up axis the kind can be written with.
fn coordinate_choices(kind: &MeshFileKind) -> impl Iterator<Item = (&'static str, MeshFileUnit, &'static str, MeshFileUp)> + '_ {
    MESH_FILE_UNITS.iter().flat_map(|(unit_id, unit)| MESH_FILE_UPS.iter().map(move |(up_id, up)| (*unit_id, *unit, *up_id, *up))).filter(move |(.., up)| kind.allows(*up))
}

/// 🗃️ The row of one file kind in its own coordinates, then every other unit and up axis, then the smaller textures.
fn kind_rows(kind: &MeshFileKind, missing: Option<&str>, locale: Locale) -> UiAssemblyResult<semio_plugin::UiFixedList<BuiltNode>> {
    let id = format!("remodeling-export.{}", kind.id);
    let own = row(&id, &format!("{} · {}", localized(kind.en, kind.de, locale), coordinates(kind.unit, kind.up, locale)), [kind.id, MESH_FILE_AUTO, MESH_FILE_AUTO, MESH_TEXTURE_ORIGINAL], missing, locale)?;
    let others = coordinate_choices(kind)
        .filter(|(_, unit, _, up)| (*unit, *up) != (kind.unit, kind.up))
        .map(|(unit_id, unit, up_id, up)| row(&format!("{id}.{unit_id}.{up_id}"), &coordinates(unit, up, locale), [kind.id, unit_id, up_id, MESH_TEXTURE_ORIGINAL], missing, locale));
    let others = tree_group(format!("{id}.others"), localized("Other units and up axes", "Andere Einheiten und Hochachsen", locale).as_str(), false, semio_plugin::ui_node_list(others)?)?;
    let smaller = MESH_TEXTURE_EDGES.iter().filter(|_| kind.is_textured()).map(|(size, _)| {
        let rows = coordinate_choices(kind).map(|(unit_id, unit, up_id, up)| row(&format!("{id}.{size}.{unit_id}.{up_id}"), &coordinates(unit, up, locale), [kind.id, unit_id, up_id, size], missing, locale));
        let title = format!("{} {size} px", localized("Texture at most", "Textur höchstens", locale));
        tree_group(format!("{id}.{size}"), title.as_str(), false, semio_plugin::ui_node_list(rows)?)
    });
    semio_plugin::ui_node_list([Ok(own), Ok(others)].into_iter().chain(smaller))
}

pub fn render(scene: &RemodelingSnapshot, operations: &[semio_plugin::ArtifactOperationProgress], locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let results = &scene.results;
    let has_mesh = results.mesh.source != MeshSource::Placeholder;
    let has_cloud = results.dense.as_ref().is_some_and(|cloud| !cloud.positions.is_empty()) || results.sparse.as_ref().is_some_and(|cloud| !cloud.points.is_empty());
    let no_mesh = localized("No mesh yet. Run a reconstruction first.", "Noch kein Netz. Zuerst eine Rekonstruktion starten.", locale);
    let no_cloud = localized("No point cloud yet. Run a reconstruction first.", "Noch keine Punktwolke. Zuerst eine Rekonstruktion starten.", locale);
    let mut tree = PanelTreeBuilder::new("remodeling-export")?;
    for kind in &MESH_FILE_KINDS {
        let missing = match kind.is_cloud() {
            true => (!has_cloud).then_some(no_cloud.as_str()),
            false => (!has_mesh).then_some(no_mesh.as_str()),
        };
        tree = tree.section(&format!("remodeling-export.section.{}", kind.id), None, true, kind_rows(kind, missing, locale)?)?;
    }
    let failed = || semio_plugin::PluginAssemblyError::new("ui.export-progress", "the export progress could not be assembled");
    let progress = semio_plugin::app::operation_progress::operation_progress_controls(operations, "s.remodel.remodeling@1/*#editor", locale)?;
    semio_ui_contract::column().grow(true).try_id("remodeling-export.body").map_err(|_| failed())?.try_child(progress).map_err(|_| failed())?.try_child(tree.build()?).map_err(|_| failed())?.try_build().map_err(|_| failed())
}
//#endregion 🔖️Render
