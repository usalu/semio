//! ✂️ Remodeling play app panel — the Mesh tab: the operation of the mesh-editing tool and the values it reads, each with
//! its explanation; without a finished mesh every control is disabled and says why. The run itself (start, progress, abort,
//! finalize) is the Run tab's, once the tool is chosen in Model mode.

use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::{remodeling_action, ui_label, ui_value_text};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{remodeling_mesh_content_handle_parts, RemodelingSnapshot};
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::model::windows::model::config::{RemodelingMeshEditSettings, REMODELING_MESH_EDIT_DELETE_FACES};
use semio_plugin::plugin_app_close_prelude::{Buildable, HasBase, HasChildren, InputKind};
use semio_plugin::Trigger;
use semio_ui_locale::{Locale, Terminology};
use semio_ui_contract as ui;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::UiAssemblyResult;

//#region 🔖️Constants
pub const REMODELING_PANEL_MESH_ID: &str = "remodeling.mesh";
pub const REMODELING_PLAY_BODY_MESH: &str = "remodeling.play.mesh";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(REMODELING_PANEL_MESH_ID.into()), label: LocalizedLabel::native("Mesh", "Netz"), group: PanelGroup::Details, body_key: Some(REMODELING_PLAY_BODY_MESH.into()), children: Vec::new() }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🔢️ One numeric setting of one operation.
struct MeshField {
    id: &'static str,
    operation: &'static str,
    en: &'static str,
    de: &'static str,
    help_en: &'static str,
    help_de: &'static str,
    min: f64,
    max: f64,
    step: f64,
    value: fn(&RemodelingMeshEditSettings) -> f64,
}

const OPERATIONS: [(&str, &str, &str, &str, &str); 7] = [
    ("simplify", "Simplify", "Vereinfachen", "Reduces the triangle count while keeping the shape, the seams and the texture.", "Verringert die Dreieckszahl und behält Form, Nähte und Textur."),
    ("smooth", "Smooth", "Glätten", "Removes surface noise without shrinking the object.", "Entfernt Oberflächenrauschen, ohne das Objekt zu schrumpfen."),
    ("fillHoles", "Fill holes", "Löcher schließen", "Closes openings of the surface; new faces are grey.", "Schließt Öffnungen der Oberfläche; neue Flächen sind grau."),
    ("removeSmall", "Remove small parts", "Kleine Teile entfernen", "Drops loose pieces with few triangles.", "Entfernt lose Stücke mit wenigen Dreiecken."),
    ("keepLargest", "Keep largest part", "Größtes Teil behalten", "Keeps only the biggest connected piece.", "Behält nur das größte zusammenhängende Stück."),
    ("flipNormals", "Flip normals", "Normalen umkehren", "Turns the surface inside out, for a mesh that looks dark or inverted.", "Stülpt die Oberfläche um, für ein dunkel oder invertiert wirkendes Netz."),
    ("crop", "Crop to region", "Auf den Arbeitsbereich zuschneiden", "Removes the triangles and cloud points outside the region set in the Align and region tab.", "Entfernt die Dreiecke und Wolkenpunkte außerhalb des Arbeitsbereichs aus dem Reiter Ausrichten und Bereich."),
];

const FIELDS: [MeshField; 6] = [
    MeshField { id: "targetTriangles", operation: "simplify", en: "Target triangles", de: "Ziel-Dreiecke", help_en: "Triangles to reduce to; fewer is smaller and coarser.", help_de: "Zielanzahl der Dreiecke; weniger ist kleiner und gröber.", min: 4.0, max: 1_048_576.0, step: 1_000.0, value: |settings| f64::from(settings.target_triangles) },
    MeshField { id: "iterations", operation: "smooth", en: "Iterations", de: "Durchläufe", help_en: "Smoothing passes; more is smoother and slower.", help_de: "Glättungsdurchläufe; mehr ist glatter und langsamer.", min: 1.0, max: 100.0, step: 1.0, value: |settings| f64::from(settings.iterations) },
    MeshField { id: "lambda", operation: "smooth", en: "Smoothing strength", de: "Glättungsstärke", help_en: "How far a vertex moves towards its neighbours in the shrinking pass.", help_de: "Wie weit ein Eckpunkt im schrumpfenden Durchlauf zu seinen Nachbarn rückt.", min: 0.05, max: 0.9, step: 0.05, value: |settings| settings.lambda },
    MeshField { id: "mu", operation: "smooth", en: "Volume compensation", de: "Volumenausgleich", help_en: "Negative counter-step that keeps the volume; keep it slightly beyond the strength.", help_de: "Negativer Gegenschritt, der das Volumen erhält; etwas größer als die Stärke wählen.", min: -0.95, max: -0.05, step: 0.01, value: |settings| settings.mu },
    MeshField { id: "maxRimVertices", operation: "fillHoles", en: "Largest opening", de: "Größte Öffnung", help_en: "Openings with more rim vertices stay open.", help_de: "Öffnungen mit mehr Randpunkten bleiben offen.", min: 3.0, max: 10_000.0, step: 1.0, value: |settings| f64::from(settings.max_rim_vertices) },
    MeshField { id: "minTriangles", operation: "removeSmall", en: "Smallest part", de: "Kleinstes Teil", help_en: "Parts with fewer triangles are removed.", help_de: "Teile mit weniger Dreiecken werden entfernt.", min: 1.0, max: 1_048_576.0, step: 10.0, value: |settings| f64::from(settings.min_triangles) },
];

fn localized(en: &str, de: &str, locale: Locale) -> String {
    LocalizedLabel::native(en, de).resolve(Terminology::Native, locale).to_string()
}

fn failed() -> semio_plugin::PluginAssemblyError {
    semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "the mesh panel exceeded a fixed UI capacity")
}

fn text(value: &str) -> UiAssemblyResult<semio_plugin::UiText> {
    semio_plugin::UiText::try_from_str(value).ok_or_else(failed)
}

fn edit_args(field: &str) -> UiAssemblyResult<(semio_plugin::ActionId, semio_plugin::UiValue)> {
    let mut args = semio_plugin::UiMapBuilder::try_new().ok_or_else(failed)?;
    args.push("field".into(), ui_value_text(field)?).map_err(|_| failed())?;
    let (action, args) = remodeling_action("setMeshEdit", Some(semio_plugin::UiValue::Map(args.finish())))?;
    Ok((action, args.ok_or_else(failed)?))
}

fn row(id: &str, label: &str, help: &str, mut control: BuiltNode) -> UiAssemblyResult<BuiltNode> {
    let help = semio_plugin::UiText::clipped(help);
    control.accessibility.label = Some(ui_label(label)?);
    control.accessibility.description = Some(semio_ui_contract::Label(help.clone()));
    let explained = ui::text(ui_label(help.as_str())?).try_id(format!("{id}.help")).map_err(|_| failed())?.try_build().map_err(|_| failed())?;
    ui::tree_item(ui_label(label)?).description(help).try_id(id).map_err(|_| failed())?.try_child(control).map_err(|_| failed())?.try_child(explained).map_err(|_| failed())?.try_build().map_err(|_| failed())
}

/// 🎛️ The operation choice; a stored mesh is required.
fn operation_row(settings: &RemodelingMeshEditSettings, blocked: Option<&str>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let label = localized("Operation", "Vorgang", locale);
    let chosen = OPERATIONS.iter().find(|operation| operation.0 == settings.operation);
    let help = blocked.map(str::to_string).unwrap_or_else(|| chosen.map(|operation| localized(operation.3, operation.4, locale)).unwrap_or_default());
    let (action, args) = edit_args("operation")?;
    let mut select = ui::select(text(&settings.operation)?).disabled(blocked.is_some()).try_id("remodeling-mesh.operation.control").map_err(|_| failed())?;
    for operation in OPERATIONS {
        select = select.try_item(text(operation.0)?, ui_label(&localized(operation.1, operation.2, locale))?).map_err(|_| failed())?;
    }
    if settings.operation == REMODELING_MESH_EDIT_DELETE_FACES {
        select = select.try_item(text(REMODELING_MESH_EDIT_DELETE_FACES)?, ui_label(&localized("Delete selected faces", "Ausgewählte Flächen löschen", locale))?).map_err(|_| failed())?;
    }
    let control = select.try_on_with(Trigger::Change, action, args).map_err(|_| failed())?.try_build().map_err(|_| failed())?;
    row("remodeling-mesh.operation", &label, &help, control)
}

/// 🔢️ One numeric setting of the chosen operation.
fn field_row(settings: &RemodelingMeshEditSettings, field: &MeshField, blocked: Option<&str>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let label = localized(field.en, field.de, locale);
    let help = blocked.map(str::to_string).unwrap_or_else(|| localized(field.help_en, field.help_de, locale));
    let (action, args) = edit_args(field.id)?;
    let value = ((field.value)(settings) * 1_000.0).round() / 1_000.0;
    let control = ui::input(InputKind::Number).value(text(&value.to_string())?).min(field.min).max(field.max).step(field.step).disabled(blocked.is_some()).try_id(format!("remodeling-mesh.{}.control", field.id)).map_err(|_| failed())?.try_on_with(Trigger::Change, action, args).map_err(|_| failed())?.try_build().map_err(|_| failed())?;
    row(&format!("remodeling-mesh.{}", field.id), &label, &help, control)
}

/// 🪟️ The operation and the settings it reads.
pub fn render(scene: &RemodelingSnapshot, settings: &RemodelingMeshEditSettings, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let reason = localized("Needs a mesh: run a reconstruction or import one first.", "Braucht ein Netz: zuerst rekonstruieren oder eines importieren.", locale);
    let blocked = remodeling_mesh_content_handle_parts(&scene.results.mesh.mesh).is_none().then_some(reason.as_str());
    let unbounded = localized("Needs a region: press Propose in the Align and region tab, then shrink the box.", "Braucht einen Arbeitsbereich: im Reiter Ausrichten und Bereich auf Vorschlagen drücken und den Quader verkleinern.", locale);
    let chosen = blocked.or((settings.operation == "crop" && scene.region.is_none()).then_some(unbounded.as_str()));
    let mut rows = vec![operation_row(settings, blocked, locale)?];
    if let Some(reason) = chosen.filter(|_| blocked.is_none()) {
        rows.push(ui::text(ui_label(reason)?).try_id("remodeling-mesh.blocked").map_err(|_| failed())?.try_build().map_err(|_| failed())?);
    }
    for field in FIELDS.iter().filter(|field| field.operation == settings.operation) {
        rows.push(field_row(settings, field, blocked, locale)?);
    }
    PanelTreeBuilder::new("remodeling-mesh")?.section("remodeling-mesh.settings", None, true, semio_plugin::ui_node_list(rows.into_iter().map(Ok))?)?.build()
}
//#endregion 🔖️Render
