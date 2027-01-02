//! 📋️ Manifest of the shooting editor: the app manifest stitch of `create_shooting_app`. See [`super`].

use super::*;
use crate::editor::shooting::ui_helpers_and_io::{paper_name, sheet_ids, standard_view_args};

//#region 🔖️Offered
/// 🙈️ Verbs that need arguments no one types, or that only a surface can supply: dispatchable, never offered by hand.
const UNOFFERED_VERBS: [&str; 35] = [
    "importSnapshotJson", "setActiveExample", "setActiveShot", "setActiveAsset", "setCamera", "setShotCamera", "loadSavedCamera",
    "setSunAzimuth", "setSunElevation", "setSunIntensity", "setAmbientIntensity", "setMaterialRoughness", "setShadowEnabled", "setShadowOpacity", "setShadowSoftness", "toggleSun",
    "setActiveShotLabel", "setActiveShotFormat", "setActiveShotShape", "patchShots", "patchAssets", "addAsset", "importAsset", "replaceAsset",
    "translateSelection", "rotateSelection", "scaleSelection", "toggleShotSelection", "setShotSelection", "copyShotStyle",
    "worldPointerDown", "worldPointerMove", "registerSourceLayers", "dropShots",
    semio_framework::SET_SELECTION_MODE_ACTION_ID, semio_framework::SET_INTERACTION_GRANULARITY_ACTION_ID, semio_framework::INTERACTION_HOVER_ACTION_ID,
];

/// 🎨️ Icon and menu section of every offered verb of the app.
const OFFERED_VERBS: [(&str, &str, &str); 23] = [
    ("setStandardView", "projection-orthographic", "camera"),
    ("setShotView", "projection-isometric", "camera"),
    ("useCurrentView", "camera", "camera"),
    ("viewThroughShot", "focus", "camera"),
    ("saveCamera", "save", "camera"),
    ("setCenterModel", "crosshair", "camera"),
    ("addShot", "image-plus", "shots"),
    ("duplicateShots", "layers", "shots"),
    ("moveShots", "arrow-up", "shots"),
    ("deleteShots", "trash-2", "shots"),
    ("deleteAsset", "trash", "models"),
    ("applyShotStyle", "palette", "style"),
    ("setShotSection", "scissors", "section"),
    ("clearShotSection", "eraser", "section"),
    ("duplicateSelection", "copy", "selection"),
    ("removeSelection", "x", "selection"),
    ("resetSnapshot", "rotate-ccw", "artifact"),
    ("importAssetRequest", "upload", "transfer"),
    ("openBrepPicker", "box", "transfer"),
    ("replaceAssetRequest", "refresh-cw", "transfer"),
    ("saveDownload", "file-json", "transfer"),
    ("exportActiveShot", "download", "transfer"),
    ("exportAllShots", "archive", "transfer"),
];

/// 📋️ Icon and menu section of the offered transfer verbs that write or copy a drawing in one more form.
const OFFERED_DRAWING_TRANSFERS: [(&str, &str); 5] = [("exportActiveShotPdf", "file-text"), ("exportAllShotsPdf", "document-report"), ("exportActiveShotDxf", "drafting-compass"), ("exportAllShotsDxf", "ruler"), ("copyActiveShot", "clipboard")];

/// 🧹️ Takes the unoffered verbs out of the menus, the palette and the Actions pane and gives every offered one its icon and section.
fn offer_verbs(mut definition: semio_plugin::AppDefinition) -> semio_plugin::AppDefinition {
    let offered = |id: &str| OFFERED_VERBS.into_iter().find(|(verb, _, _)| *verb == id).map(|(_, icon, category)| (icon, category)).or_else(|| OFFERED_DRAWING_TRANSFERS.into_iter().find(|(verb, _)| *verb == id).map(|(_, icon)| (icon, "transfer")));
    for action in &mut definition.actions {
        action.in_palette &= !UNOFFERED_VERBS.contains(&action.id.as_str());
        if let Some((icon, category)) = offered(&action.id) {
            action.icon_id = icon.into();
            action.category = Some(category.into());
        }
    }
    for command in &mut definition.commands {
        command.in_palette &= !UNOFFERED_VERBS.contains(&command.id.as_str());
        if let Some((icon, category)) = offered(&command.id) {
            command.icon_id = icon.into();
            command.category = category.into();
        }
    }
    definition
}
//#endregion 🔖️Offered

//#region 🔖️Manifest
/// 🫙️ Tells the browser host to keep a model above the inline size beside the document.
fn model_reference_arg() -> ActionArgDef {
    let mut arg = ActionArgDef::with_schema("fileReferenceAbove", LocalizedLabel::native("Model kept beside the document above", "Modell ab dieser Größe neben dem Dokument"), semio_framework::ArgSchema::number(None, Some(f64::from(crate::editor::shooting::commands::asset::SHOOTING_ASSET_INLINE_BYTES)), None, true));
    arg.presentation = Some(semio_framework::ArgPresentation::Hidden);
    arg
}

/// 🧊️ Tells the browser host to hand a model file over as GLB.
fn model_as_glb_arg() -> ActionArgDef {
    let mut arg = ActionArgDef::toggle("fileModelAsGlb", LocalizedLabel::native("Model files as GLB", "Modelldateien als GLB"));
    arg.presentation = Some(semio_framework::ArgPresentation::Hidden);
    arg
}

/// 🧱️ The manifest stitch: one call per taxonomy node, each sourced from that node's own `definition()`.
/// Only the leaf action/keybinding declarations (which have no dedicated `_def` passthrough) are written
/// out inline.
pub fn create_shooting_app() -> semio_plugin::AppDefinition {
    offer_verbs(Editor::builder(crate::SHOOTING_DIALECT)
            .document(["semio", "shooting"])
            .artifact_kind(crate::artifact_kind())
            .artifact_kind(semio_plugin::ArtifactKindSpec {
                id: "2d.image".into(),
                label: LocalizedLabel::native("2D Image", "2D-Bild"),
                source_format: "2d.image".into(),
                component_kind: "image".into(),
                dimension: "2d".into(),
                media_capability: OsMediaCapability::MeshOnly,
                media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Raster },
                schema: "2d.image".into(),
                export_formats: vec![],
                import_formats: vec![],
                    export_stdio_kinds: vec!["stdio.png".into()],
        import_stdio_kinds: vec!["stdio.png".into()],
    })
            .media_output(shooting_photos_out_port())
            .icon_id("camera")
            .mode_def(edit::definition())
            .default_mode_id(edit::SHOOTING_PLAY_MODE_EDIT)
            .window_kind_def(scene_window::definition())
            .window_kind_def(icon_window::definition())
            .default_layout(edit::layout())
            .panel_tab_def(document_panel::definition())
            .panel_tab_def(catalogue_panel::definition())
            .panel_tab_def(inspection_panel::definition())
            .command(semio_plugin::CommandDefinition { in_palette: false, ..semio_plugin::CommandDefinition::bounded_catalog("importSnapshotJson", LocalizedLabel::native("Load Document from JSON", "Dokument aus JSON laden"), "document", ActionKind::Mutation) })
            .command(semio_plugin::CommandDefinition::new("setActiveExample", LocalizedLabel::native("Set Active Example", "Aktives Beispiel festlegen"), "document", "panel-left", ActionKind::Mutation))
            .action_destructive("setActiveExample")
            .mutation_command("setActiveShot", LocalizedLabel::native("Set Active Shot", "Aktive Aufnahme festlegen"), "document")
            .mutation_command("setActiveAsset", LocalizedLabel::native("Set Active Asset", "Aktives Objekt festlegen"), "document")
            .action_with(ActionDefinition::new("setCamera", LocalizedLabel::native("Set Camera", "Kamera festlegen"), ActionKind::View, "camera"))
            .mutation_command("setShotCamera", LocalizedLabel::native("Set Shot Camera", "Aufnahmekamera festlegen"), "document")
            .mutation("saveCamera", LocalizedLabel::native("Save Camera", "Kamera speichern"))
            .view_action("loadSavedCamera", LocalizedLabel::native("Load Saved Camera", "Gespeicherte Kamera laden"))
            .command(semio_plugin::CommandDefinition::new("setSunAzimuth", LocalizedLabel::native("Set Sun Azimuth", "Sonnenazimut festlegen"), "settings", "sun", ActionKind::Mutation))
            .command(semio_plugin::CommandDefinition::new("setSunElevation", LocalizedLabel::native("Set Sun Elevation", "Sonnenhöhe festlegen"), "settings", "sun", ActionKind::Mutation))
            .command(semio_plugin::CommandDefinition::new("setSunIntensity", LocalizedLabel::native("Set Sun Intensity", "Sonnenintensität festlegen"), "settings", "sun", ActionKind::Mutation))
            .mutation_command("setAmbientIntensity", LocalizedLabel::native("Set Ambient Intensity", "Umgebungslichtintensität festlegen"), "settings")
            .mutation_command("setMaterialRoughness", LocalizedLabel::native("Set Material Roughness", "Materialrauheit festlegen"), "settings")
            .mutation_command("setShadowEnabled", LocalizedLabel::native("Toggle Shadows", "Schatten umschalten"), "settings")
            .mutation_command("setShadowSoftness", LocalizedLabel::native("Set Shadow Softness", "Schattenweichheit festlegen"), "settings")
            .mutation_command("setShadowOpacity", LocalizedLabel::native("Set Shadow Opacity", "Schattendeckkraft festlegen"), "settings")
            .command(semio_plugin::CommandDefinition::new("toggleSun", LocalizedLabel::native("Toggle Sun", "Sonne umschalten"), "settings", "sun", ActionKind::Mutation))
            .mutation_command("setActiveShotLabel", LocalizedLabel::native("Set Active Shot Label", "Bezeichnung der aktiven Aufnahme festlegen"), "document")
            .mutation_command("setActiveShotFormat", LocalizedLabel::native("Set Active Shot Format", "Format der aktiven Aufnahme festlegen"), "document")
            .mutation_command("setActiveShotShape", LocalizedLabel::native("Set Active Shot Shape", "Form der aktiven Aufnahme festlegen"), "document")
            .mutation_command("patchShots", LocalizedLabel::native("Change Shots", "Aufnahmen ändern"), "document")
            .mutation_command("patchAssets", LocalizedLabel::native("Change Assets", "Objekte ändern"), "document")
            .mutation_command("addShot", LocalizedLabel::native("Add Shot", "Aufnahme hinzufügen"), "document")
            .shell_command("addAsset", LocalizedLabel::native("Add Asset…", "Objekt hinzufügen …"), "transfer")
            .mutation_command("importAsset", LocalizedLabel::native("Import Asset", "Objekt importieren"), "document")
            .mutation_command("setShotView", LocalizedLabel::native("Set Shot View", "Aufnahmeansicht festlegen"), "document")
            .mutation_command("useCurrentView", LocalizedLabel::native("Use Current View", "Aktuelle Ansicht übernehmen"), "document")
            .mutation_command("replaceAsset", LocalizedLabel::native("Replace Asset Model", "Objektmodell ersetzen"), "document")
            .mutation_command("deleteAsset", LocalizedLabel::native("Delete Asset", "Objekt löschen"), "document")
            .mutation_command("duplicateShots", LocalizedLabel::native("Duplicate Shots", "Aufnahmen duplizieren"), "document")
            .mutation_command("deleteShots", LocalizedLabel::native("Delete Shots", "Aufnahmen löschen"), "document")
            .mutation_command("moveShots", LocalizedLabel::native("Move Shots", "Aufnahmen verschieben"), "document")
            .view_action("toggleShotSelection", LocalizedLabel::native("Toggle Shot Selection", "Aufnahmeauswahl umschalten"))
            .mutation_command("applyShotStyle", LocalizedLabel::native("Apply Drawing Style", "Zeichenstil anwenden"), "document")
            .mutation_command("copyShotStyle", LocalizedLabel::native("Copy Drawing Style", "Zeichenstil übertragen"), "document")
            .mutation_command("setShotSection", LocalizedLabel::native("Set Section Cut", "Schnitt festlegen"), "document")
            .mutation_command("clearShotSection", LocalizedLabel::native("Clear Section Cut", "Schnitt entfernen"), "document")
            .mutation_command("resetSnapshot", LocalizedLabel::native("Reset Document", "Dokument zurücksetzen"), "document")
            .mutation_command("translateSelection", LocalizedLabel::native("Translate Selection", "Auswahl verschieben"), "document")
            .mutation_command("rotateSelection", LocalizedLabel::native("Rotate Selection", "Auswahl drehen"), "document")
            .mutation_command("scaleSelection", LocalizedLabel::native("Scale Selection", "Auswahl skalieren"), "document")
            .view_action("setStandardView", LocalizedLabel::native("Set Standard View", "Standardansicht festlegen"))
            .view_action("viewThroughShot", LocalizedLabel::native("View Through Shot", "Durch Aufnahme blicken"))
            .view_action("setShotSelection", LocalizedLabel::native("Set Shot Selection", "Aufnahmeauswahl festlegen"))
            .view_action("setCenterModel", LocalizedLabel::native("Center Model", "Modell zentrieren"))
            .action_with(ActionDefinition::new("worldPointerDown", LocalizedLabel::native("World Pointer Down", "Welt-Zeiger gedrückt"), ActionKind::View, "mouse-pointer"))
            .action_audience("worldPointerDown", semio_plugin::CapabilityAudience::Input)
            .view_action("worldPointerMove", LocalizedLabel::native("World Pointer Move", "Welt-Zeiger bewegt"))
            .action_audience("worldPointerMove", semio_plugin::CapabilityAudience::Input)
            .view_action("registerSourceLayers", LocalizedLabel::native("Register Source Layers", "Quellebenen registrieren"))
            .action_audience("registerSourceLayers", semio_plugin::CapabilityAudience::Input)
            .interaction(InteractionDefinition {
                id: SHOOTING_INTERACTION_DOMAIN.into(),
                label: LocalizedLabel::native("Assets", "Objekte"),
                granularities: vec![GranularityDefinition { id: "asset".into(), label: LocalizedLabel::native("Asset", "Objekt"), icon_id: "box".into() }],
                hierarchy: HierarchyProvider::Flat,
                hover: HoverSpec::default(),
                selection: SelectionSpec {
                    modes: vec![SelectionMode::Multiple, SelectionMode::Single],
                    methods: vec![SelectionMethod::Pick, SelectionMethod::Rectangle],
                    merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive],
                    transitive: false,
                    broadcast: true,
                },
            })
            .window_kind_interactions(SHOOTING_PLAY_WINDOW_SCENE, vec![InteractionRef::new(SHOOTING_INTERACTION_DOMAIN)])
            .shell_command("saveDownload", LocalizedLabel::native("Export Document as JSON", "Dokument als JSON exportieren"), "transfer")
            .shell_command("importAssetRequest", LocalizedLabel::native("Import 3D model…", "3D-Modell importieren …"), "transfer")
            .shell_command("openBrepPicker", LocalizedLabel::native("Import BRep…", "BRep importieren …"), "transfer")
            .shell_command("replaceAssetRequest", LocalizedLabel::native("Replace model…", "Modell ersetzen …"), "transfer")
            .shell_command("exportActiveShot", LocalizedLabel::native("Export Active Shot", "Aktive Aufnahme exportieren"), "transfer")
            .shell_command("exportAllShots", LocalizedLabel::native("Export All Shots", "Alle Aufnahmen exportieren"), "transfer")
            .shell_command("exportActiveShotPdf", LocalizedLabel::native("Export Active Shot as PDF", "Aktive Aufnahme als PDF exportieren"), "transfer")
            .shell_command("exportAllShotsPdf", LocalizedLabel::native("Export All Shots as PDF", "Alle Aufnahmen als PDF exportieren"), "transfer")
            .shell_command("exportActiveShotDxf", LocalizedLabel::native("Export Active Shot as DXF", "Aktive Aufnahme als DXF exportieren"), "transfer")
            .shell_command("exportAllShotsDxf", LocalizedLabel::native("Export All Shots as DXF", "Alle Aufnahmen als DXF exportieren"), "transfer")
            .shell_command("copyActiveShot", LocalizedLabel::native("Copy Drawing", "Zeichnung kopieren"), "transfer")
            .mutation_command("removeSelection", LocalizedLabel::native("Remove Selection", "Auswahl entfernen"), "document")
            .mutation_command("duplicateSelection", LocalizedLabel::native("Duplicate Selection", "Auswahl duplizieren"), "document")
            .mutation_command("dropShots", LocalizedLabel::native("Drop Shots", "Aufnahmen ablegen"), "document")
            .action_interactive_job("exportActiveShotPdf", InteractiveJobClassification::Migrated)
            .action_interactive_job("exportAllShotsPdf", InteractiveJobClassification::Migrated)
            .action_interactive_job("exportActiveShotDxf", InteractiveJobClassification::Migrated)
            .action_interactive_job("exportAllShotsDxf", InteractiveJobClassification::Migrated)
            .action_interactive_job("copyActiveShot", InteractiveJobClassification::Migrated)
            .action_interactive_job("removeSelection", InteractiveJobClassification::Migrated)
            .action_destructive("removeSelection")
            .action_interactive_job("duplicateSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("dropShots", InteractiveJobClassification::Migrated)
            .action_audience("dropShots", semio_plugin::CapabilityAudience::Input)
            .action_interactive_job("importSnapshotJson", InteractiveJobClassification::Migrated)
            .action_interactive_job("setActiveExample", InteractiveJobClassification::Migrated)
            .action_interactive_job("setActiveShot", InteractiveJobClassification::Migrated)
            .action_interactive_job("setActiveAsset", InteractiveJobClassification::Migrated)
            .action_interactive_job("setShotCamera", InteractiveJobClassification::Migrated)
            .action_interactive_job("saveCamera", InteractiveJobClassification::Migrated)
            .action_interactive_job("setSunAzimuth", InteractiveJobClassification::Migrated)
            .action_interactive_job("setSunElevation", InteractiveJobClassification::Migrated)
            .action_interactive_job("setSunIntensity", InteractiveJobClassification::Migrated)
            .action_interactive_job("setAmbientIntensity", InteractiveJobClassification::Migrated)
            .action_interactive_job("setMaterialRoughness", InteractiveJobClassification::Migrated)
            .action_interactive_job("setShadowEnabled", InteractiveJobClassification::Migrated)
            .action_interactive_job("setShadowSoftness", InteractiveJobClassification::Migrated)
            .action_interactive_job("setShadowOpacity", InteractiveJobClassification::Migrated)
            .action_interactive_job("toggleSun", InteractiveJobClassification::Migrated)
            .action_interactive_job("setActiveShotLabel", InteractiveJobClassification::Migrated)
            .action_interactive_job("setActiveShotFormat", InteractiveJobClassification::Migrated)
            .action_interactive_job("setActiveShotShape", InteractiveJobClassification::Migrated)
            .action_interactive_job("patchShots", InteractiveJobClassification::Migrated)
            .action_interactive_job("patchAssets", InteractiveJobClassification::Migrated)
            .action_interactive_job("addShot", InteractiveJobClassification::Migrated)
            .action_interactive_job("addAsset", InteractiveJobClassification::Migrated)
            .action_interactive_job("importAsset", InteractiveJobClassification::Migrated)
            .action_interactive_job("resetSnapshot", InteractiveJobClassification::Migrated)
            .action_destructive("resetSnapshot")
            .action_interactive_job("translateSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("rotateSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("scaleSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("setCamera", InteractiveJobClassification::Migrated)
            .action_interactive_job("loadSavedCamera", InteractiveJobClassification::Migrated)
            .action_interactive_job("setCenterModel", InteractiveJobClassification::Migrated)
            .action_interactive_job("setShotSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("worldPointerDown", InteractiveJobClassification::Migrated)
            .action_interactive_job("worldPointerMove", InteractiveJobClassification::Migrated)
            .action_interactive_job("registerSourceLayers", InteractiveJobClassification::Migrated)
            .action_interactive_job("saveDownload", InteractiveJobClassification::Migrated)
            .action_destructive("saveDownload")
            .action_interactive_job("importAssetRequest", InteractiveJobClassification::Migrated)
            .action_interactive_job("openBrepPicker", InteractiveJobClassification::Migrated)
            .action_interactive_job("exportActiveShot", InteractiveJobClassification::Migrated)
            .action_interactive_job("exportAllShots", InteractiveJobClassification::Migrated)
            .action_interactive_job("setStandardView", InteractiveJobClassification::Migrated)
            .action_interactive_job("setShotView", InteractiveJobClassification::Migrated)
            .action_interactive_job("useCurrentView", InteractiveJobClassification::Migrated)
            .action_interactive_job("viewThroughShot", InteractiveJobClassification::Migrated)
            .action_interactive_job("replaceAsset", InteractiveJobClassification::Migrated)
            .action_interactive_job("deleteAsset", InteractiveJobClassification::Migrated)
            .action_interactive_job("replaceAssetRequest", InteractiveJobClassification::Migrated)
            .action_destructive("deleteAsset")
            .action_interactive_job("duplicateShots", InteractiveJobClassification::Migrated)
            .action_interactive_job("deleteShots", InteractiveJobClassification::Migrated)
            .action_interactive_job("moveShots", InteractiveJobClassification::Migrated)
            .action_interactive_job("toggleShotSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("applyShotStyle", InteractiveJobClassification::Migrated)
            .action_interactive_job("copyShotStyle", InteractiveJobClassification::Migrated)
            .action_interactive_job("setShotSection", InteractiveJobClassification::Migrated)
            .action_interactive_job("clearShotSection", InteractiveJobClassification::Migrated)
            .action_destructive("deleteShots")
            .command_args("addShot", vec![
                ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), vec![ActionArgOption::new("svg", LocalizedLabel::native("SVG", "SVG")), ActionArgOption::new("png", LocalizedLabel::native("PNG", "PNG"))]).default_value(&"svg"),
                ActionArgDef::select("shape", LocalizedLabel::native("Shape", "Form"), vec![ActionArgOption::new("rectangle", LocalizedLabel::native("Rectangle", "Rechteck")), ActionArgOption::new("ellipse", LocalizedLabel::native("Ellipse", "Ellipse"))]).default_value(&"rectangle"),
                sheet_arg(),
            ])
            .command_args("moveShots", vec![
                ActionArgDef::select("direction", LocalizedLabel::native("Direction", "Richtung"), vec![ActionArgOption::new("up", LocalizedLabel::native("Up", "Nach oben")), ActionArgOption::new("down", LocalizedLabel::native("Down", "Nach unten"))]).required(),
            ])
            .command_args("applyShotStyle", vec![
                ActionArgDef::select("preset", LocalizedLabel::native("Style preset", "Stilvorlage"), vec![ActionArgOption::new("lineDrawing", LocalizedLabel::native("Line drawing", "Strichzeichnung")), ActionArgOption::new("dashedHidden", LocalizedLabel::native("Hidden lines dashed", "Verdeckte Kanten gestrichelt")), ActionArgOption::new("hiddenLine", LocalizedLabel::native("Hidden lines removed", "Ohne verdeckte Kanten")), ActionArgOption::new("tones", LocalizedLabel::native("Tones", "Tonstufen")), ActionArgOption::new("shaded", LocalizedLabel::native("Shaded", "Schattiert"))]).required(),
            ])
            .command_args("setShotSection", vec![
                ActionArgDef::select("preset", LocalizedLabel::native("Cut", "Schnitt"), vec![ActionArgOption::new("horizontal", LocalizedLabel::native("Plan", "Grundriss")), ActionArgOption::new("verticalX", LocalizedLabel::native("Vertical cut along X", "Vertikalschnitt entlang X")), ActionArgOption::new("verticalY", LocalizedLabel::native("Vertical cut along Y", "Vertikalschnitt entlang Y"))]).required(),
                ActionArgDef::number("height", LocalizedLabel::native("Plan height above the lowest point (m)", "Schnitthöhe über dem tiefsten Punkt (m)")),
            ])
            .command_args("importAsset", ActionArgDef::file_drop(&crate::editor::shooting::commands::asset::SHOOTING_ASSET_FILE_TYPES, crate::editor::shooting::commands::asset::SHOOTING_ASSET_FILE_BYTES).into_iter().chain([model_reference_arg(), model_as_glb_arg()]).collect())
            .command_args("openBrepPicker", ActionArgDef::file_drop_pick(&[SHOOTING_BREP_PICKER_EXTENSION], SHOOTING_BREP_PICKER_FILE_BYTES)
                .into_iter().chain([ActionArgDef::text("assetId", LocalizedLabel::native("Asset to replace", "Zu ersetzendes Objekt")).hidden()]).collect())
            .command_args("replaceAsset", vec![model_reference_arg(), model_as_glb_arg()])
            .action_args("setStandardView", vec![standard_view_arg(true)])
            .command_args("setShotView", vec![standard_view_arg(false)])
            .command_args("setActiveExample", vec![
                ActionArgDef::select("exampleId", LocalizedLabel::native("Example", "Beispiel"), vec![
                    ActionArgOption::new(SHOOTING_EXAMPLE_DEFAULT_ID, LocalizedLabel::native("Base model", "Basismodell")),
                    ActionArgOption::new(
                        SHOOTING_EXAMPLE_HEXAGONAL_CUT_CONCRETE_FOREST_LEFT,
                        LocalizedLabel::native("Hexagonal Cut Concrete Forest Left", "Sechseckig geschnittener Betonwald links"),
                    ),
                ]).required(),
            ])
            .utility(UtilityDefinition { group: Some("transform".into()), ..UtilityDefinition::new("move", LocalizedLabel::native("Move", "Verschieben"), "move") })
            .utility(UtilityDefinition { group: Some("transform".into()), ..UtilityDefinition::new("rotate", LocalizedLabel::native("Rotate", "Drehen"), "rotate-cw") })
            .utility(UtilityDefinition { group: Some("transform".into()), ..UtilityDefinition::new("scale", LocalizedLabel::native("Scale", "Skalieren"), "maximize-2") })
            .window_kind_utilities(SHOOTING_PLAY_WINDOW_SCENE, vec!["move".into(), "rotate".into(), "scale".into()])
            .keybinding("mod+i", "importAssetRequest")
            .keybinding("mod+shift+c", "copyActiveShot")
            .keybinding("delete,backspace", "removeSelection")
            .keybinding("mod+d", "duplicateSelection")
            .keybinding("mod+e", "exportActiveShot")
            .keybinding("mod+shift+e", "exportAllShots")
            .keybinding("shift+c", "useCurrentView")
            .keybinding("shift+v", "viewThroughShot")
            .keybinding_with_args("1", "setStandardView", standard_view_args("top"))
            .keybinding_with_args("2", "setStandardView", standard_view_args("bottom"))
            .keybinding_with_args("3", "setStandardView", standard_view_args("front"))
            .keybinding_with_args("4", "setStandardView", standard_view_args("back"))
            .keybinding_with_args("5", "setStandardView", standard_view_args("left"))
            .keybinding_with_args("6", "setStandardView", standard_view_args("right"))
            .keybinding_with_args("7", "setStandardView", standard_view_args("isometric"))
            .keybinding_with_args("8", "setStandardView", standard_view_args("perspective"))
            .config(ShootingPlayApp::config_spec())
            .io(shooting_io())
            .action_describe("importSnapshotJson", LocalizedLabel::native("Replaces the whole shooting document (shots, assets, cameras and scene lighting) with one parsed from the given JSON; invalid JSON changes nothing.", "Ersetzt das gesamte Shooting-Dokument (Aufnahmen, Objekte, Kameras und Szenenlicht) durch eines aus dem angegebenen JSON; ungültiges JSON ändert nichts."))
            .action_describe("setActiveExample", LocalizedLabel::native("Replaces the whole shooting document with one of the plugin's bundled examples, by example id.", "Ersetzt das gesamte Shooting-Dokument durch eines der mitgelieferten Beispiele, anhand der Beispiel-Id."))
            .action_describe("setActiveShot", LocalizedLabel::native("Makes the shot with the given id the active one that shot edits and Export Active Shot apply to.", "Macht die Aufnahme mit der angegebenen Id zur aktiven, auf die Aufnahmeänderungen und Aktive Aufnahme exportieren wirken."))
            .action_describe("setActiveAsset", LocalizedLabel::native("Makes the asset (3D model) with the given id the active one, or clears the active asset.", "Macht das Objekt (3D-Modell) mit der angegebenen Id zum aktiven oder hebt das aktive Objekt auf."))
            .action_describe("registerSourceLayers", LocalizedLabel::native("Reports the source layers a scene view read from a model, so the inspector can list them; nothing in the document changes.", "Meldet die Quellebenen, die eine Szenenansicht aus einem Modell gelesen hat, damit der Inspektor sie auflisten kann; am Dokument ändert sich nichts."))
            .action_describe("setShotCamera", LocalizedLabel::native("Replaces the camera pose stored on one shot, which decides how that shot frames the scene when rendered.", "Ersetzt die in einer Aufnahme gespeicherte Kamerapose, die bestimmt, wie diese Aufnahme die Szene beim Rendern zeigt."))
            .action_describe("saveCamera", LocalizedLabel::native("Saves the current viewport camera into the document's catalogue of saved cameras under the given label (Camera N when blank).", "Speichert die aktuelle Ansichtskamera unter der angegebenen Bezeichnung (Kamera N, wenn leer) im Katalog gespeicherter Kameras des Dokuments."))
            .action_describe("loadSavedCamera", LocalizedLabel::native("Moves the viewport camera to one saved camera by id; only the view changes, not the document.", "Setzt die Ansichtskamera auf eine gespeicherte Kamera anhand ihrer Id; nur die Ansicht ändert sich, nicht das Dokument."))
            .action_describe("setSunAzimuth", LocalizedLabel::native("Sets the compass direction (azimuth, in degrees) the scene's sun shines from.", "Legt die Himmelsrichtung (Azimut, in Grad) fest, aus der die Sonne der Szene scheint."))
            .action_describe("setSunElevation", LocalizedLabel::native("Sets how high above the horizon (elevation, in degrees) the scene's sun stands.", "Legt fest, wie hoch über dem Horizont (Höhe, in Grad) die Sonne der Szene steht."))
            .action_describe("setSunIntensity", LocalizedLabel::native("Sets the brightness of the scene's sun light.", "Legt die Helligkeit des Sonnenlichts der Szene fest."))
            .action_describe("setAmbientIntensity", LocalizedLabel::native("Sets the brightness of the scene's ambient light.", "Legt die Helligkeit des Umgebungslichts der Szene fest."))
            .action_describe("setMaterialRoughness", LocalizedLabel::native("Sets the surface roughness applied to the scene's materials, from glossy to matte.", "Legt die auf die Materialien der Szene angewandte Oberflächenrauheit fest, von glänzend bis matt."))
            .action_describe("setShadowEnabled", LocalizedLabel::native("Turns cast shadows in the scene on or off.", "Schaltet Schlagschatten in der Szene ein oder aus."))
            .action_describe("setShadowSoftness", LocalizedLabel::native("Sets shadow softness.", "Legt die Schattenweichheit fest."))
            .action_describe("setShadowOpacity", LocalizedLabel::native("Sets shadow opacity.", "Legt die Schattendeckkraft fest."))
            .action_describe("toggleSun", LocalizedLabel::native("Switches the scene's sun light on or off.", "Schaltet das Sonnenlicht der Szene ein oder aus."))
            .action_describe("setActiveShotLabel", LocalizedLabel::native("Renames the active shot to the given label.", "Benennt die aktive Aufnahme in die angegebene Bezeichnung um."))
            .action_describe("setActiveShotFormat", LocalizedLabel::native("Sets the output format (PNG or SVG) the active shot renders to.", "Legt das Ausgabeformat (PNG oder SVG) fest, in das die aktive Aufnahme gerendert wird."))
            .action_describe("setActiveShotShape", LocalizedLabel::native("Sets the crop shape of the active shot, rectangle or ellipse, which its drawing is cut to.", "Legt die Zuschnittform der aktiven Aufnahme fest, Rechteck oder Ellipse, auf die ihre Zeichnung zugeschnitten wird."))
            .action_describe("patchShots", LocalizedLabel::native("Sets one named field (such as label, format or shape) on every shot with the given ids.", "Setzt ein benanntes Feld (etwa Bezeichnung, Format oder Form) auf allen Aufnahmen mit den angegebenen Ids."))
            .action_describe("patchAssets", LocalizedLabel::native("Sets one named field on every asset (3D model) with the given ids.", "Setzt ein benanntes Feld auf allen Objekten (3D-Modellen) mit den angegebenen Ids."))
            .action_describe("addShot", LocalizedLabel::native("Adds a new shot with the given format and shape, framed by the current viewport camera.", "Fügt eine neue Aufnahme mit dem angegebenen Format und der Form hinzu, gerahmt von der aktuellen Ansichtskamera."))
            .action_describe("addAsset", LocalizedLabel::native("Choose a 3D model to add to the scene.", "Ein 3D-Modell auswählen und zur Szene hinzufügen."))
            .action_describe("importAsset", LocalizedLabel::native("Imports a GLB, glTF, OBJ, STL or PLY model (data-URL payload, file name) as a new asset in the scene.", "Importiert ein GLB-, glTF-, OBJ-, STL- oder PLY-Modell (Data-URL-Inhalt, Dateiname) als neues Objekt in die Szene."))
            .action_describe("resetSnapshot", LocalizedLabel::native("Resets the whole shooting document to the default scene; every shot, asset and saved camera is discarded.", "Setzt das gesamte Shooting-Dokument auf die Standardszene zurück; alle Aufnahmen, Objekte und gespeicherten Kameras werden verworfen."))
            .action_describe("translateSelection", LocalizedLabel::native("Moves the given assets by dx, dy and dz; one gumball drag is one history step whose offset stays editable.", "Verschiebt die angegebenen Objekte um dx, dy und dz; ein Gumball-Zug ist ein Verlaufsschritt, dessen Versatz bearbeitbar bleibt."))
            .action_describe("rotateSelection", LocalizedLabel::native("Rotates the given assets by an angle around the axis ax, ay, az; one gumball drag is one history step whose rotation stays editable.", "Dreht die angegebenen Objekte um einen Winkel um die Achse ax, ay, az; ein Gumball-Zug ist ein Verlaufsschritt, dessen Drehung bearbeitbar bleibt."))
            .action_describe("scaleSelection", LocalizedLabel::native("Scales the given assets by sx, sy and sz; one gumball drag is one history step whose factors stay editable.", "Skaliert die angegebenen Objekte um sx, sy und sz; ein Gumball-Zug ist ein Verlaufsschritt, dessen Faktoren bearbeitbar bleiben."))
            .action_describe("setShotSelection", LocalizedLabel::native("Selects the given shots in the gallery and document tree; only the editor's view state changes.", "Wählt die angegebenen Aufnahmen in Galerie und Dokumentbaum aus; nur der Ansichtszustand des Editors ändert sich."))
            .action_describe("setCenterModel", LocalizedLabel::native("Sets whether the viewport keeps the model centred; only the view changes.", "Legt fest, ob die Ansicht das Modell zentriert hält; nur die Ansicht ändert sich."))
            .action_describe("saveDownload", LocalizedLabel::native("Exports the current shooting snapshot as shooting.snapshot.json.", "Exportiert die aktuelle Shooting-Momentaufnahme als shooting.snapshot.json."))
            .action_describe("importAssetRequest", LocalizedLabel::native("Opens the host's file picker for a GLB, glTF, OBJ, STL or PLY model; the chosen file is then imported as a new asset.", "Öffnet die Dateiauswahl des Hosts für ein GLB-, glTF-, OBJ-, STL- oder PLY-Modell; die gewählte Datei wird dann als neues Objekt importiert."))
            .action_describe("exportActiveShot", LocalizedLabel::native("Renders the active shot and writes it as a PNG or SVG file named after the shot to the user's machine.", "Rendert die aktive Aufnahme und schreibt sie als PNG- oder SVG-Datei mit dem Namen der Aufnahme auf den Rechner des Nutzers."))
            .action_describe("exportAllShots", LocalizedLabel::native("Renders every shot and writes each as a PNG or SVG file named after its shot, several as one ZIP, to the user's machine.", "Rendert alle Aufnahmen und schreibt jede als PNG- oder SVG-Datei mit dem Namen ihrer Aufnahme, mehrere als ein ZIP, auf den Rechner des Nutzers."))
            .action_describe("exportActiveShotPdf", LocalizedLabel::native("Draws the active shot as vectors and writes a PDF sheet of its millimetre size to the user's machine.", "Zeichnet die aktive Aufnahme als Vektoren und schreibt ein PDF-Blatt in ihrer Millimetergröße auf den Rechner des Nutzers."))
            .action_describe("exportAllShotsPdf", LocalizedLabel::native("Draws every shot as vectors and writes one PDF with a page per shot, each at its millimetre size, to the user's machine.", "Zeichnet alle Aufnahmen als Vektoren und schreibt ein PDF mit einer Seite je Aufnahme in deren Millimetergröße auf den Rechner des Nutzers."))
            .action_describe("exportActiveShotDxf", LocalizedLabel::native("Draws the active shot as vectors and writes a DXF CAD drawing in the millimetres of its sheet, with one layer per line class and source layer, to the user's machine.", "Zeichnet die aktive Aufnahme als Vektoren und schreibt eine DXF-CAD-Zeichnung in den Millimetern ihres Blatts, mit einer Ebene je Linienart und Quellebene, auf den Rechner des Nutzers."))
            .action_describe("exportAllShotsDxf", LocalizedLabel::native("Draws every shot as vectors and writes each as a DXF CAD drawing named after its shot, several as one ZIP, to the user's machine.", "Zeichnet alle Aufnahmen als Vektoren und schreibt jede als DXF-CAD-Zeichnung mit dem Namen ihrer Aufnahme, mehrere als ein ZIP, auf den Rechner des Nutzers."))
            .action_describe("copyActiveShot", LocalizedLabel::native("Puts the active shot's drawing on the system clipboard as a PNG image and as SVG text.", "Legt die Zeichnung der aktiven Aufnahme als PNG-Bild und als SVG-Text in die Zwischenablage des Systems."))
            .action_describe("removeSelection", LocalizedLabel::native("Removes the picked assets while the scene window has the focus, else the selected or active shots.", "Entfernt die gewählten Objekte, solange das Szenenfenster den Fokus hat, sonst die ausgewählten oder die aktive Aufnahme."))
            .action_describe("duplicateSelection", LocalizedLabel::native("Copies the picked assets while the scene window has the focus, else the selected or active shots.", "Kopiert die gewählten Objekte, solange das Szenenfenster den Fokus hat, sonst die ausgewählten oder die aktive Aufnahme."))
            .action_describe("dropShots", LocalizedLabel::native("Moves dragged shots before or after the shot row they are dropped on.", "Verschiebt gezogene Aufnahmen vor oder hinter die Aufnahmezeile, auf der sie abgelegt werden."))
            .action_describe("setStandardView", LocalizedLabel::native("Turns the scene camera to a standard view (top, bottom, front, back, left, right, isometric, parallel) or back to perspective, and frames the model; only the view changes.", "Dreht die Szenenkamera in eine Standardansicht (oben, unten, vorne, hinten, links, rechts, isometrisch, parallel) oder zurück zur Perspektive und rahmt das Modell; nur die Ansicht ändert sich."))
            .action_describe("setShotView", LocalizedLabel::native("Turns the cameras of the given shots (else the selected or active ones) to a standard view and fits them to the model.", "Dreht die Kameras der angegebenen Aufnahmen (sonst der ausgewählten oder aktiven) in eine Standardansicht und passt sie an das Modell an."))
            .action_describe("useCurrentView", LocalizedLabel::native("Writes the scene camera to the given shots (else the selected or active ones).", "Schreibt die Szenenkamera in die angegebenen Aufnahmen (sonst die ausgewählten oder aktiven)."))
            .action_describe("viewThroughShot", LocalizedLabel::native("Moves the scene camera to the camera of a shot; only the view changes, not the document.", "Setzt die Szenenkamera auf die Kamera einer Aufnahme; nur die Ansicht ändert sich, nicht das Dokument."))
            .action_describe("replaceAsset", LocalizedLabel::native("Replaces the model of an asset with a GLB, glTF, OBJ, STL or PLY file (data-URL payload); its name, placement and the shots stay.", "Ersetzt das Modell eines Objekts durch eine GLB-, glTF-, OBJ-, STL- oder PLY-Datei (Data-URL-Inhalt); Name, Lage und Aufnahmen bleiben erhalten."))
            .action_describe("deleteAsset", LocalizedLabel::native("Removes an asset from the scene; shots stay, and another asset becomes active.", "Entfernt ein Objekt aus der Szene; Aufnahmen bleiben, und ein anderes Objekt wird aktiv."))
            .action_describe("replaceAssetRequest", LocalizedLabel::native("Opens the host's file picker for a GLB, glTF, OBJ, STL or PLY model that replaces the model of an asset.", "Öffnet die Dateiauswahl des Hosts für ein GLB-, glTF-, OBJ-, STL- oder PLY-Modell, das das Modell eines Objekts ersetzt."))
            .action_describe("duplicateShots", LocalizedLabel::native("Copies the given shots (else the selected or active ones), each behind its source; the copies become the selection.", "Kopiert die angegebenen Aufnahmen (sonst die ausgewählten oder die aktive) jeweils hinter ihre Vorlage; die Kopien werden ausgewählt."))
            .action_describe("deleteShots", LocalizedLabel::native("Removes the given shots (else the selected or active ones); a neighbouring shot becomes active.", "Entfernt die angegebenen Aufnahmen (sonst die ausgewählten oder die aktive); eine benachbarte Aufnahme wird aktiv."))
            .action_describe("moveShots", LocalizedLabel::native("Moves the given shots (else the selected or active ones) one place up or down the shot list.", "Verschiebt die angegebenen Aufnahmen (sonst die ausgewählten oder die aktive) in der Aufnahmeliste um eine Stelle nach oben oder unten."))
            .action_describe("toggleShotSelection", LocalizedLabel::native("Adds a shot to the selection or removes it; only the editor's view state changes.", "Fügt eine Aufnahme zur Auswahl hinzu oder entfernt sie; nur der Ansichtszustand des Editors ändert sich."))
            .action_describe("applyShotStyle", LocalizedLabel::native("Applies a style preset (line drawing, hidden line, tones, shaded) to the given shots (else the selected or active ones).", "Wendet eine Stilvorlage (Strichzeichnung, verdeckte Kanten, Tonstufen, schattiert) auf die angegebenen Aufnahmen an (sonst die ausgewählten oder die aktive)."))
            .action_describe("setShotSection", LocalizedLabel::native("Cuts the given shots (else the selected or active ones) with a plan 1 m above the lowest point of the model, or with a vertical cut through its centre.", "Schneidet die angegebenen Aufnahmen (sonst die ausgewählten oder die aktive) als Grundriss 1 m über dem tiefsten Punkt des Modells oder mit einem Vertikalschnitt durch dessen Mitte."))
            .action_describe("clearShotSection", LocalizedLabel::native("Draws the given shots (else the selected or active ones) uncut again.", "Zeichnet die angegebenen Aufnahmen (sonst die ausgewählten oder die aktive) wieder ungeschnitten."))
            .action_describe("copyShotStyle", LocalizedLabel::native("Gives the given shots (else the selected ones) the drawing settings of one shot.", "Gibt den angegebenen Aufnahmen (sonst den ausgewählten) die Zeichnungseinstellungen einer Aufnahme."))
            .action_audience("setCamera", semio_plugin::CapabilityAudience::Chrome)
            .action_destructive("importSnapshotJson")
            .build_definition())
}

/// 📄️ The sheet a new shot starts with; "custom" keeps the screen size of a new shot.
fn sheet_arg() -> ActionArgDef {
    let (width, height) = crate::editor::shooting::commands::shot::NEW_SHOT_SIZE;
    let screen = format!("{width} × {height} px");
    let sheets = sheet_ids().map(|id| {
        let (en, de) = if id.ends_with("portrait") { ("portrait", "Hochformat") } else { ("landscape", "Querformat") };
        ActionArgOption::new(id.clone(), LocalizedLabel::native(&format!("{} {en}", paper_name(&id)), &format!("{} {de}", paper_name(&id))))
    });
    let options = std::iter::once(ActionArgOption::new("custom", LocalizedLabel::native(&screen, &screen))).chain(sheets).collect();
    ActionArgDef::select("sheet", LocalizedLabel::native("Sheet size", "Blattgröße"), options).default_value(&"custom")
}

/// 🧿️ The standard-view choice; only the scene camera can also return to perspective.
fn standard_view_arg(with_perspective: bool) -> ActionArgDef {
    let mut options = vec![
        ActionArgOption::new("top", LocalizedLabel::native("Top", "Oben")),
        ActionArgOption::new("bottom", LocalizedLabel::native("Bottom", "Unten")),
        ActionArgOption::new("front", LocalizedLabel::native("Front", "Vorne")),
        ActionArgOption::new("back", LocalizedLabel::native("Back", "Hinten")),
        ActionArgOption::new("left", LocalizedLabel::native("Left", "Links")),
        ActionArgOption::new("right", LocalizedLabel::native("Right", "Rechts")),
        ActionArgOption::new("isometric", LocalizedLabel::native("Isometric", "Isometrisch")),
    ];
    if with_perspective {
        options.push(ActionArgOption::new("perspective", LocalizedLabel::native("Perspective", "Perspektive")));
    }
    ActionArgDef::select("view", LocalizedLabel::native("View", "Ansicht"), options).required()
}
//#endregion 🔖️Manifest
