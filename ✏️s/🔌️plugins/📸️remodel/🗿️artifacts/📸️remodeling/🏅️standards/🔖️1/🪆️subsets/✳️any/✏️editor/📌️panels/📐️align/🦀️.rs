//! 📐️ Remodeling play app panel — the Align and region tab: real size from two points and a distance, ground and origin
//! from picked points or automatically, the same values as numbers for the keyboard, and the box that limits a
//! reconstruction. Every control explains itself and says why it is disabled.

use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::align_edits::{quaternion_euler, region_world, similarity, ALIGN_UNITS};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::{remodeling_action, ui_label, ui_value_map, ui_value_text, REMODELING_PLAY_APP_ID};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{MeshSource, RemodelingSnapshot};
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::transient::RemodelingTransient;
use semio_plugin::plugin_app_close_prelude::{Buildable, HasBase, HasChildren, InputKind};
use semio_plugin::tree_group;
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
pub const REMODELING_PANEL_ALIGN_ID: &str = "remodeling.align";
pub const REMODELING_PLAY_BODY_ALIGN: &str = "remodeling.play.align";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(REMODELING_PANEL_ALIGN_ID.into()), label: LocalizedLabel::native("Align and region", "Ausrichten und Bereich"), group: PanelGroup::Details, body_key: Some(REMODELING_PLAY_BODY_ALIGN.into()), children: Vec::new() }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🔢️ One typed value: its field, English and German name.
type Field = (&'static str, &'static str, &'static str);

const PLACEMENT_FIELDS: [Field; 7] = [("scale", "Scale factor", "Maßstabsfaktor"), ("x", "Position X (m)", "Lage X (m)"), ("y", "Position Y (m)", "Lage Y (m)"), ("z", "Position Z (m)", "Lage Z (m)"), ("rx", "Rotation X (°)", "Drehung X (°)"), ("ry", "Rotation Y (°)", "Drehung Y (°)"), ("rz", "Rotation Z (°)", "Drehung Z (°)")];
const REGION_FIELDS: [Field; 9] = [("cx", "Centre X (m)", "Mitte X (m)"), ("cy", "Centre Y (m)", "Mitte Y (m)"), ("cz", "Centre Z (m)", "Mitte Z (m)"), ("wx", "Width (m)", "Breite (m)"), ("wy", "Depth (m)", "Tiefe (m)"), ("wz", "Height (m)", "Höhe (m)"), ("rx", "Box rotation X (°)", "Quaderdrehung X (°)"), ("ry", "Box rotation Y (°)", "Quaderdrehung Y (°)"), ("rz", "Box rotation Z (°)", "Quaderdrehung Z (°)")];

fn localized(en: &str, de: &str, locale: Locale) -> String {
    LocalizedLabel::native(en, de).resolve(Terminology::Native, locale).to_string()
}

fn failed() -> semio_plugin::PluginAssemblyError {
    semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "the align panel exceeded a fixed UI capacity")
}

fn text(value: &str) -> UiAssemblyResult<semio_plugin::UiText> {
    semio_plugin::UiText::try_from_str(value).ok_or_else(failed)
}

/// 🔢️ A number as the inputs show it.
fn shown(value: f64) -> String {
    let rounded = (value * 10_000.0).round() / 10_000.0;
    format!("{}", if rounded == 0.0 { 0.0 } else { rounded })
}

/// 🔘️ One button row; without its requirement it is disabled and says why.
fn button(id: &str, label: &str, help: &str, verb: &str, press: &str, arguments: Option<semio_plugin::UiValue>, blocked: Option<&str>) -> UiAssemblyResult<BuiltNode> {
    let mut action = semio_plugin::row_action("crosshair", press, verb, semio_plugin::RowActionPlacement::Row)?;
    if let Some(reason) = blocked {
        action = action.disabled_because(reason.try_into().map_err(|_| failed())?);
    }
    ui::tree_item(ui_label(label)?)
        .description(semio_plugin::UiText::clipped(blocked.unwrap_or(help)))
        .try_id(id)
        .map_err(|_| failed())?
        .target(semio_plugin::row_target(REMODELING_PLAY_APP_ID, arguments, blocked.is_none().then_some(verb))?)
        .try_row_action(action)
        .map_err(|(_, _)| failed())?
        .try_build()
        .map_err(|_| failed())
}

fn arguments(field: Option<&str>) -> UiAssemblyResult<semio_plugin::UiValue> {
    let mut args = semio_plugin::UiMapBuilder::try_new().ok_or_else(failed)?;
    if let Some(field) = field {
        args.push("field".into(), ui_value_text(field)?).map_err(|_| failed())?;
    }
    Ok(semio_plugin::UiValue::Map(args.finish()))
}

fn row(id: &str, label: &str, help: &str, mut control: BuiltNode) -> UiAssemblyResult<BuiltNode> {
    let help = semio_plugin::UiText::clipped(help);
    control.accessibility.label = Some(ui_label(label)?);
    control.accessibility.description = Some(ui::Label(help.clone()));
    ui::tree_item(ui_label(label)?).description(help).try_id(id).map_err(|_| failed())?.try_child(control).map_err(|_| failed())?.try_build().map_err(|_| failed())
}

/// ⌨️ One numeric input row that dispatches `verb` with its field and the typed value.
fn input(id: &str, label: &str, help: &str, verb: &str, field: Option<&str>, value: &str, blocked: Option<&str>) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = remodeling_action(verb, Some(arguments(field)?))?;
    let control = ui::input(InputKind::Number).value(text(value)?).disabled(blocked.is_some()).try_id(format!("{id}.control")).map_err(|_| failed())?.try_on_with(Trigger::Change, action, args.ok_or_else(failed)?).map_err(|_| failed())?.try_build().map_err(|_| failed())?;
    row(id, label, blocked.unwrap_or(help), control)
}

/// 📏️ The unit of the typed distance.
fn unit_row(current: &str, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = remodeling_action("alignUnit", Some(arguments(None)?))?;
    let mut select = ui::select(text(current)?).try_id("remodeling-align.unit.control").map_err(|_| failed())?;
    for (unit, _) in ALIGN_UNITS {
        select = select.try_item(text(unit)?, ui_label(unit)?).map_err(|_| failed())?;
    }
    let control = select.try_on_with(Trigger::Change, action, args.ok_or_else(failed)?).map_err(|_| failed())?.try_build().map_err(|_| failed())?;
    row("remodeling-align.unit", &localized("Distance unit", "Abstandseinheit", locale), &localized("Unit of the distance you type.", "Einheit des eingegebenen Abstands.", locale), control)
}

/// 👆️ The button that starts, or cancels, one picking tool.
fn tool_row(tool: &str, label: &str, help: &str, cursor: &RemodelingTransient, blocked: Option<&str>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let active = cursor.align_tool.as_deref() == Some(tool);
    let press = if active { localized("Cancel", "Abbrechen", locale) } else { localized("Pick", "Wählen", locale) };
    let help = match active {
        true => format!("{} {}", localized("Active.", "Aktiv.", locale), help),
        false => help.to_string(),
    };
    button(&format!("remodeling-align.tool.{tool}"), label, &help, "alignTool", &press, Some(ui_value_map([("tool", ui_value_text(tool)?)])?), blocked)
}

fn group(id: &str, title: &str, rows: Vec<BuiltNode>) -> UiAssemblyResult<BuiltNode> {
    tree_group(format!("remodeling-align.{id}"), title, true, semio_plugin::ui_node_list(rows.into_iter().map(Ok))?)
}

/// 🪟️ Scale, ground and origin, the same as numbers, and the region.
pub fn render(scene: &RemodelingSnapshot, cursor: &RemodelingTransient, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let results = &scene.results;
    let has_mesh = results.mesh.source != MeshSource::Placeholder;
    let has_sparse = results.sparse.as_ref().is_some_and(|cloud| !cloud.points.is_empty());
    let has_cloud = has_sparse || results.dense.as_ref().is_some_and(|cloud| !cloud.positions.is_empty());
    let say = |en: &str, de: &str| localized(en, de, locale);
    let no_mesh = say("Points are picked on the mesh. Reconstruct or import a mesh first.", "Punkte werden auf dem Netz gewählt. Zuerst ein Netz rekonstruieren oder importieren.");
    let mesh_missing = (!has_mesh).then_some(no_mesh.as_str());
    let no_cloud = say("Needs a point cloud: run a reconstruction first.", "Braucht eine Punktwolke: zuerst eine Rekonstruktion starten.");
    let no_shape = say("Needs a mesh or a point cloud: reconstruct or import a model first.", "Braucht ein Netz oder eine Punktwolke: zuerst ein Modell rekonstruieren oder importieren.");
    let unit = cursor.align_unit.as_deref().unwrap_or("m");
    let measured = cursor.align_tool.as_deref() == Some("scale") && cursor.align_points.len() >= 6;
    let unpicked = say("Pick the two points first.", "Zuerst die zwei Punkte wählen.");
    let scale = vec![
        tool_row("scale", &say("Set scale from two points", "Maßstab aus zwei Punkten"), &say("Click two points in the Model view whose real distance you know, then type it.", "In der Modellansicht zwei Punkte mit bekanntem Abstand anklicken und ihn eingeben."), cursor, mesh_missing, locale)?,
        unit_row(unit, locale)?,
        input("remodeling-align.distance", &format!("{} ({unit})", say("Real distance", "Wirklicher Abstand")), &say("The measured distance between the two picked points.", "Der gemessene Abstand der zwei gewählten Punkte."), "alignScale", None, "", (!measured).then_some(unpicked.as_str()))?,
    ];
    let placed = !scene.placement.is_default();
    let unplaced = say("Nothing was changed yet.", "Noch nichts geändert.");
    let ground = vec![
        button("remodeling-align.ground.auto", &say("Detect ground", "Boden erkennen"), &say("Finds the largest plane below the cameras and makes it the floor.", "Findet die größte Ebene unter den Kameras und macht sie zum Boden."), "alignGround", &say("Detect", "Erkennen"), None, (!has_cloud).then_some(no_cloud.as_str()))?,
        tool_row("ground", &say("Set ground from three points", "Boden aus drei Punkten"), &say("Click three points on the floor.", "Drei Punkte auf dem Boden anklicken."), cursor, mesh_missing, locale)?,
        tool_row("origin", &say("Set origin from a point", "Ursprung aus einem Punkt"), &say("Click the point that becomes zero.", "Den Punkt anklicken, der zum Nullpunkt wird."), cursor, mesh_missing, locale)?,
        button("remodeling-align.reset", &say("Reset scale and position", "Maßstab und Lage zurücksetzen"), &say("Back to where the reconstruction put the model.", "Zurück zur Lage der Rekonstruktion."), "resetPlacement", &say("Reset", "Zurücksetzen"), None, (!placed).then_some(unplaced.as_str()))?,
    ];
    let frame = similarity(&scene.placement);
    let angles = quaternion_euler(frame.rotation);
    let values = [frame.scale, frame.translation[0], frame.translation[1], frame.translation[2], angles[0], angles[1], angles[2]];
    let numbers = PLACEMENT_FIELDS
        .iter()
        .zip(values)
        .map(|((field, en, de), value)| input(&format!("remodeling-align.placement.{field}"), &say(en, de), &say("Type a value; one undo step each.", "Wert eingeben; je ein Rückgängig-Schritt."), "setPlacement", Some(field), &shown(value), None))
        .collect::<UiAssemblyResult<Vec<_>>>()?;
    let no_region = say("There is no region yet. Propose one or type its values.", "Noch kein Arbeitsbereich. Vorschlagen lassen oder Werte eingeben.");
    let region_missing = scene.region.is_none().then_some(no_region.as_str());
    let crop_blocked = region_missing.or(mesh_missing);
    let crop = ui_value_map([("field", ui_value_text("operation")?), ("value", ui_value_text("crop")?)])?;
    let mut region = vec![
        button("remodeling-align.region.propose", &say("Propose region", "Arbeitsbereich vorschlagen"), &say("Fits a box around the object so that the next reconstruction works only inside it.", "Legt einen Quader um das Objekt, damit die nächste Rekonstruktion nur darin arbeitet."), "proposeRegion", &say("Propose", "Vorschlagen"), None, (!has_sparse && !has_mesh).then_some(no_shape.as_str()))?,
        tool_row("region", &say("Edit the box in the view", "Quader in der Ansicht bearbeiten"), &say("Shows handles to move, turn and resize the box.", "Zeigt Griffe zum Verschieben, Drehen und Skalieren."), cursor, region_missing, locale)?,
        button("remodeling-align.region.crop", &say("Choose cropping", "Zuschneiden wählen"), &say("Sets the Mesh editing tool to crop mesh and point clouds to this box; start it there to apply, one undo restores.", "Stellt die Netzbearbeitung auf Zuschneiden von Netz und Punktwolken ein; dort starten, ein Rückgängig stellt wieder her."), "setMeshEdit", &say("Choose", "Wählen"), Some(crop), crop_blocked)?,
        button("remodeling-align.region.clear", &say("Remove region", "Arbeitsbereich entfernen"), &say("The whole scene is used again.", "Wieder die ganze Szene verwenden."), "clearRegion", &say("Remove", "Entfernen"), None, region_missing)?,
    ];
    if let Some(stored) = &scene.region {
        let (center, rotation, size) = region_world(&scene.placement, stored);
        let angles = quaternion_euler(rotation);
        let values = [center[0], center[1], center[2], size[0], size[1], size[2], angles[0], angles[1], angles[2]];
        for ((field, en, de), value) in REGION_FIELDS.iter().zip(values) {
            region.push(input(&format!("remodeling-align.region.{field}"), &say(en, de), &say("World value of the box.", "Weltwert des Quaders."), "setRegion", Some(field), &shown(value), None)?);
        }
    }
    let groups = vec![
        group("scale", &say("Real size", "Wahre Größe"), scale),
        group("ground", &say("Ground and origin", "Boden und Ursprung"), ground),
        group("numbers", &say("Position by numbers", "Lage in Zahlen"), numbers),
        group("region", &say("Region", "Arbeitsbereich"), region),
    ];
    PanelTreeBuilder::new("remodeling-align")?.section("remodeling-align.sections", None, true, semio_plugin::ui_node_list(groups.into_iter())?)?.build()
}
//#endregion 🔖️Render
