//! 📜️ Manifest of the remodeling editor: the app definition stitched from one definition per taxonomy node. See [`super`].

use super::*;
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::RemodelingDisplay;
use semio_framework::manifest::ArgSchema;
use semio_s_artifact_remodel_remodeling_mesh_export::editor::remodeling::mesh_files::{MESH_FILE_AUTO, MESH_FILE_KINDS, MESH_FILE_UNITS, MESH_FILE_UPS, MESH_TEXTURE_EDGES, MESH_TEXTURE_ORIGINAL};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::params::{presets, ParamControl, ParamGroup, PARAM_GROUPS};

//#region 🔖️Manifest

fn photo_drop_args() -> Vec<ActionArgDef> {
    let maximum = ((super::artifact_editor::REMODELING_IMPORT_MAXIMUM_BYTES - 128) / 4 * 3) as u32;
    let mut args = ActionArgDef::file_drop(&["image/png", "image/jpeg", ".png", ".jpg", ".jpeg"], maximum);
    args.push(ActionArgDef::with_schema("fileDropSet", LocalizedLabel::native("Dropped photo set byte limit", "Größengrenze abgelegter Fotos"), ArgSchema::number(None, Some(f64::from(512 * 1024 * 1024)), None, true)).hidden());
    args
}

#[cfg(test)]
mod photo_drop_tests {
    #[test]
    fn port_targets_frame_payload_and_accepts_photos() {
        let args = super::photo_drop_args();
        let port = semio_framework::FileDropPort::declared("importFramePayload", &args).expect("photo port");
        assert_eq!(port.action, "importFramePayload");
        assert!(port.takes("frame.jpg", "image/jpeg"));
        assert!(args.iter().any(|arg| arg.id == "fileDropSet"));
    }
}

/// 🗂️ The settings group a parameter command changes.
fn param_group(action: &str) -> &'static ParamGroup {
    PARAM_GROUPS.iter().find(|group| group.action == action).expect("every parameter command has a settings group")
}

/// 🏷️ The command name of a settings group.
fn param_group_label(action: &str) -> LocalizedLabel {
    let group = param_group(action);
    LocalizedLabel::native(group.command_en, group.command_de)
}

/// 🔘️ A switch that stays unset until someone flips it, so submitting the form never writes `false` by itself.
fn optional_toggle(id: &str, label: LocalizedLabel) -> ActionArgDef {
    let mut toggle = ActionArgDef::toggle(id, label);
    toggle.nullable = true;
    toggle
}

/// 🧾️ The form of a parameter command: every field starts empty and only a filled field changes its setting, so no
/// form ever states a value the document does not hold.
fn param_args(action: &str) -> Vec<ActionArgDef> {
    param_group(action)
        .fields
        .iter()
        .map(|field| {
            let label = LocalizedLabel::native(field.en, field.de);
            match field.control {
                ParamControl::Number { min, max, step, integer } => ActionArgDef::with_schema(field.id, label, ArgSchema::number(Some(min), Some(max), Some(step), integer)),
                ParamControl::Toggle => optional_toggle(field.id, label),
                ParamControl::Choice(choices) => ActionArgDef::select(field.id, label, choices.iter().map(|choice| ActionArgOption::new(choice.id, LocalizedLabel::native(choice.en, choice.de))).collect()),
            }
        })
        .collect()
}

/// 📦️ The form of the mesh file export: the file kind, a unit and up axis that default to the kind's own, and the
/// texture size of the textured kinds.
fn mesh_file_args() -> Vec<ActionArgDef> {
    let auto = || ActionArgOption::new(MESH_FILE_AUTO, LocalizedLabel::native("Format default", "Standard des Formats"));
    let kinds: Vec<_> = MESH_FILE_KINDS.iter().map(|kind| ActionArgOption::new(kind.id, LocalizedLabel::native(kind.en, kind.de))).collect();
    let units: Vec<_> = std::iter::once(auto()).chain(MESH_FILE_UNITS.iter().map(|(id, _)| ActionArgOption::new(*id, LocalizedLabel::native(*id, *id)))).collect();
    let ups: Vec<_> = std::iter::once(auto()).chain(MESH_FILE_UPS.iter().map(|(id, _)| ActionArgOption::new(*id, LocalizedLabel::native(if *id == "y" { "Y up" } else { "Z up" }, if *id == "y" { "Y oben" } else { "Z oben" })))).collect();
    let sizes: Vec<_> = std::iter::once(ActionArgOption::new(MESH_TEXTURE_ORIGINAL, LocalizedLabel::native("Original", "Original"))).chain(MESH_TEXTURE_EDGES.iter().map(|(id, _)| ActionArgOption::new(*id, LocalizedLabel::native(*id, *id)))).collect();
    vec![
        ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), kinds).default_value(&MESH_FILE_KINDS[0].id),
        ActionArgDef::select("unit", LocalizedLabel::native("Unit", "Einheit"), units).default_value(&MESH_FILE_AUTO),
        ActionArgDef::select("up", LocalizedLabel::native("Up Axis", "Hochachse"), ups).default_value(&MESH_FILE_AUTO),
        ActionArgDef::select("texture", LocalizedLabel::native("Texture Size (OBJ, GLB)", "Texturgröße (OBJ, GLB)"), sizes).default_value(&MESH_TEXTURE_ORIGINAL),
    ]
}

/// ⌨️ The form of a typed value: which one and its number.
fn value_args(fields: &[&str]) -> Vec<ActionArgDef> {
    vec![
        ActionArgDef::select("field", LocalizedLabel::native("Value", "Wert"), fields.iter().map(|field| ActionArgOption::new(*field, LocalizedLabel::native(*field, *field))).collect()),
        ActionArgDef::with_schema("value", LocalizedLabel::native("Number", "Zahl"), ArgSchema::number(None, None, None, false)),
    ]
}

/// 🧱️ The manifest stitch: one call per taxonomy node, each sourced from that node's own `definition()`.
/// Only the leaf action/utility declarations (which have no dedicated `_def` passthrough) are written
/// out inline.
pub fn create_remodeling_app() -> AppDefinition {
    Editor::builder(semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::REMODELING_DIALECT)
            .document(["semio", "remodeling"])
            .artifact_kind(semio_s_artifact_remodel_remodeling_schema::standards::v1::subsets::any::schema::artifact_kind())
            .media_input(remodeling_photos_in_port())
            .media_output(remodeling_mesh_out_port())
            .media_output(semio_plugin::native_snapshot_export::snapshot_pack_output_port())
            .icon_id("remodeling-app")
            .mode_def(capture::definition())
            .mode_def(model::definition())
            .mode_def(analyze::definition())
            .default_mode_id(model::REMODELING_PLAY_MODE_MODEL)
            .window_kind_def(model::windows::model::definition())
            .window_kind_def(capture::windows::frames::definition())
            .window_kind_def(analyze::windows::report::definition())
            .interaction(InteractionDefinition {
                id: "assets".into(),
                label: LocalizedLabel::native("Assets", "Assets"),
                granularities: vec![GranularityDefinition { id: "asset".into(), label: LocalizedLabel::native("Asset", "Asset"), icon_id: "image".into() }],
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
            .window_kind_interactions(model::windows::model::REMODELING_PLAY_WINDOW_MAIN, vec![InteractionRef::new("assets")])
            .window_kind_interactions(capture::windows::frames::REMODELING_PLAY_WINDOW_FRAMES, vec![InteractionRef::new("assets")])
            .default_layout(model::layout())
            .named_layout(capture::layout())
            .named_layout(analyze::layout())
            .mode_layout(capture::REMODELING_PLAY_MODE_CAPTURE, capture::REMODELING_PLAY_LAYOUT_CAPTURE)
            .mode_layout(analyze::REMODELING_PLAY_MODE_ANALYZE, analyze::REMODELING_PLAY_LAYOUT_ANALYZE)
            .panel_tab_def(document::definition())
            .panel_tab_def(run_panel::definition())
            .panel_tab_def(media::definition())
            .panel_tab_def(results::definition())
            .panel_tab_def(mesh_panel::definition())
            .panel_tab_def(align_panel::definition())
            .panel_tab_def(parameters::definition())
            .panel_tab_def(calibration_panel::definition())
            .panel_tab_def(tracks::definition())
            .panel_tab_def(quality::definition())
            .panel_tab_def(export_panel::definition())
            .tool(model::tools::reconstruction::definition())
            .tool(model::tools::mesh_edit::definition())
            .command(media_file_export_command_definition(semio_framework::EXPORT_MEDIA_FILE_ACTION_ID, LocalizedLabel::native("Export Mesh", "Netz exportieren"), "mesh:out", "remodeling-mesh.glb", "model/gltf-binary", "glb"))
            .command(semio_plugin::native_snapshot_export::snapshot_pack_export_command("remodeling-snapshot.pack"))
            .command(semio_plugin::CommandDefinition::new("importFrames", LocalizedLabel::native("Import Frames", "Bilder importieren"), "transfer", "hard-drive", ActionKind::Shell))
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("importFramePayload", LocalizedLabel::native("Import Frame Payload", "Bild-Payload importieren"), ActionKind::Mutation) })
            .command(semio_plugin::CommandDefinition::bounded_catalog("importFramePayload", LocalizedLabel::native("Import Frame Payload", "Bild-Payload importieren"), "transfer", ActionKind::Mutation).with_in_palette(false).with_args(photo_drop_args()))
            .command(semio_plugin::CommandDefinition::new("importVideo", LocalizedLabel::native("Import Video", "Video importieren"), "transfer", "hard-drive", ActionKind::Shell))
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("importVideoFramePayload", LocalizedLabel::native("Import Video Frame Payload", "Videobild-Daten importieren"), ActionKind::Mutation) })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("importVideoDone", LocalizedLabel::native("Import Video Done", "Video-Import abgeschlossen"), ActionKind::Mutation) })
            .command(semio_plugin::CommandDefinition { in_palette: false, ..semio_plugin::CommandDefinition::bounded_catalog("importVideoBytesPayload", LocalizedLabel::native("Import Video Bytes Payload", "Video-Byte-Payload importieren"), "transfer", ActionKind::Mutation) })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("importAbort", LocalizedLabel::native("Abort Import", "Import abbrechen"), ActionKind::Mutation) })
            .mutation_command("addStream", LocalizedLabel::native("Add Stream", "Datenstrom hinzufügen"), "document")
            .command_args("addStream", vec![
                ActionArgDef::text("name", LocalizedLabel::native("Name", "Name")).default_value(&"Stream"),
                ActionArgDef::select("kind", LocalizedLabel::native("Kind", "Art"), vec![ActionArgOption::new("image-sequence", LocalizedLabel::native("Image Sequence", "Bildsequenz")), ActionArgOption::new("video", LocalizedLabel::native("Video", "Video"))]).default_value(&"image-sequence"),
                ActionArgDef::text("cameraId", LocalizedLabel::native("Camera Id", "Kamera-Id")).default_value(&""),
            ])
            .mutation_command("removeStream", LocalizedLabel::native("Remove Stream", "Datenstrom entfernen"), "document")
            .action_destructive("removeStream")
            .command_args("removeStream", vec![ActionArgDef::text("streamId", LocalizedLabel::native("Stream Id", "Stream-Id")).required()])
            .command(semio_plugin::CommandDefinition { in_palette: false, ..semio_plugin::CommandDefinition::bounded_catalog("prepareGalleryPreview", LocalizedLabel::native("Prepare Gallery Preview", "Galerievorschau vorbereiten"), "document", ActionKind::View) })
            .command_args("prepareGalleryPreview", vec![ActionArgDef::text("windowId", LocalizedLabel::native("Window", "Fenster")).required(), ActionArgDef::text("assetId", LocalizedLabel::native("Photo", "Foto")).required()])
            .mutation_command("setCameraPoseMode", LocalizedLabel::native("Set Camera Pose Prior", "Kamerapose-Vorgabe setzen"), "document")
            .command_args("setCameraPoseMode", vec![ActionArgDef::text("streamId", LocalizedLabel::native("Stream", "Stream")).required(), ActionArgDef::text("assetId", LocalizedLabel::native("Photo", "Foto")).required(), ActionArgDef::text("mode", LocalizedLabel::native("Action", "Aktion")).required()])
            .mutation_command("setCameraPosition", LocalizedLabel::native("Set Camera Position Constraint", "Kameraposition festlegen"), "document")
            .command_args("setCameraPosition", vec![ActionArgDef::text("streamId", LocalizedLabel::native("Stream", "Stream")).required(), ActionArgDef::text("assetId", LocalizedLabel::native("Photo", "Foto")).required(), ActionArgDef::text("axis", LocalizedLabel::native("Axis", "Achse")).required(), ActionArgDef::number("value", LocalizedLabel::native("Position", "Position")).required()])
            .mutation_command("togglePhoto", LocalizedLabel::native("Include or Exclude Photo", "Foto ein- oder ausschließen"), "document")
            .command_args("togglePhoto", vec![ActionArgDef::text("streamId", LocalizedLabel::native("Stream Id", "Stream-Id")).required(), ActionArgDef::text("assetId", LocalizedLabel::native("Photo", "Foto")).required()])
            .mutation_command("removePhoto", LocalizedLabel::native("Remove Photo", "Foto entfernen"), "document")
            .action_destructive("removePhoto")
            .command_args("removePhoto", vec![ActionArgDef::text("streamId", LocalizedLabel::native("Stream Id", "Stream-Id")).required(), ActionArgDef::text("assetId", LocalizedLabel::native("Photo", "Foto")).required()])
            .mutation_command("setStreamSync", LocalizedLabel::native("Set Stream Sync", "Datenstrom-Synchronisation festlegen"), "document")
            .command_args("setStreamSync", vec![ActionArgDef::text("streamId", LocalizedLabel::native("Stream Id", "Stream-Id")).required(), ActionArgDef::number("syncOffsetMs", LocalizedLabel::native("Sync Offset (ms)", "Sync-Versatz (ms)")).required()])
            .mutation_command("editCalibration", LocalizedLabel::native("Edit Calibration", "Kalibrierung bearbeiten"), "document")
            .command_args("editCalibration", vec![
                ActionArgDef::text("cameraId", LocalizedLabel::native("Camera Id", "Kamera-Id")).required(),
                ActionArgDef::text("label", LocalizedLabel::native("Label", "Bezeichnung")),
                ActionArgDef::select("model", LocalizedLabel::native("Model", "Modell"), vec![ActionArgOption::new("pinhole", LocalizedLabel::native("Pinhole", "Lochkamera")), ActionArgOption::new("brownConrady", LocalizedLabel::native("Brown-Conrady", "Brown-Conrady")), ActionArgOption::new("fisheye", LocalizedLabel::native("Fisheye", "Fischauge"))]),
                ActionArgDef::number("fx", LocalizedLabel::native("fx", "fx")),
                ActionArgDef::number("fy", LocalizedLabel::native("fy", "fy")),
                ActionArgDef::number("cx", LocalizedLabel::native("cx", "cx")),
                ActionArgDef::number("cy", LocalizedLabel::native("cy", "cy")),
                ActionArgDef::number("skew", LocalizedLabel::native("Skew", "Scherung")),
                ActionArgDef::number("k1", LocalizedLabel::native("k1", "k1")),
                ActionArgDef::number("k2", LocalizedLabel::native("k2", "k2")),
                ActionArgDef::number("k3", LocalizedLabel::native("k3", "k3")),
                ActionArgDef::number("p1", LocalizedLabel::native("p1 / k4 (fisheye)", "p1 / k4 (Fischauge)")),
                ActionArgDef::number("p2", LocalizedLabel::native("p2", "p2")),
                optional_toggle("locked", LocalizedLabel::native("Locked", "Gesperrt")),
            ])
            .mutation_command("calibrateCameras", LocalizedLabel::native("Calibrate Cameras", "Kameras kalibrieren"), "document")
            .mutation_command("addGcp", LocalizedLabel::native("Add Ground Control Point", "Passpunkt hinzufügen"), "document")
            .command_args("addGcp", vec![
                ActionArgDef::text("name", LocalizedLabel::native("Name", "Name")).default_value(&"GCP"),
                ActionArgDef::number("worldX", LocalizedLabel::native("World X", "Welt X")).default_value(&0),
                ActionArgDef::number("worldY", LocalizedLabel::native("World Y", "Welt Y")).default_value(&0),
                ActionArgDef::number("worldZ", LocalizedLabel::native("World Z", "Welt Z")).default_value(&0),
            ])
            .mutation_command("removeGcp", LocalizedLabel::native("Remove Ground Control Point", "Passpunkt entfernen"), "document")
            .action_destructive("removeGcp")
            .command_args("removeGcp", vec![ActionArgDef::text("gcpId", LocalizedLabel::native("GCP Id", "Passpunkt-Id")).required()])
            .mutation_command("placeGcpObservation", LocalizedLabel::native("Place GCP Observation", "Passpunkt-Beobachtung setzen"), "document")
            .command_args("placeGcpObservation", vec![
                ActionArgDef::text("gcpId", LocalizedLabel::native("GCP Id", "Passpunkt-Id")).required(),
                ActionArgDef::text("streamId", LocalizedLabel::native("Stream Id", "Stream-Id")).required(),
                ActionArgDef::number("frameIndex", LocalizedLabel::native("Frame Index", "Bildnummer")).required(),
                ActionArgDef::number("pixelX", LocalizedLabel::native("Pixel X", "Pixel X")).required(),
                ActionArgDef::number("pixelY", LocalizedLabel::native("Pixel Y", "Pixel Y")).required(),
            ])
            .mutation_command("applyPreset", LocalizedLabel::native("Apply Preset", "Voreinstellung anwenden"), "settings")
            .command_args("applyPreset", vec![ActionArgDef::select("preset", LocalizedLabel::native("Preset", "Voreinstellung"), presets().iter().map(|preset| ActionArgOption::new(&preset.id, LocalizedLabel::native(&preset.en, &preset.de))).collect()).default_value(&"balanced")])
            .mutation_command("setIngestParams", param_group_label("setIngestParams"), "settings")
            .command_args("setIngestParams", param_args("setIngestParams"))
            .mutation_command("setFeatureParams", param_group_label("setFeatureParams"), "settings")
            .command_args("setFeatureParams", param_args("setFeatureParams"))
            .mutation_command("setMatchParams", param_group_label("setMatchParams"), "settings")
            .command_args("setMatchParams", param_args("setMatchParams"))
            .mutation_command("setSfmParams", param_group_label("setSfmParams"), "settings")
            .command_args("setSfmParams", param_args("setSfmParams"))
            .mutation_command("setDenseParams", param_group_label("setDenseParams"), "settings")
            .command_args("setDenseParams", param_args("setDenseParams"))
            .mutation_command("setMeshParams", param_group_label("setMeshParams"), "settings")
            .command_args("setMeshParams", param_args("setMeshParams"))
            .mutation_command("setMotionParams", param_group_label("setMotionParams"), "settings")
            .command_args("setMotionParams", param_args("setMotionParams"))
            .mutation_command("setGeoParams", param_group_label("setGeoParams"), "settings")
            .command_args("setGeoParams", param_args("setGeoParams"))
            .mutation_command("resetPlaceholderMesh", LocalizedLabel::native("Reset Placeholder Mesh", "Platzhalter-Netz zurücksetzen"), "document")
            .mutation_command("clearSparse", LocalizedLabel::native("Clear Sparse Cloud", "Dünne Punktwolke löschen"), "document")
            .action_destructive("clearSparse")
            .mutation_command("clearDense", LocalizedLabel::native("Clear Dense Cloud", "Dichte Punktwolke löschen"), "document")
            .action_destructive("clearDense")
            .mutation_command("clearMeshResult", LocalizedLabel::native("Clear Mesh", "Netz löschen"), "document")
            .action_destructive("clearMeshResult")
            .mutation_command("clearTracks", LocalizedLabel::native("Clear Tracks", "Spuren löschen"), "document")
            .action_destructive("clearTracks")
            .mutation_command("clearGeoProducts", LocalizedLabel::native("Clear Geo Products", "Geo-Produkte löschen"), "document")
            .action_destructive("clearGeoProducts")
            .mutation_command("clearResult", LocalizedLabel::native("Clear Result", "Ergebnis löschen"), "document")
            .action_destructive("clearResult")
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::new("setCamera", LocalizedLabel::native("Set Camera", "Kamera festlegen"), ActionKind::View, "camera") })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("setLayerVisibility", LocalizedLabel::native("Set Layer Visibility", "Ebenensichtbarkeit festlegen"), ActionKind::View) })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("setMeshEdit", LocalizedLabel::native("Set Mesh Edit", "Netzbearbeitung festlegen"), ActionKind::View) })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("setDisplayMode", LocalizedLabel::native("Set Display Mode", "Darstellung festlegen"), ActionKind::View) })
            .command_args("setDisplayMode", vec![ActionArgDef::select("display", LocalizedLabel::native("Display", "Darstellung"), RemodelingDisplay::ALL.into_iter().map(|display| ActionArgOption::new(display.word(), LocalizedLabel::native(display.names().0, display.names().1))).collect())])
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("worldPick", LocalizedLabel::native("Pick in the Model View", "In der Modellansicht wählen"), ActionKind::View) })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("previousCamera", LocalizedLabel::native("Previous Camera", "Vorherige Kamera"), ActionKind::View) })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("nextCamera", LocalizedLabel::native("Next Camera", "Nächste Kamera"), ActionKind::View) })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("viewCamera", LocalizedLabel::native("View from Camera", "Aus der Kamera ansehen"), ActionKind::View) })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("faceSelection", LocalizedLabel::native("Edit Face Selection", "Flächenauswahl bearbeiten"), ActionKind::View) })
            .command_args("faceSelection", vec![ActionArgDef::select("verb", LocalizedLabel::native("Step", "Schritt"), vec![ActionArgOption::new("delete", LocalizedLabel::native("Delete selected faces", "Ausgewählte Flächen löschen")), ActionArgOption::new("grow", LocalizedLabel::native("Grow selection", "Auswahl erweitern")), ActionArgOption::new("connected", LocalizedLabel::native("Select connected part", "Zusammenhängendes Teil wählen")), ActionArgOption::new("invert", LocalizedLabel::native("Invert selection", "Auswahl umkehren")), ActionArgOption::new("all", LocalizedLabel::native("Select all faces", "Alle Flächen wählen")), ActionArgOption::new("clear", LocalizedLabel::native("Clear selection", "Auswahl aufheben")), ActionArgOption::new("cancel", LocalizedLabel::native("Cancel pending edit", "Ausstehende Änderung abbrechen"))]).required()])
            .keybinding_with_args("escape", "faceSelection", semio_framework_value::DslValue::object([("verb".to_string(), semio_framework_value::DslValue::String("cancel".to_string()))]))
            .keybinding_with_args("delete", "faceSelection", semio_framework_value::DslValue::object([("verb".to_string(), semio_framework_value::DslValue::String("delete".to_string()))]))
            .keybinding_with_args("backspace", "faceSelection", semio_framework_value::DslValue::object([("verb".to_string(), semio_framework_value::DslValue::String("delete".to_string()))]))
            .keybinding_with_args("shift+g", "faceSelection", semio_framework_value::DslValue::object([("verb".to_string(), semio_framework_value::DslValue::String("grow".to_string()))]))
            .keybinding_with_args("l", "faceSelection", semio_framework_value::DslValue::object([("verb".to_string(), semio_framework_value::DslValue::String("connected".to_string()))]))
            .keybinding_with_args("mod+i", "faceSelection", semio_framework_value::DslValue::object([("verb".to_string(), semio_framework_value::DslValue::String("invert".to_string()))]))
            .keybinding_with_args("mod+a", "faceSelection", semio_framework_value::DslValue::object([("verb".to_string(), semio_framework_value::DslValue::String("all".to_string()))]))
            .keybinding_with_args("alt+a", "faceSelection", semio_framework_value::DslValue::object([("verb".to_string(), semio_framework_value::DslValue::String("clear".to_string()))]))
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("worldPointerDown", LocalizedLabel::native("Pointer Down", "Zeiger gedrückt"), ActionKind::View) })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("worldPointerMove", LocalizedLabel::native("Pointer Move", "Zeiger bewegt"), ActionKind::View) })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("worldPointerUp", LocalizedLabel::native("Pointer Up", "Zeiger losgelassen"), ActionKind::View) })
            .keybinding("[", "previousCamera")
            .keybinding("]", "nextCamera")
            .keybinding("shift+c", "viewCamera")
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("setInspection", LocalizedLabel::native("Choose What to Inspect", "Prüfansicht wählen"), ActionKind::View) })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("alignTool", LocalizedLabel::native("Choose Alignment Tool", "Ausrichtwerkzeug wählen"), ActionKind::View) })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("worldToolPick", LocalizedLabel::native("Pick a Point on the Mesh", "Punkt auf dem Netz wählen"), ActionKind::Mutation) })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("alignScale", LocalizedLabel::native("Set Scale from Picked Points", "Maßstab aus gewählten Punkten"), ActionKind::Mutation) })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("setExportOption", LocalizedLabel::native("Choose an Export Option", "Exportoption wählen"), ActionKind::View) })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("alignUnit", LocalizedLabel::native("Set Distance Unit", "Abstandseinheit festlegen"), ActionKind::View) })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("alignGround", LocalizedLabel::native("Detect Ground", "Boden erkennen"), ActionKind::Mutation) })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("resetPlacement", LocalizedLabel::native("Reset Scale and Position", "Maßstab und Lage zurücksetzen"), ActionKind::Mutation) })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("setPlacement", LocalizedLabel::native("Type Scale, Position or Rotation", "Maßstab, Lage oder Drehung eingeben"), ActionKind::Mutation) })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("proposeRegion", LocalizedLabel::native("Propose Region", "Arbeitsbereich vorschlagen"), ActionKind::Mutation) })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("clearRegion", LocalizedLabel::native("Remove Region", "Arbeitsbereich entfernen"), ActionKind::Mutation) })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("setRegion", LocalizedLabel::native("Type Region Values", "Arbeitsbereich eingeben"), ActionKind::Mutation) })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("relocateTargetVolume", LocalizedLabel::native("Move Region", "Arbeitsbereich verschieben"), ActionKind::Mutation) })
            .command_args("alignScale", vec![ActionArgDef::with_schema("distance", LocalizedLabel::native("Distance", "Abstand"), ArgSchema::number(Some(0.0), None, None, false))])
            .command_args("setPlacement", value_args(&["scale", "x", "y", "z", "rx", "ry", "rz"]))
            .command_args("setRegion", value_args(&["cx", "cy", "cz", "wx", "wy", "wz", "rx", "ry", "rz"]))
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("setFrameCursor", LocalizedLabel::native("Set Frame Cursor", "Bildzeiger festlegen"), ActionKind::View) })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("playFrames", LocalizedLabel::native("Play or Pause Frames", "Bilder abspielen oder anhalten"), ActionKind::View) })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("setReportTable", LocalizedLabel::native("Set Report Table", "Berichtstabelle festlegen"), ActionKind::View) })
            .command(semio_plugin::CommandDefinition::new("importModel", LocalizedLabel::native("Import Model…", "Modell importieren…"), "transfer", "hard-drive", ActionKind::Shell))
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("importModelFile", LocalizedLabel::native("Import Model File", "Modelldatei importieren"), ActionKind::Mutation) })
            .command(semio_plugin::CommandDefinition::bounded_catalog("exportModel", LocalizedLabel::native("Export As…", "Exportieren als…"), "transfer", ActionKind::Shell))
            .command_args("exportModel", vec![ActionArgDef::select(
                "format",
                LocalizedLabel::native("Format", "Format"),
                semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::exchange::exchange_export_formats().map(|format| ActionArgOption::new(format.id, LocalizedLabel::native(format.label, format.label))).chain(std::iter::once(ActionArgOption::new(export_model::ORIGINAL_ASSEMBLY_FORMAT, LocalizedLabel::native(export_model::ORIGINAL_ASSEMBLY_EN, export_model::ORIGINAL_ASSEMBLY_DE)))).collect(),
            )
            .default_value(&"glb")])
            .command(semio_plugin::CommandDefinition::bounded_catalog("exportQcReport", LocalizedLabel::native("Export QC Report", "QC-Bericht exportieren"), "transfer", ActionKind::Shell))
            .command(semio_plugin::CommandDefinition::bounded_catalog("exportMeshFile", LocalizedLabel::native("Export Mesh File", "Netzdatei exportieren"), "transfer", ActionKind::Shell))
            .command_args("exportMeshFile", mesh_file_args())
            .utility(UtilityDefinition { category: Some(UtilityCategory::Selection), ..UtilityDefinition::new("select", LocalizedLabel::native("Select", "Auswählen"), "mouse-pointer-2") })
            .utility(UtilityDefinition { category: Some(UtilityCategory::Selection), ..UtilityDefinition::new("selectMarquee", LocalizedLabel::native("Select faces", "Flächen wählen"), "square-dashed") })
            .utility(UtilityDefinition { category: Some(UtilityCategory::Selection), ..UtilityDefinition::new("selectLasso", LocalizedLabel::native("Lasso faces", "Flächen mit Lasso wählen"), "lasso") })
            .utility(UtilityDefinition { category: Some(UtilityCategory::Utilities), ..UtilityDefinition::new("sculpt", LocalizedLabel::native("Sculpt", "Formen"), "paintbrush") })
            .utility(UtilityDefinition { category: Some(UtilityCategory::Utilities), ..UtilityDefinition::new("measure", LocalizedLabel::native("Measure", "Messen"), "scaling") })
            .utility(UtilityDefinition { category: Some(UtilityCategory::Utilities), ..UtilityDefinition::new("gcpPlace", LocalizedLabel::native("Place GCP", "Passpunkt setzen"), "crosshair") })
            .command(semio_plugin::CommandDefinition::new("setActiveExample", LocalizedLabel::native("Load Example", "Beispiel laden"), "document", "panel-left", ActionKind::Mutation))
            .action_destructive("setActiveExample")
            .command_args("setActiveExample", vec![ActionArgDef::select(
                "exampleId",
                LocalizedLabel::native("Example", "Beispiel"),
                semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::examples::REMODELING_EXAMPLES.iter().map(|example| ActionArgOption::new(example.id, semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::examples::example_label(example))).collect(),
            )
            .default_value(&semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::examples::REMODELING_EXAMPLE_BOOT_ID)])
            .action_interactive_job("importFrames", InteractiveJobClassification::Migrated)
            .action_interactive_job("importFramePayload", InteractiveJobClassification::Migrated)
            .action_interactive_job("importVideo", InteractiveJobClassification::Migrated)
            .action_interactive_job("importVideoFramePayload", InteractiveJobClassification::Migrated)
            .action_interactive_job("importVideoDone", InteractiveJobClassification::Migrated)
            .action_interactive_job("importVideoBytesPayload", InteractiveJobClassification::Migrated)
            .action_interactive_job("importAbort", InteractiveJobClassification::Migrated)
            .action_interactive_job("importModel", InteractiveJobClassification::Migrated)
            .action_interactive_job("importModelFile", InteractiveJobClassification::Migrated)
            .action_interactive_job("exportModel", InteractiveJobClassification::Migrated)
            .action_interactive_job("addStream", InteractiveJobClassification::Migrated)
            .action_interactive_job("removeStream", InteractiveJobClassification::Migrated)
            .action_interactive_job("prepareGalleryPreview", InteractiveJobClassification::Migrated)
            .action_interactive_job("setCameraPoseMode", InteractiveJobClassification::Migrated)
            .action_interactive_job("setCameraPosition", InteractiveJobClassification::Migrated)
            .action_interactive_job("togglePhoto", InteractiveJobClassification::Migrated)
            .action_interactive_job("removePhoto", InteractiveJobClassification::Migrated)
            .action_interactive_job("setStreamSync", InteractiveJobClassification::Migrated)
            .action_interactive_job("editCalibration", InteractiveJobClassification::Migrated)
            .action_interactive_job("calibrateCameras", InteractiveJobClassification::Migrated)
            .action_interactive_job("addGcp", InteractiveJobClassification::Migrated)
            .action_interactive_job("removeGcp", InteractiveJobClassification::Migrated)
            .action_interactive_job("placeGcpObservation", InteractiveJobClassification::Migrated)
            .action_interactive_job("setIngestParams", InteractiveJobClassification::Migrated)
            .action_interactive_job("setFeatureParams", InteractiveJobClassification::Migrated)
            .action_interactive_job("setMatchParams", InteractiveJobClassification::Migrated)
            .action_interactive_job("setSfmParams", InteractiveJobClassification::Migrated)
            .action_interactive_job("setDenseParams", InteractiveJobClassification::Migrated)
            .action_interactive_job("setMeshParams", InteractiveJobClassification::Migrated)
            .action_interactive_job("setMotionParams", InteractiveJobClassification::Migrated)
            .action_interactive_job("setGeoParams", InteractiveJobClassification::Migrated)
            .action_interactive_job("resetPlaceholderMesh", InteractiveJobClassification::Migrated)
            .action_destructive("resetPlaceholderMesh")
            .action_interactive_job("clearSparse", InteractiveJobClassification::Migrated)
            .action_interactive_job("clearDense", InteractiveJobClassification::Migrated)
            .action_interactive_job("clearMeshResult", InteractiveJobClassification::Migrated)
            .action_interactive_job("clearTracks", InteractiveJobClassification::Migrated)
            .action_interactive_job("clearGeoProducts", InteractiveJobClassification::Migrated)
            .action_interactive_job("clearResult", InteractiveJobClassification::Migrated)
            .action_interactive_job("setCamera", InteractiveJobClassification::Migrated)
            .action_interactive_job("setLayerVisibility", InteractiveJobClassification::Migrated)
            .action_interactive_job("setInspection", InteractiveJobClassification::Migrated)
            .action_interactive_job("faceSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("worldPointerDown", InteractiveJobClassification::Migrated)
            .action_interactive_job("worldPointerMove", InteractiveJobClassification::Migrated)
            .action_interactive_job("worldPointerUp", InteractiveJobClassification::Migrated)
            .action_interactive_job("setFrameCursor", InteractiveJobClassification::Migrated)
            .action_interactive_job("setReportTable", InteractiveJobClassification::Migrated)
            .action_interactive_job("setDisplayMode", InteractiveJobClassification::Migrated)
            .action_interactive_job("worldPick", InteractiveJobClassification::Migrated)
            .action_interactive_job("previousCamera", InteractiveJobClassification::Migrated)
            .action_interactive_job("nextCamera", InteractiveJobClassification::Migrated)
            .action_interactive_job("viewCamera", InteractiveJobClassification::Migrated)
            .action_interactive_job("playFrames", InteractiveJobClassification::Migrated)
            .action_interactive_job("applyPreset", InteractiveJobClassification::Migrated)
            .action_interactive_job("setMeshEdit", InteractiveJobClassification::Migrated)
            .action_interactive_job("exportQcReport", InteractiveJobClassification::Migrated)
            .action_interactive_job("exportMeshFile", InteractiveJobClassification::Migrated)
            .action_interactive_job("setActiveExample", InteractiveJobClassification::Migrated)
            .action_interactive_job("alignTool", InteractiveJobClassification::Migrated)
            .action_interactive_job("worldToolPick", InteractiveJobClassification::Migrated)
            .action_interactive_job("alignScale", InteractiveJobClassification::Migrated)
            .action_interactive_job("alignUnit", InteractiveJobClassification::Migrated)
            .action_interactive_job("setExportOption", InteractiveJobClassification::Migrated)
            .action_interactive_job("alignGround", InteractiveJobClassification::Migrated)
            .action_interactive_job("resetPlacement", InteractiveJobClassification::Migrated)
            .action_interactive_job("setPlacement", InteractiveJobClassification::Migrated)
            .action_interactive_job("proposeRegion", InteractiveJobClassification::Migrated)
            .action_interactive_job("clearRegion", InteractiveJobClassification::Migrated)
            .action_interactive_job("setRegion", InteractiveJobClassification::Migrated)
            .action_interactive_job("relocateTargetVolume", InteractiveJobClassification::Migrated)
            .io(remodeling_io())
            .action_describe("importFrames", LocalizedLabel::native("Opens the host's file picker for PNG or JPEG images and videos; every chosen file is imported as frames for the reconstruction.", "Öffnet die Dateiauswahl des Hosts für PNG- oder JPEG-Bilder und Videos; jede gewählte Datei wird als Einzelbilder für die Rekonstruktion importiert."))
            .action_describe("importFramePayload", LocalizedLabel::native("Adds one image (name and data-URL payload) as a frame; the first image of a batch starts a new image-sequence stream, later ones join it.", "Fügt ein Bild (Name und Data-URL-Inhalt) als Einzelbild hinzu; das erste Bild eines Stapels beginnt einen neuen Bildsequenz-Stream, weitere schließen sich an."))
            .action_describe("importModel", LocalizedLabel::native("Opens the host's file picker for a 3D model or a remodeling document.", "Öffnet die Dateiauswahl des Hosts für ein 3D-Modell oder ein Remodeling-Dokument."))
            .action_describe("importModelFile", LocalizedLabel::native("Makes the mesh or points of an opened or dropped model file the document's result, or loads a JSON or DSL document.", "Macht Netz oder Punkte einer geöffneten oder abgelegten Modelldatei zum Ergebnis des Dokuments, oder lädt ein JSON- oder DSL-Dokument."))
            .action_describe("exportModel", LocalizedLabel::native("Downloads the document in the chosen format and names what that format cannot hold.", "Lädt das Dokument im gewählten Format herunter und nennt, was das Format nicht aufnehmen kann."))
            .action_describe("importVideo", LocalizedLabel::native("Opens the host's video picker; the chosen video is sampled into frames according to the ingest parameters (stride, frame limit, downscaling).", "Öffnet die Videoauswahl des Hosts; das gewählte Video wird gemäß den Ingest-Parametern (Schrittweite, Bildgrenze, Verkleinerung) in Einzelbilder zerlegt."))
            .action_describe("importVideoFramePayload", LocalizedLabel::native("Adds one sampled video frame (data URL) to the current video stream, skipping frames too blurry for the ingest sharpness threshold.", "Fügt dem aktuellen Video-Stream ein abgetastetes Videobild (Data-URL) hinzu und überspringt Bilder, die für die Schärfeschwelle des Ingests zu unscharf sind."))
            .action_describe("importAbort", LocalizedLabel::native("Reverts the import that is still streaming frames into the last stream, leaving no edit, no history row and no trace.", "Verwirft den Import, der noch Bilder in den letzten Stream streamt, ohne Bearbeitung, Verlaufszeile oder Spur."))
            .action_describe("importVideoDone", LocalizedLabel::native("Records the imported video's source metadata (name, duration, frame count, size and codec) on the last stream once sampling has finished.", "Hält nach Abschluss der Abtastung die Quelldaten des importierten Videos (Name, Dauer, Bildanzahl, Größe und Codec) am letzten Stream fest."))
            .action_describe("importVideoBytesPayload", LocalizedLabel::native("Imports a whole video file as bytes when the host cannot sample frames itself; the plugin decodes and samples it.", "Importiert eine ganze Videodatei als Bytes, wenn der Host keine Einzelbilder abtasten kann; das Plugin dekodiert und tastet sie selbst ab."))
            .action_describe("addStream", LocalizedLabel::native("Adds an empty media stream (image sequence or video) with the given name, optionally bound to a calibrated camera by id.", "Fügt einen leeren Medien-Stream (Bildsequenz oder Video) mit dem angegebenen Namen hinzu, optional an eine kalibrierte Kamera gebunden."))
            .action_describe("removeStream", LocalizedLabel::native("Removes one media stream by id together with all of its frames.", "Entfernt einen Medien-Stream anhand seiner Id samt aller seiner Einzelbilder."))
            .action_describe("setCameraPoseMode", LocalizedLabel::native("Initialize or clear the camera pose prior.", "Die Kamerapose-Vorgabe initialisieren oder entfernen."))
            .action_describe("setCameraPosition", LocalizedLabel::native("Constrains this camera position in the next reconstruction.", "Legt diese Kameraposition für die nächste Rekonstruktion fest."))
            .action_describe("togglePhoto", LocalizedLabel::native("Leaves one photo out of the next run, or takes it back in.", "Lässt ein Foto beim nächsten Lauf aus oder nimmt es wieder auf."))
            .action_describe("removePhoto", LocalizedLabel::native("Removes one photo from its stream.", "Entfernt ein Foto aus seinem Stream."))
            .action_describe("setStreamSync", LocalizedLabel::native("Sets one stream's time offset in milliseconds. You type the value; nothing measures it, and motion tracking follows each stream on its own.", "Legt den Zeitversatz eines Streams in Millisekunden fest. Den Wert geben Sie ein; nichts misst ihn, und die Bewegungsverfolgung betrachtet jeden Stream einzeln."))
            .action_describe("editCalibration", LocalizedLabel::native("Sets the intrinsics of one camera: model, focal lengths fx and fy, principal point cx and cy, skew, radial k1 to k3 and tangential p1 and p2 distortion, and whether it is locked.", "Legt die inneren Parameter einer Kamera fest: Modell, Brennweiten fx und fy, Hauptpunkt cx und cy, Scherung, radiale Verzeichnung k1 bis k3, tangentiale p1 und p2 und ob sie gesperrt ist."))
            .action_describe("calibrateCameras", LocalizedLabel::native("Writes the focal length, principal point and distortion the last reconstruction measured into the cameras that are not locked. A camera without a measurement gets default intrinsics guessed from the size of its first frame, which the next reconstruction refines.", "Schreibt Brennweite, Hauptpunkt und Verzeichnung, die die letzte Rekonstruktion gemessen hat, in die nicht gesperrten Kameras. Eine Kamera ohne Messung erhält aus der Größe ihres ersten Bildes geschätzte Standard-Intrinsik, die die nächste Rekonstruktion verfeinert."))
            .action_describe("addGcp", LocalizedLabel::native("Adds a ground control point with a name and known world coordinates X, Y and Z for georeferencing the reconstruction.", "Fügt einen Passpunkt mit Namen und bekannten Weltkoordinaten X, Y und Z zur Georeferenzierung der Rekonstruktion hinzu."))
            .action_describe("removeGcp", LocalizedLabel::native("Removes one ground control point by id from the reconstruction.", "Entfernt einen Passpunkt anhand seiner Id aus der Rekonstruktion."))
            .action_describe("placeGcpObservation", LocalizedLabel::native("Marks where a ground control point appears in one frame of a stream, at pixel x and y.", "Markiert, wo ein Passpunkt in einem Einzelbild eines Streams erscheint, an Pixel x und y."))
            .action_describe("setIngestParams", LocalizedLabel::native("Changes only the filled fields. Sets how frames are ingested: sampling stride, maximum frame count, downscaling of the long edge in pixels and the minimum sharpness a frame needs.", "Ändert nur die ausgefüllten Felder. Legt fest, wie Einzelbilder aufgenommen werden: Abtastschrittweite, maximale Bildanzahl, Verkleinerung der langen Kante in Pixeln und die nötige Mindestschärfe."))
            .action_describe("setFeatureParams", LocalizedLabel::native("Sets the feature detection parameters: detector, target feature count, octaves and edge threshold.", "Legt die Parameter der Merkmalserkennung fest: Detektor, angestrebte Merkmalsanzahl, Oktaven und Kantenschwelle."))
            .action_describe("setMatchParams", LocalizedLabel::native("Sets the feature matching parameters: ratio test, cross check, sequential window, maximum pairs per frame and loop closure.", "Legt die Parameter der Merkmalszuordnung fest: Verhältnistest, Kreuzprüfung, sequenzielles Fenster, maximale Paare pro Bild und Schleifenschluss."))
            .action_describe("setSfmParams", LocalizedLabel::native("Sets the structure-from-motion parameters: RANSAC iterations and threshold, minimum track length, bundle adjustment iterations and the robust loss with its Huber delta.", "Legt die Structure-from-Motion-Parameter fest: RANSAC-Iterationen und -Schwelle, minimale Spurlänge, Iterationen der Bündelausgleichung und die robuste Verlustfunktion mit Huber-Delta."))
            .action_describe("setDenseParams", LocalizedLabel::native("Sets the dense reconstruction parameters: resolution, window radius, minimum view consistency, confidence threshold and maximum point count.", "Legt die Parameter der dichten Rekonstruktion fest: Auflösung, Fensterradius, minimale Ansichtskonsistenz, Konfidenzschwelle und maximale Punktanzahl."))
            .action_describe("setMeshParams", LocalizedLabel::native("Sets the meshing parameters: TSDF voxel size and truncation, target triangle count, smoothing, texturing and texture size, watertightness, hole filling and self-intersection check.", "Legt die Vernetzungsparameter fest: TSDF-Voxelgröße und -Abschneidung, angestrebte Dreieckszahl, Glättung, Texturierung und Texturgröße, Wasserdichtheit, Lochfüllung und Selbstschnittprüfung."))
            .action_describe("setMotionParams", LocalizedLabel::native("Sets the motion tracking parameters: whether tracking runs, maximum tracks, window size, minimum track quality and minimum track length in frames.", "Legt die Parameter der Bewegungsverfolgung fest: ob verfolgt wird, maximale Spuren, Fenstergröße, minimale Spurqualität und minimale Spurlänge in Bildern."))
            .action_describe("worldPointerDown", LocalizedLabel::native("Starts a face selection gesture in the Model window.", "Beginnt eine Flächenauswahl im Modellfenster."))
            .action_audience("worldPointerDown", semio_plugin::CapabilityAudience::Input)
            .action_describe("worldPointerMove", LocalizedLabel::native("Extends the face selection gesture.", "Erweitert die Geste der Flächenauswahl."))
            .action_audience("worldPointerMove", semio_plugin::CapabilityAudience::Input)
            .action_describe("worldPointerUp", LocalizedLabel::native("Ends the gesture and selects the faces it covers; Shift adds, Ctrl removes.", "Beendet die Geste und wählt die überdeckten Flächen; Umschalt fügt hinzu, Strg entfernt."))
            .action_audience("worldPointerUp", semio_plugin::CapabilityAudience::Input)
            .action_describe("faceSelection", LocalizedLabel::native("Acts on the faces picked in the Model window: verb delete removes them as one undoable mesh edit, grow adds the neighbouring faces, connected adds the rest of the touched parts, invert picks exactly the other faces.", "Wirkt auf die im Modellfenster gewählten Flächen: der Schritt delete entfernt sie als eine rückgängig machbare Netzbearbeitung, grow nimmt die Nachbarflächen hinzu, connected den Rest der berührten Teile, invert wählt genau die anderen Flächen."))
            .action_describe("setInspection", LocalizedLabel::native("Chooses what the windows inspect, given as field and value: the point colouring (photo, error, views), the frame picture (photo, depth, confidence, matches), the matched pair or the match looked at closely.", "Wählt, was die Fenster prüfen, als Feld und Wert: die Punktfärbung (photo, error, views), das Bild (photo, depth, confidence, matches), das Bildpaar oder die näher betrachtete Zuordnung."))
            .action_describe("setMeshEdit", LocalizedLabel::native("Sets one setting of the mesh editing tool: the operation (simplify, smooth, fill holes, remove small parts, keep the largest part, flip normals, crop to the region) or one of its values, given as field and value.", "Legt eine Einstellung der Netzbearbeitung fest: den Vorgang (vereinfachen, glätten, Löcher schließen, kleine Teile entfernen, größtes Teil behalten, Normalen umkehren, auf den Arbeitsbereich zuschneiden) oder einen seiner Werte, als Feld und Wert."))
            .action_describe("applyPreset", LocalizedLabel::native("Sets several parameters at once for a fast preview, a balanced or a detailed result; one undo restores them.", "Setzt mehrere Parameter auf einmal für eine schnelle Vorschau, ein ausgewogenes oder ein detailliertes Ergebnis; ein Rückgängig stellt sie wieder her."))
            .action_describe("setGeoParams", LocalizedLabel::native("Sets the georeferencing parameters: whether geo products are made and the DSM cell size.", "Legt die Georeferenzierungsparameter fest: ob Geoprodukte entstehen und die DOM-Zellgröße."))
            .action_describe("resetPlaceholderMesh", LocalizedLabel::native("Replaces the reconstructed mesh with the built-in placeholder mesh; the previous mesh result is discarded.", "Ersetzt das rekonstruierte Netz durch das eingebaute Platzhalternetz; das bisherige Netzergebnis wird verworfen."))
            .action_describe("clearSparse", LocalizedLabel::native("Discards the sparse point cloud of the reconstruction.", "Verwirft die dünne Punktwolke der Rekonstruktion."))
            .action_describe("clearDense", LocalizedLabel::native("Discards the dense point cloud of the reconstruction.", "Verwirft die dichte Punktwolke der Rekonstruktion."))
            .action_describe("clearMeshResult", LocalizedLabel::native("Discards the reconstructed mesh, leaving the point clouds and other results in place.", "Verwirft das rekonstruierte Netz; Punktwolken und übrige Ergebnisse bleiben erhalten."))
            .action_describe("clearTracks", LocalizedLabel::native("Discards every motion track of the reconstruction.", "Verwirft alle Bewegungsspuren der Rekonstruktion."))
            .action_describe("clearGeoProducts", LocalizedLabel::native("Discards the georeferenced products (surface and terrain models and orthophoto) of the reconstruction.", "Verwirft die georeferenzierten Produkte (Oberflächen- und Geländemodell sowie Orthofoto) der Rekonstruktion."))
            .action_describe("clearResult", LocalizedLabel::native("Discards every reconstruction result at once: mesh, sparse and dense clouds, camera trajectory, tracks, geo products and QC report.", "Verwirft alle Rekonstruktionsergebnisse auf einmal: Netz, dünne und dichte Punktwolke, Kameratrajektorie, Spuren, Geoprodukte und QS-Bericht."))
            .action_describe("exportQcReport", LocalizedLabel::native("Writes the reconstruction's quality-control report to a downloaded remodeling-qc-report.json file on the user's machine; without a report nothing happens.", "Schreibt den Qualitätsbericht der Rekonstruktion in eine heruntergeladene Datei remodeling-qc-report.json auf dem Rechner des Nutzers; ohne Bericht geschieht nichts."))
            .action_describe("exportMeshFile", LocalizedLabel::native("Downloads the reconstructed mesh as an OBJ zip, binary STL, PLY mesh, 3MF, GLB or USDZ file, the point cloud as PLY or LAS (Z up only), or the camera positions and sparse points as a COLMAP zip, in the chosen unit, up axis and texture size; runs in the background and can be cancelled.", "Lädt das rekonstruierte Netz als OBJ-Zip, binäre STL-, PLY-Netz-, 3MF-, GLB- oder USDZ-Datei, die Punktwolke als PLY oder LAS (nur Z oben) oder die Kamerapositionen und dünnen Punkte als COLMAP-Zip in der gewählten Einheit, Hochachse und Texturgröße herunter; läuft im Hintergrund und kann abgebrochen werden."))
            .action_describe("previousCamera", LocalizedLabel::native("Selects the recovered camera before the selected one in capture order; the Model window shows its frame.", "Wählt die rekonstruierte Kamera vor der gewählten in Aufnahmereihenfolge; das Modellfenster zeigt ihr Bild."))
            .action_describe("nextCamera", LocalizedLabel::native("Selects the recovered camera after the selected one in capture order; the Model window shows its frame.", "Wählt die rekonstruierte Kamera nach der gewählten in Aufnahmereihenfolge; das Modellfenster zeigt ihr Bild."))
            .action_describe("viewCamera", LocalizedLabel::native("Looks through the selected recovered camera, or returns to the free view; selects the first camera when none is selected.", "Blickt durch die gewählte rekonstruierte Kamera oder kehrt zur freien Ansicht zurück; ohne Auswahl wird die erste Kamera gewählt."))
            .action_describe("setActiveExample", LocalizedLabel::native("Loads one of the plugin's bundled remodeling examples (streams, calibration and parameters) into the document, replacing what differs, by example id.", "Lädt eines der mitgelieferten Remodeling-Beispiele (Streams, Kalibrierung und Parameter) in das Dokument und ersetzt Abweichendes, anhand der Beispiel-Id."))
            .action_describe("alignTool", LocalizedLabel::native("Chooses what the next clicks in the Model view set: scale, ground, origin or region handles; choosing it again cancels.", "Wählt, was die nächsten Klicks in der Modellansicht festlegen: Maßstab, Boden, Ursprung oder Griffe des Arbeitsbereichs; erneutes Wählen bricht ab."))
            .action_describe("worldToolPick", LocalizedLabel::native("Takes a point clicked on the mesh for the active alignment tool.", "Übernimmt einen auf dem Netz angeklickten Punkt für das aktive Ausrichtwerkzeug."))
            .action_describe("alignScale", LocalizedLabel::native("Scales the model so that the two picked points are the typed distance apart.", "Skaliert das Modell so, dass die zwei gewählten Punkte den eingegebenen Abstand haben."))
            .action_describe("setExportOption", LocalizedLabel::native("Chooses the unit, up axis or texture size the rows of the Export panel use.", "Wählt Einheit, Hochachse oder Texturgröße für die Zeilen des Export-Panels."))
            .action_describe("alignUnit", LocalizedLabel::native("Chooses the unit of the typed distance: metres, centimetres or millimetres.", "Wählt die Einheit des eingegebenen Abstands: Meter, Zentimeter oder Millimeter."))
            .action_describe("alignGround", LocalizedLabel::native("Turns and moves the model so the dominant plane below the cameras is the ground.", "Dreht und verschiebt das Modell, sodass die größte Ebene unter den Kameras der Boden ist."))
            .action_describe("resetPlacement", LocalizedLabel::native("Returns the model to where the reconstruction put it.", "Setzt das Modell dorthin zurück, wo die Rekonstruktion es abgelegt hat."))
            .action_describe("setPlacement", LocalizedLabel::native("Sets one value of the placement: scale, x, y, z in metres or rx, ry, rz in degrees.", "Setzt einen Wert der Lage: scale, x, y, z in Metern oder rx, ry, rz in Grad."))
            .action_describe("proposeRegion", LocalizedLabel::native("Fits a box around the sparse cloud without stray points.", "Legt einen Quader um die dünne Punktwolke ohne Ausreißer."))
            .action_describe("clearRegion", LocalizedLabel::native("Removes the region so the whole scene is used.", "Entfernt den Arbeitsbereich, sodass die ganze Szene verwendet wird."))
            .action_describe("setRegion", LocalizedLabel::native("Sets one value of the region box: centre cx, cy, cz and size wx, wy, wz in metres or rotation rx, ry, rz in degrees.", "Setzt einen Wert des Arbeitsbereichs: Mitte cx, cy, cz und Größe wx, wy, wz in Metern oder Drehung rx, ry, rz in Grad."))
            .action_describe("relocateTargetVolume", LocalizedLabel::native("Moves, turns or resizes the region box by its handles.", "Verschiebt, dreht oder skaliert den Arbeitsbereich an seinen Griffen."))
            .build_definition()
}
//#endregion 🔖️Manifest
