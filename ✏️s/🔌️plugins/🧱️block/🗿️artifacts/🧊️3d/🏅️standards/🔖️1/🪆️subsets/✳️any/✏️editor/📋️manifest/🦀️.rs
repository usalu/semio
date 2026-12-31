//! 📋️ Manifest: `create_block3d_app` and the manifest stitch.

use super::*;
use semio_s_artifact_block_3d_editor_modes::BLOCK3D_UTILITY_SURFACE_BRUSH;

//#region 🔖️Manifest
pub fn create_block3d_app() -> semio_plugin::AppDefinition {
    let mut definition = Editor::builder(BLOCK3D_DIALECT)
        .document(["semio", "block", "3d"])
        .artifact_kind(artifact_kind())
        .artifact_kind(semio_s_plugin_block_catalog::artifact_kind())
        .icon_id("box")
        .mode_def(edit_mode::definition())
        .default_mode_id(edit_mode::BLOCK3D_PLAY_MODE_EDIT)
        .window_kind_def(world::definition())
        .utility(UtilityDefinition::new(BLOCK3D_UTILITY_SELECT, LocalizedLabel::native("Select", "Auswählen"), "mouse-pointer"))
        .utility(UtilityDefinition::new(BLOCK3D_UTILITY_SURFACE_BRUSH, LocalizedLabel::native("Surface brush", "Flächenpinsel"), "paintbrush"))
        .window_kind_utilities(world::BLOCK3D_WINDOW_WORLD, vec![BLOCK3D_UTILITY_SELECT.into(), BLOCK3D_UTILITY_SURFACE_BRUSH.into()])
        .interaction(InteractionDefinition {
            id: BLOCK3D_INTERACTION_VORTEX.into(),
            label: LocalizedLabel::native("Vortices", "Wirbel"),
            granularities: vec![
                GranularityDefinition { id: BLOCK3D_GRANULARITY_VORTEX.into(), label: LocalizedLabel::native("Vortex", "Wirbel"), icon_id: "circle-dot".into() },
                GranularityDefinition { id: BLOCK3D_GRANULARITY_SURFACE.into(), label: LocalizedLabel::native("Surface", "Fläche"), icon_id: "box".into() },
            ],
            hierarchy: HierarchyProvider::Topology,
            hover: HoverSpec::default(),
            selection: SelectionSpec { modes: vec![SelectionMode::Multiple, SelectionMode::Single], methods: vec![SelectionMethod::Pick], merges: vec![MergeMode::Replace, MergeMode::Additive], transitive: false, broadcast: true },
        })
        .window_kind_interactions(world::BLOCK3D_WINDOW_WORLD, vec![InteractionRef::new(BLOCK3D_INTERACTION_VORTEX)])
        .default_layout(edit_mode::layout())
        .panel_tab_def(document_panel::definition())
        .panel_tab_def(inspection_panel::definition())
        .app_command("patchObjectKind", LocalizedLabel::native("Patch Object Kind", "Objektart bearbeiten"), "document", semio_plugin::ActionKind::Mutation)
        .app_command("addRepresentation", LocalizedLabel::native("Add Representation", "Darstellung hinzufügen"), "document", semio_plugin::ActionKind::Mutation)
        .app_command("removeRepresentation", LocalizedLabel::native("Remove Representation", "Darstellung entfernen"), "document", semio_plugin::ActionKind::Mutation)
        .action_destructive("removeRepresentation")
        .app_command("addVortexKind", LocalizedLabel::native("Add Vortex Kind", "Wirbelart hinzufügen"), "document", semio_plugin::ActionKind::Mutation)
        .app_command("removeVortexKind", LocalizedLabel::native("Remove Vortex Kind", "Wirbelart entfernen"), "document", semio_plugin::ActionKind::Mutation)
        .action_destructive("removeVortexKind")
        .app_command("addVortex", LocalizedLabel::native("Add Vortex", "Wirbel hinzufügen"), "document", semio_plugin::ActionKind::Mutation)
        .app_command("removeVortex", LocalizedLabel::native("Remove Vortex", "Wirbel entfernen"), "document", semio_plugin::ActionKind::Mutation)
        .action_destructive("removeVortex")
        .command(semio_plugin::CommandDefinition::new("setActiveExample", LocalizedLabel::native("Load Example", "Beispiel laden"), "document", "panel-left", semio_plugin::ActionKind::Mutation))
        .action_destructive("setActiveExample")
        .action_destructive("setActiveExample")
        .app_command("edit", LocalizedLabel::native("Replace from JSON", "Aus JSON ersetzen"), "document", semio_plugin::ActionKind::Mutation)
        .view_action("setActiveRepresentation", LocalizedLabel::native("Set Active Representation", "Aktive Darstellung festlegen"))
        .view_action("setWindowRepresentations", LocalizedLabel::native("Set Window Representations", "Fensterdarstellungen festlegen"))
        .view_action("toggleWindowRepresentation", LocalizedLabel::native("Toggle Representation", "Darstellung umschalten"))
        .view_action("setWindowArrangement", LocalizedLabel::native("Set Arrangement", "Anordnung festlegen"))
        .view_action("setWindowSpacing", LocalizedLabel::native("Set Spacing", "Abstand festlegen"))
        .view_action("setBrushVortexKind", LocalizedLabel::native("Set Brush Vortex Kind", "Pinsel-Wirbelart festlegen"))
        .view_action("setBrushRadius", LocalizedLabel::native("Set Brush Radius", "Pinselradius festlegen"))
        .view_action("setBrushFlip", LocalizedLabel::native("Set Brush Flip", "Pinselrichtung umkehren"))
        .view_action("worldSurfaceHover", LocalizedLabel::native("Surface Hover", "Flächenhover"))
        .action_audience("worldSurfaceHover", semio_plugin::CapabilityAudience::Input)
        .view_action("worldSurfaceLeave", LocalizedLabel::native("Surface Leave", "Fläche verlassen"))
        .mutation("worldSurfacePlace", LocalizedLabel::native("Place Vortex", "Wirbel platzieren"))
        .app_command("patchRepresentation", LocalizedLabel::native("Patch Representation", "Darstellung bearbeiten"), "document", semio_plugin::ActionKind::Mutation)
        .action_with(semio_plugin::ActionDefinition::new("setCamera", LocalizedLabel::native("Set Camera", "Kamera festlegen"), semio_plugin::ActionKind::View, "camera"))
        .app_command("deleteSelection", LocalizedLabel::native("Delete Selection", "Auswahl löschen"), "edit", semio_plugin::ActionKind::Mutation)
        .action_destructive("deleteSelection")
        .app_command("duplicateSelection", LocalizedLabel::native("Duplicate Selection", "Auswahl duplizieren"), "edit", semio_plugin::ActionKind::Mutation)
        .app_command("translateSelection", LocalizedLabel::native("Move Selection", "Auswahl verschieben"), "edit", semio_plugin::ActionKind::Mutation)
        .app_command("patchVortex", LocalizedLabel::native("Edit Vortex", "Wirbel bearbeiten"), "document", semio_plugin::ActionKind::Mutation)
        .app_command("rotateSelection", LocalizedLabel::native("Rotate Selection", "Auswahl drehen"), "edit", semio_plugin::ActionKind::Mutation)
        .app_command("dropVortex", LocalizedLabel::native("Place Vortex On Surface", "Wirbel auf Fläche setzen"), "edit", semio_plugin::ActionKind::Mutation)
        .app_command("focusSelection", LocalizedLabel::native("Focus Selection", "Auswahl fokussieren"), "view", semio_plugin::ActionKind::View)
        .app_command("standardView", LocalizedLabel::native("Standard View", "Standardansicht"), "view", semio_plugin::ActionKind::View)
        .command_args("standardView", vec![semio_plugin::ActionArgDef::select("view", LocalizedLabel::native("View", "Ansicht"), [
            ("top", "Top", "Oben"), ("bottom", "Bottom", "Unten"), ("front", "Front", "Vorne"), ("back", "Back", "Hinten"), ("left", "Left", "Links"), ("right", "Right", "Rechts"), ("isometric", "Isometric", "Isometrisch"),
        ].map(|(value, en, de)| semio_plugin::ActionArgOption::new(value, LocalizedLabel::native(en, de))).to_vec()).required()])
        .app_command("patchMetadata", LocalizedLabel::native("Edit Metadata", "Metadaten bearbeiten"), "document", semio_plugin::ActionKind::Mutation)
        .action_interactive_job("rotateSelection", InteractiveJobClassification::Migrated)
        .action_interactive_job("dropVortex", InteractiveJobClassification::Migrated)
        .action_interactive_job("focusSelection", InteractiveJobClassification::Migrated)
        .action_interactive_job("standardView", InteractiveJobClassification::Migrated)
        .action_interactive_job("patchMetadata", InteractiveJobClassification::Migrated)
        .action_audience("dropVortex", semio_plugin::CapabilityAudience::Input)
        .action_describe("rotateSelection", LocalizedLabel::native("Turns the selected vortices about their common centre by an angle around an axis, as one edit.", "Dreht die ausgewählten Wirbel um ihren gemeinsamen Mittelpunkt um einen Winkel um eine Achse, in einem Schritt."))
        .action_describe("dropVortex", LocalizedLabel::native("Places one vortex at a point of the surface, facing along its normal.", "Setzt einen Wirbel auf einen Punkt der Fläche, in Richtung der Normalen."))
        .action_describe("focusSelection", LocalizedLabel::native("Frames the camera on the selected vortices; only the view changes.", "Richtet die Kamera auf die ausgewählten Wirbel aus; nur die Ansicht ändert sich."))
        .action_describe("standardView", LocalizedLabel::native("Looks at the block from the top, bottom, front, back, left, right or isometrically; only the view changes.", "Zeigt den Block von oben, unten, vorne, hinten, links, rechts oder isometrisch; nur die Ansicht ändert sich."))
        .action_describe("patchMetadata", LocalizedLabel::native("Adds, replaces or removes one representation tag, author, attribute, compatibility rule or the meta description.", "Fügt ein Darstellungs-Tag, einen Autor, ein Attribut, eine Kompatibilitätsregel oder die Metabeschreibung hinzu, ersetzt oder entfernt sie."))
        .keybinding("f", "focusSelection")
        .keybinding_with_args("alt+1", "standardView", semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "view": "top" })))
        .keybinding_with_args("alt+2", "standardView", semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "view": "front" })))
        .keybinding_with_args("alt+3", "standardView", semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "view": "right" })))
        .keybinding_with_args("alt+0", "standardView", semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "view": "isometric" })))
        .action_interactive_job("deleteSelection", InteractiveJobClassification::Migrated)
        .action_interactive_job("duplicateSelection", InteractiveJobClassification::Migrated)
        .action_interactive_job("translateSelection", InteractiveJobClassification::Migrated)
        .action_interactive_job("patchVortex", InteractiveJobClassification::Migrated)
        .action_describe("deleteSelection", LocalizedLabel::native("Removes every selected vortex and representation as one edit.", "Entfernt alle ausgewählten Wirbel und Darstellungen in einem Schritt."))
        .action_describe("duplicateSelection", LocalizedLabel::native("Copies every selected vortex and representation and selects the copies.", "Kopiert alle ausgewählten Wirbel und Darstellungen und wählt die Kopien aus."))
        .action_describe("translateSelection", LocalizedLabel::native("Moves the selected vortices by the distances dx, dy and dz.", "Verschiebt die ausgewählten Wirbel um die Strecken dx, dy und dz."))
        .action_describe("patchVortex", LocalizedLabel::native("Sets one field of the selected vortices: kind, label, radius, position, direction, or flips the direction.", "Setzt ein Feld der ausgewählten Wirbel: Art, Bezeichnung, Radius, Position, Richtung, oder kehrt die Richtung um."))
        .keybinding("delete", "deleteSelection")
        .keybinding("backspace", "deleteSelection")
        .keybinding("mod+d", "duplicateSelection")
        .keybinding("shift+a", "addVortex")
        .keybinding_with_args("shift+f", "patchVortex", semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "field": "flip" })))
        .keybinding_with_args("pageup", "translateSelection", semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "dz": 0.05 })))
        .keybinding_with_args("pagedown", "translateSelection", semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "dz": -0.05 })))
        .keybinding("mod+i", "openImportMesh")
        .keybinding("mod+e", "exportSnapshot")
        .action_interactive_job("patchObjectKind", InteractiveJobClassification::Migrated)
        .action_interactive_job("addRepresentation", InteractiveJobClassification::Migrated)
        .action_interactive_job("removeRepresentation", InteractiveJobClassification::Migrated)
        .action_interactive_job("addVortexKind", InteractiveJobClassification::Migrated)
        .action_interactive_job("removeVortexKind", InteractiveJobClassification::Migrated)
        .action_interactive_job("addVortex", InteractiveJobClassification::Migrated)
        .action_interactive_job("removeVortex", InteractiveJobClassification::Migrated)
        .action_interactive_job("setActiveExample", InteractiveJobClassification::Migrated)
        .action_interactive_job("edit", InteractiveJobClassification::Migrated)
        .action_interactive_job("setActiveRepresentation", InteractiveJobClassification::Migrated)
        .action_interactive_job("setWindowRepresentations", InteractiveJobClassification::Migrated)
        .action_interactive_job("toggleWindowRepresentation", InteractiveJobClassification::Migrated)
        .action_interactive_job("setWindowArrangement", InteractiveJobClassification::Migrated)
        .action_interactive_job("setWindowSpacing", InteractiveJobClassification::Migrated)
        .action_interactive_job("setBrushVortexKind", InteractiveJobClassification::Migrated)
        .action_interactive_job("setBrushRadius", InteractiveJobClassification::Migrated)
        .action_interactive_job("setBrushFlip", InteractiveJobClassification::Migrated)
        .action_interactive_job("worldSurfaceHover", InteractiveJobClassification::Migrated)
        .action_interactive_job("worldSurfaceLeave", InteractiveJobClassification::Migrated)
        .action_interactive_job("worldSurfacePlace", InteractiveJobClassification::Migrated)
        .action_interactive_job("setCamera", InteractiveJobClassification::Migrated)
        .action_interactive_job("patchRepresentation", InteractiveJobClassification::Migrated)
        .io(block3d_io())
        .action_describe("patchObjectKind", LocalizedLabel::native("Sets one field of the 3D block's object kind: its name, label, variant, description or icon.", "Setzt ein Feld der Objektart des 3D-Blocks: Name, Bezeichnung, Variante, Beschreibung oder Symbol."))
        .action_describe("addRepresentation", LocalizedLabel::native("Adds a new, empty representation (a named mesh view of the object with tags and level of detail) to the 3D block.", "Fügt dem 3D-Block eine neue, leere Darstellung hinzu (eine benannte Netzansicht des Objekts mit Tags und Detailstufe)."))
        .action_describe("removeRepresentation", LocalizedLabel::native("Removes one representation by id from the 3D block.", "Entfernt eine Darstellung anhand ihrer Id aus dem 3D-Block."))
        .action_describe("addVortexKind", LocalizedLabel::native("Adds a new vortex kind (a named, coloured connection-point type with a default cable kind) to the 3D block.", "Fügt dem 3D-Block eine neue Wirbelart hinzu (einen benannten, farbigen Anschlusspunkttyp mit Standard-Kabelart)."))
        .action_describe("removeVortexKind", LocalizedLabel::native("Removes one vortex kind by id from the 3D block.", "Entfernt eine Wirbelart anhand ihrer Id aus dem 3D-Block."))
        .action_describe("addVortex", LocalizedLabel::native("Adds a new vortex (connection point) of the first vortex kind at the origin, facing up; without any vortex kind nothing happens.", "Fügt einen neuen Wirbel (Anschlusspunkt) der ersten Wirbelart im Ursprung, nach oben gerichtet, hinzu; ohne Wirbelart geschieht nichts."))
        .action_describe("removeVortex", LocalizedLabel::native("Removes one vortex (connection point) by id from the 3D block.", "Entfernt einen Wirbel (Anschlusspunkt) anhand seiner Id aus dem 3D-Block."))
        .action_describe("setActiveExample", LocalizedLabel::native("Loads one of the plugin's bundled 3D block examples (such as the Nakagin capsule or a hexagonal cut-concrete forest piece), replacing what differs, by example id.", "Lädt eines der mitgelieferten 3D-Block-Beispiele (etwa die Nakagin-Kapsel oder ein sechseckiges Betonwald-Teil) und ersetzt Abweichendes, anhand der Beispiel-Id."))
        .action_describe("edit", LocalizedLabel::native("Replaces the whole 3D block document with one parsed from the given JSON text; invalid or identical JSON changes nothing.", "Ersetzt das gesamte 3D-Block-Dokument durch eines aus dem angegebenen JSON-Text; ungültiges oder identisches JSON ändert nichts."))
        .action_describe("setActiveRepresentation", LocalizedLabel::native("Chooses which representation of the 3D block the editor shows and edits, or none; the document is not changed.", "Wählt, welche Darstellung des 3D-Blocks der Editor zeigt und bearbeitet, oder keine; das Dokument ändert sich nicht."))
        .action_describe("setWindowRepresentations", LocalizedLabel::native("Sets which representations one 3D window shows, by window id; only that window's view changes.", "Legt fest, welche Darstellungen ein 3D-Fenster zeigt, anhand der Fenster-Id; nur die Ansicht dieses Fensters ändert sich."))
        .action_describe("toggleWindowRepresentation", LocalizedLabel::native("Shows or hides one representation in one 3D window; only that window's view changes.", "Blendet eine Darstellung in einem 3D-Fenster ein oder aus; nur die Ansicht dieses Fensters ändert sich."))
        .action_describe("setWindowArrangement", LocalizedLabel::native("Sets how one 3D window arranges the representations it shows, in a row or stacked; only the view changes.", "Legt fest, wie ein 3D-Fenster seine Darstellungen anordnet, in einer Reihe oder gestapelt; nur die Ansicht ändert sich."))
        .action_describe("setWindowSpacing", LocalizedLabel::native("Sets the spacing between representations laid out side by side in one 3D window; only the view changes.", "Legt den Abstand zwischen nebeneinander angeordneten Darstellungen in einem 3D-Fenster fest; nur die Ansicht ändert sich."))
        .action_describe("setBrushVortexKind", LocalizedLabel::native("Chooses the vortex kind the placement brush puts onto surfaces; only the editor's brush setting changes.", "Wählt die Wirbelart, die der Platzierungspinsel auf Flächen setzt; nur die Pinseleinstellung des Editors ändert sich."))
        .action_describe("setBrushRadius", LocalizedLabel::native("Sets the radius of the vortex placement brush; only the editor's brush setting changes.", "Legt den Radius des Wirbel-Platzierungspinsels fest; nur die Pinseleinstellung des Editors ändert sich."))
        .action_describe("setBrushFlip", LocalizedLabel::native("Sets whether the placement brush flips the direction of vortices it places; only the brush setting changes.", "Legt fest, ob der Platzierungspinsel die Richtung gesetzter Wirbel umkehrt; nur die Pinseleinstellung ändert sich."))
        .action_describe("patchRepresentation", LocalizedLabel::native("Sets one field of one representation by id: its name, mesh URL, level of detail or description.", "Setzt ein Feld einer Darstellung anhand ihrer Id: Name, Netz-URL, Detailstufe oder Beschreibung."))
        .action_audience("worldSurfaceLeave", semio_plugin::CapabilityAudience::Input)
        .action_audience("worldSurfacePlace", semio_plugin::CapabilityAudience::Input)
        .action_audience("setCamera", semio_plugin::CapabilityAudience::Chrome)
        .app_command("exportSnapshot", LocalizedLabel::native("Export Mesh or Block File…", "Netz oder Blockdatei exportieren…"), "transfer", semio_plugin::ActionKind::Shell)
        .command_args("exportSnapshot", vec![semio_s_plugin_block_exchange::brep_format_arg(), semio_plugin::ActionArgDef::text("retainedZipTransport", LocalizedLabel::native("Retained ZIP transport", "Retained-ZIP-Transport")).hidden()])
        .app_command("openImportMesh", LocalizedLabel::native("Import Mesh…", "Netz importieren…"), "transfer", semio_plugin::ActionKind::Shell)
        .action_interactive_job("openImportMesh", InteractiveJobClassification::Migrated)
        .action_describe("openImportMesh", LocalizedLabel::native("Import a GLB, glTF, OBJ, STL or PLY file up to 64 MiB. In the browser, select the glTF with its BIN and images together (8 MiB total).", "Importiert GLB, glTF, OBJ, STL oder PLY bis 64 MiB. Wähle im Browser die glTF-Datei zusammen mit BIN-Datei und Bildern aus (insgesamt 8 MiB)."))
        .app_command("importMesh", LocalizedLabel::native("Add Mesh File", "Netzdatei hinzufügen"), "transfer", semio_plugin::ActionKind::Mutation)
        .command_args("importMesh", block3d_mesh_args())
        .action_interactive_job("importMesh", InteractiveJobClassification::Migrated)
        .action_describe("importMesh", LocalizedLabel::native("Adds an opened or dropped GLB, glTF, OBJ, STL or PLY file as one representation that can be undone.", "Fügt eine geöffnete oder abgelegte GLB-, glTF-, OBJ-, STL- oder PLY-Datei als eine Darstellung hinzu, die sich rückgängig machen lässt."))
        .app_command("openImportSnapshot", LocalizedLabel::native("Import Block File…", "Blockdatei importieren…"), "transfer", semio_plugin::ActionKind::Shell)
        .app_command("openImportBrep", LocalizedLabel::native("Import Semio BRep", "Semio-BRep importieren"), "transfer", semio_plugin::ActionKind::Shell)
        .action_interactive_job("openImportBrep", InteractiveJobClassification::Migrated)
        .action_describe("openImportBrep", LocalizedLabel::native(
            "Imports a supported .sbrep file and keeps the original BRep with the preview.",
            "Importiert eine unterstützte .sbrep-Datei und bewahrt das ursprüngliche BRep mit der Vorschau auf.",
        ))
        .app_command("importSnapshot", LocalizedLabel::native("Import File", "Datei importieren"), "transfer", semio_plugin::ActionKind::Mutation)
        .command_args("importSnapshot", semio_plugin::ActionArgDef::file_drop(&semio_s_plugin_block_exchange::DOCUMENT_EXTENSIONS, semio_s_plugin_block_exchange::IMPORT_FILE_BYTES as u32))
        .action_interactive_job("exportSnapshot", InteractiveJobClassification::Migrated)
        .app_command("exportBrepSource", LocalizedLabel::native("Export Semio BRep", "Semio-BRep exportieren"), "transfer", semio_plugin::ActionKind::Shell)
        .action_interactive_job("exportBrepSource", InteractiveJobClassification::Migrated)
        .command_args("exportBrepSource", vec![semio_plugin::ActionArgDef::text("retainedByteRangeTransport", LocalizedLabel::native("Retained byte range transport", "Transport gespeicherter Bytebereiche")).hidden()])
        .app_command("exportPuzzleCatalog", LocalizedLabel::native("Export Puzzle Catalog", "Puzzle-Katalog exportieren"), "transfer", semio_plugin::ActionKind::Shell)
        .action_interactive_job("exportPuzzleCatalog", InteractiveJobClassification::Migrated)
        .command_args("exportPuzzleCatalog", vec![semio_plugin::ActionArgDef::text("retainedZipTransport", LocalizedLabel::native("Retained ZIP transport", "Retained-ZIP-Transport")).hidden()])
        .action_describe("exportPuzzleCatalog", LocalizedLabel::native("Downloads an object kind and its representations for import into Puzzle 3D.", "Lädt eine Objektart mit ihren Darstellungen zum Import in Puzzle 3D herunter."))
        .action_describe("exportBrepSource", LocalizedLabel::native("Downloads the original BRep for the selected representation or the only original in the block.", "Lädt das ursprüngliche BRep der gewählten Darstellung oder das einzige Original im Block herunter."))
        .action_interactive_job("openImportSnapshot", InteractiveJobClassification::Migrated)
        .action_interactive_job("importSnapshot", InteractiveJobClassification::Migrated)
        .action_describe("exportSnapshot", LocalizedLabel::native("Downloads the block, the shown representations as a mesh or picture file, or the exact original Semio BRep source.", "Lädt den Block, die angezeigten Darstellungen als Netz- oder Bilddatei oder die exakte ursprüngliche Semio-BRep-Quelle herunter."))
        .action_describe("openImportSnapshot", LocalizedLabel::native("Opens the file picker: a JSON, text or ZIP file replaces the block.", "Öffnet die Dateiauswahl: eine JSON-, Text- oder ZIP-Datei ersetzt den Block."))
        .action_describe("importSnapshot", LocalizedLabel::native("Reads an opened or dropped block file: JSON, text or ZIP replaces the block.", "Liest eine geöffnete oder abgelegte Blockdatei: JSON, Text oder ZIP ersetzt den Block."))
        .action_destructive("edit")
        .build_definition();
    hide_from_palette(&mut definition);
    if let Some(command) = definition.commands.iter_mut().find(|command| command.id == "openImportBrep") {
        command.required_host_ingress = Some(semio_framework::manifest::HostIngress::OriginalMedia);
    }
    definition
}

/// 🙈️ Verbs that need an id, a value or a pointer are offered where those come from, never in the Actions menu.
pub const BLOCK3D_UNLISTED_ACTIONS: &[&str] = &[
    "patchObjectKind", "removeRepresentation", "removeVortexKind", "removeVortex", "setActiveExample", "edit",
    "setActiveRepresentation", "setWindowRepresentations", "toggleWindowRepresentation", "setWindowArrangement", "setWindowSpacing",
    "setBrushVortexKind", "setBrushRadius", "setBrushFlip", "worldSurfaceHover", "worldSurfaceLeave", "worldSurfacePlace",
    "setCamera", "patchRepresentation", "importSnapshot", "importMesh", "translateSelection", "patchVortex", "rotateSelection", "dropVortex", "patchMetadata",
];

/// 🧊️ The mesh drop types, and the hidden declarations that have the browser host convert a picked mesh to GLB and keep a large
/// one beside the document.
fn block3d_mesh_args() -> Vec<semio_plugin::ActionArgDef> {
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
    let args = block3d_mesh_args();
    let markers: Vec<_> = args.iter().filter(|arg| arg.id == "fileObjSetAsGlb").collect();
    assert_eq!(markers.len(), 1);
    assert!(matches!(&markers[0].schema, semio_framework::ArgSchema::Boolean));
    assert_eq!(markers[0].presentation, Some(semio_framework::ArgPresentation::Hidden));
    assert!(!markers[0].required);
}

fn hide_from_palette(definition: &mut semio_plugin::AppDefinition) {
    let unlisted = |id: &str| BLOCK3D_UNLISTED_ACTIONS.contains(&id);
    for window in definition.window_kinds.iter_mut() {
        window.actions.iter_mut().filter(|action| unlisted(&action.id)).for_each(|action| action.in_palette = false);
    }
    for mode in definition.modes.iter_mut() {
        mode.commands.iter_mut().filter(|command| unlisted(&command.id)).for_each(|command| command.in_palette = false);
    }
    definition.commands.iter_mut().filter(|command| unlisted(&command.id)).for_each(|command| command.in_palette = false);
}
//#endregion 🔖️Manifest
