//! 🔌️ Raster editor app assembly: the typed media io ports, the composite media, the internal action and utility ids and the raster app definition.

use super::*;
use semio_s_artifact_raster_raster_editor_panels::panels;
use crate::modes::edit;
use crate::modes::edit::windows::{composite, navigator};
use semio_s_artifact_raster_raster_model::RASTER_DOCUMENT_SCHEMA;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_framework::InteractiveJobClassification;
use semio_plugin::ActionArgDef;
use semio_plugin::ActionArgOption;
use semio_plugin::ActionKind;
use semio_plugin::AppDefinition;
use semio_plugin::ArtifactKindSpec;
use semio_plugin::Editor;
use semio_plugin::GranularityDefinition;
use semio_plugin::HierarchyProvider;
use semio_plugin::HoverSpec;
use semio_plugin::InteractionDefinition;
use semio_plugin::InteractionRef;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::Media;
use semio_plugin::MediaClass;
use semio_plugin::MediaError;
use semio_plugin::MediaForm;
use semio_plugin::MediaPayload;
use semio_plugin::MediaType;
use semio_plugin::MergeMode;
use semio_plugin::OsMediaCapability;
use semio_plugin::SelectionMethod;
use semio_plugin::SelectionMode;
use semio_plugin::SelectionSpec;
use semio_plugin::UtilityCategory;
use semio_plugin::UtilityDefinition;

//#region 🔖️Io
/// 🔌️ Relocated verbatim from `⚙️engine` (ticket 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES,
/// rule 4: anything returning `AppIo` or referencing an app type lives in `🎛️apps/<app>/`). This app's
/// typed media I/O surface (`AppDefinition.io`) — mirrors the `2d.raster` `ArtifactKindSpec` literal
/// `crate::artifact_kind` already declares, plus the app-specific `image:in`/
/// `image:out` ports (see below).
pub fn raster_io() -> semio_framework::AppIo {
    semio_framework::AppIo {
        artifact_schema: RASTER_DOCUMENT_SCHEMA.into(),
        artifact_media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Raster },
        ports: vec![raster_image_in_port(), raster_image_out_port()],
        export_formats: Vec::new(),
        import_formats: Vec::new(),
        artifact: semio_framework::ArtifactPresentation { id: "2d.raster".into(), name: "2D Raster".into(), dimension: "2d".into(), component_kind: "raster".into() },
    }
}

/// 🔌️ `image:in` — accepts raster imagery from upstream producers (e.g. draw's `vector:out`,
/// converted Vector→Raster) as a new composited layer. `Many`/optional: several upstream images may
/// feed in, and the port may sit unconnected.
pub fn raster_image_in_port() -> semio_framework::MediaPortSpec {
    semio_framework::MediaPortSpec {
        id: "image:in".into(),
        label: LocalizedLabel::native("Image", "Bild"),
        direction: semio_framework::MediaPortDirection::In,
        media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Raster },
        kind_id: None,
        required: false,
        multiplicity: semio_framework::PortMultiplicity::Many,
    }
}

/// 🔌️ `image:out` — the raster document's current composited raster, as `2d.image` media (workflow
/// port surface; WORKFLOWS-END-TO-END-TYPED-PORTS Wave 2 port recipe). `kind_id: "2d.image"` — the
/// shared framework-builtin interchange kind (declared on this app's `.artifact_kind(...)` below;
/// `shooting`'s `photos:out` declares the identical shape, harmless duplicate registrations).
pub fn raster_image_out_port() -> semio_framework::MediaPortSpec {
    semio_framework::MediaPortSpec {
        id: "image:out".into(),
        label: LocalizedLabel::native("Image", "Bild"),
        direction: semio_framework::MediaPortDirection::Out,
        media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Raster },
        kind_id: Some("2d.image".into()),
        required: false,
        multiplicity: semio_framework::PortMultiplicity::Many,
    }
}

/// 🖼️ Publishes the canonical layer composite as a PNG image port payload.
pub fn raster_composite_media(document: &RasterSnapshot) -> Result<Media, MediaError> {
    let image=semio_s_artifact_raster_raster_io::raster_composite_image(document).map_err(|error|MediaError::Payload("image:out".into(),error))?;
    let bytes=semio_s_artifact_raster_raster_io::png_bytes_from_semio_image(&image).map_err(|error|MediaError::Payload("image:out".into(),error))?;
    let png_base64=semio_framework_io_base64::base64_standard_encode(bytes);
    Ok(Media { media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Raster }, payload: MediaPayload::Structured { schema: "2d.image".into(), json: png_base64 } })
}
//#endregion 🔖️Io

//#region 🔖️Manifest
/// 🎛️ Declares an app command for a Raster control outside the palette.
fn raster_internal_command(id: &str, label: impl Into<LocalizedLabel>, category: &str, kind: ActionKind) -> semio_plugin::CommandDefinition {
    semio_plugin::CommandDefinition { in_palette: false, ..semio_plugin::CommandDefinition::bounded_catalog(id, label, category, kind) }
}

/// 🧱️ The manifest stitch: one call per taxonomy node, each sourced from that node's own `definition()`.
/// Only the leaf action/keybinding/utility declarations (which have no dedicated `_def` passthrough) are
/// written out inline.
///
/// 📚️ The navbar dropdown reads `RasterPlayApp::examples()`, which `.editor` stamps onto the
/// manifest. The catalogue lives on the artifact, not on the plugin root.
pub fn create_raster_app() -> AppDefinition {
    Editor::builder(semio_s_artifact_raster_raster_model::RASTER_DIALECT).document(["semio", "raster"])
            .artifact_kind(semio_s_artifact_raster_raster_io::artifact_kind())
            .artifact_kind(ArtifactKindSpec {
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
        import_stdio_kinds: vec!["stdio.gif".into(), "stdio.jpg".into(), "stdio.png".into()],
    })
            .icon_id("raster")
            .mode_def(edit::definition())
            .default_mode_id(edit::RASTER_PLAY_MODE_EDIT)
            .window_kind_def(composite::definition())
            .window_kind_def(navigator::definition())
            .default_layout(edit::layout())
            .panel_tab_def(crate::panels::document::definition())
            .panel_tab_def(crate::panels::catalogue::definition())
            .panel_tab_def(crate::panels::masks::definition())
            .panel_tab_def(crate::panels::inspection::definition())
            .shell_command("importPng", LocalizedLabel::native("Import Image", "Bild importieren"), "transfer")
            .action_describe("importPng", LocalizedLabel::native("Adds a PNG, JPEG or GIF file as an editable layer. JPEG photos are turned upright; of an animated GIF only the first frame is imported.", "Fügt eine PNG-, JPEG- oder GIF-Datei als bearbeitbare Ebene hinzu. JPEG-Fotos werden aufrecht gedreht; von einem animierten GIF wird nur das erste Bild importiert."))
            .action_interactive_job("importPng", InteractiveJobClassification::Migrated)
            .command(raster_internal_command("importPngFile", LocalizedLabel::native("Add Image Layer", "Bildebene hinzufügen"), "transfer", ActionKind::Mutation))
            .action_interactive_job("importPngFile", InteractiveJobClassification::Migrated)
            .shell_command("exportPng", LocalizedLabel::native("Export PNG", "PNG exportieren"), "transfer")
            .action_describe("exportPng", LocalizedLabel::native("Downloads the visible image as PNG with transparency. Layers remain editable.", "Lädt das sichtbare Bild als PNG mit Transparenz herunter. Die Ebenen bleiben bearbeitbar."))
            .action_interactive_job("exportPng", InteractiveJobClassification::Migrated)
            .mutation_command("addLayer", LocalizedLabel::native("Add Layer", "Ebene hinzufügen"), "document")
            .mutation_command("flattenLayers", LocalizedLabel::native("Flatten Image", "Bild reduzieren"), "document")
            .command_args("flattenLayers", vec![ActionArgDef::text("name", LocalizedLabel::native("Layer Name", "Ebenenname"))])
            .action_describe("flattenLayers", LocalizedLabel::native("Replaces all layers with the visible image. Undo restores the original layers.", "Ersetzt alle Ebenen durch das sichtbare Bild. Rückgängig stellt die ursprünglichen Ebenen wieder her."))
            .action_interactive_job("flattenLayers", InteractiveJobClassification::Migrated)
            .command(raster_internal_command("mergeDown", LocalizedLabel::native("Merge Down", "Nach unten vereinen"), "document", ActionKind::Mutation))
            .action_describe("mergeDown", LocalizedLabel::native("Merges the selected visible layer with its lower normal-blend sibling. Undo restores both layers.", "Vereint die ausgewählte sichtbare Ebene mit der darunterliegenden Ebene im normalen Mischmodus. Rückgängig stellt beide Ebenen wieder her."))
            .action_interactive_job("mergeDown", InteractiveJobClassification::Migrated)
            .command(raster_internal_command("recenterComposite", LocalizedLabel::native("Recenter Composite", "Komposit zentrieren"), "view", ActionKind::View))
            .action_interactive_job("recenterComposite", InteractiveJobClassification::Migrated)
            .command(raster_internal_command("paintStroke", LocalizedLabel::native("Paint Stroke", "Strich malen"), "document", ActionKind::Mutation))
            .action_describe("paintStroke", LocalizedLabel::native("Paints one brush or eraser stroke on the selected layer's pixels or mask with the session brush. The whole stroke is one undoable edit whose brush and points can be edited in history.", "Malt einen Pinsel- oder Radierstrich mit dem Sitzungspinsel auf die Pixel oder die Maske der gewählten Ebene. Der ganze Strich ist ein rückgängig machbarer Schritt, dessen Pinsel und Punkte im Verlauf bearbeitet werden können."))
            .action_interactive_job("paintStroke", InteractiveJobClassification::Migrated)
            .command(raster_internal_command("fillRegion", LocalizedLabel::native("Fill Region", "Region füllen"), "document", ActionKind::Mutation))
            .action_describe("fillRegion", LocalizedLabel::native("Fills the connected region around the clicked pixel of the selected layer's pixels or mask with the session colour, within the colour tolerance and the pixel selection. The fill is one undoable edit whose seed, tolerance and colour can be edited in history.", "Füllt die zusammenhängende Region um das angeklickte Pixel der Pixel oder der Maske der gewählten Ebene mit der Sitzungsfarbe, innerhalb der Farbtoleranz und der Pixelauswahl. Die Füllung ist ein rückgängig machbarer Schritt, dessen Startpixel, Toleranz und Farbe im Verlauf bearbeitet werden können."))
            .action_interactive_job("fillRegion", InteractiveJobClassification::Migrated)
            .command(raster_internal_command("applyFilter", LocalizedLabel::native("Apply Filter", "Filter anwenden"), "document", ActionKind::Mutation))
            .action_describe("applyFilter", LocalizedLabel::native("Runs one image filter (invert, grayscale, clear, flip, brightness, contrast, saturation, gamma, threshold, posterize, blur or sharpen, with its amount) over the selected layer's pixels, within the pixel selection. The filter is one undoable edit whose filter and amount stay editable in history.", "Wendet einen Bildfilter (Invertieren, Graustufen, Leeren, Spiegeln, Helligkeit, Kontrast, Sättigung, Gamma, Schwellenwert, Tontrennung, Weichzeichnen oder Schärfen, mit seiner Stärke) auf die Pixel der gewählten Ebene innerhalb der Pixelauswahl an. Der Filter ist eine rückgängig machbare Bearbeitung, deren Filter und Stärke im Verlauf bearbeitbar bleiben."))
            .action_interactive_job("applyFilter", InteractiveJobClassification::Migrated)
            .command(raster_internal_command("transformImage", LocalizedLabel::native("Transform Image", "Bild umformen"), "document", ActionKind::Mutation))
            .action_describe("transformImage", LocalizedLabel::native("Rotates the selected layer's image a quarter turn, resizes it or crops it to a window. The layer keeps its place and scale on the canvas; the change is one undoable edit whose operation and extent can be edited in history.", "Dreht das Bild der gewählten Ebene um eine Vierteldrehung, skaliert es oder schneidet es auf ein Fenster zu. Die Ebene behält Lage und Maßstab auf der Leinwand; die Änderung ist ein rückgängig machbarer Schritt, dessen Operation und Ausmaß im Verlauf bearbeitet werden können."))
            .action_interactive_job("transformImage", InteractiveJobClassification::Migrated)
            .command(raster_internal_command("fillSelection", LocalizedLabel::native("Fill Selection", "Auswahl füllen"), "document", ActionKind::Mutation))
            .action_describe("fillSelection", LocalizedLabel::native("Fills the pixel selection of the selected layer's pixels or mask with the session colour (the mask value at the brush opacity), or the whole image without a selection. The fill is one undoable edit whose colour and selection can be edited in history.", "Füllt die Pixelauswahl der Pixel oder der Maske der gewählten Ebene mit der Sitzungsfarbe (dem Maskenwert mit der Pinseldeckkraft), ohne Auswahl das ganze Bild. Die Füllung ist ein rückgängig machbarer Schritt, dessen Farbe und Auswahl im Verlauf bearbeitet werden können."))
            .action_interactive_job("fillSelection", InteractiveJobClassification::Migrated)
            .command(raster_internal_command("maskFromSelection", LocalizedLabel::native("Mask From Selection", "Maske aus Auswahl"), "document", ActionKind::Mutation))
            .action_describe("maskFromSelection", LocalizedLabel::native("Creates an undoable layer mask from the current pixel selection.", "Erstellt eine rückgängig machbare Ebenenmaske aus der aktuellen Pixelauswahl."))
            .action_interactive_job("maskFromSelection", InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::new("setActiveExample", LocalizedLabel::native("Set Active Example", "Aktives Beispiel festlegen"), "document", "panel-left", ActionKind::Mutation))
            .command(raster_internal_command("setLayerVisible", LocalizedLabel::native("Set Layer Visible", "Ebenensichtbarkeit festlegen"), "document", ActionKind::Mutation))
            .command(raster_internal_command("toggleLayerVisible", LocalizedLabel::native("Toggle Layer Visible", "Ebenensichtbarkeit umschalten"), "document", ActionKind::Mutation))
            .command(raster_internal_command("dropLayerKind", LocalizedLabel::native("Drop Layer Kind", "Ebenenart ablegen"), "document", ActionKind::Mutation))
            .action_audience("dropLayerKind", semio_plugin::CapabilityAudience::Agent)
            .command(raster_internal_command("deleteLayer", LocalizedLabel::native("Delete Layer", "Ebene löschen"), "document", ActionKind::Mutation))
            .command(raster_internal_command("duplicateLayer", LocalizedLabel::native("Duplicate Layer", "Ebene duplizieren"), "document", ActionKind::Mutation))
            .command(raster_internal_command("patchLayer", LocalizedLabel::native("Patch Layer", "Ebene aktualisieren"), "document", ActionKind::Mutation))
            .command(raster_internal_command("patchLayers", LocalizedLabel::native("Patch Layers", "Ebenen aktualisieren"), "document", ActionKind::Mutation))
            .command(raster_internal_command("moveLayer", LocalizedLabel::native("Move Layer", "Ebene verschieben"), "document", ActionKind::Mutation))
            .interaction(InteractionDefinition {
                id: RASTER_INTERACTION_DOMAIN.into(),
                label: LocalizedLabel::native("Layers", "Ebenen"),
                granularities: vec![GranularityDefinition { id: RASTER_INTERACTION_GRANULARITY.into(), label: LocalizedLabel::native("Layer", "Ebene"), icon_id: "image".into() }],
                hierarchy: HierarchyProvider::Topology,
                hover: HoverSpec::default(),
                selection: SelectionSpec {
                    modes: vec![SelectionMode::Multiple, SelectionMode::Single],
                    methods: vec![SelectionMethod::Pick],
                    merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive],
                    transitive: false,
                    broadcast: true,
                },
            })
            .window_kind_interactions(composite::RASTER_PLAY_WINDOW_COMPOSITE, vec![InteractionRef::new(RASTER_INTERACTION_DOMAIN)])
            .command(raster_internal_command("setBrushSize", LocalizedLabel::native("Set Brush Size", "Pinselgröße festlegen"), "painting", ActionKind::View))
            .command(raster_internal_command("setBrushOpacity", LocalizedLabel::native("Set Brush Opacity", "Pinseldeckkraft festlegen"), "painting", ActionKind::View))
            .command(raster_internal_command("setBrushColor", LocalizedLabel::native("Set Foreground Color", "Vordergrundfarbe festlegen"), "painting", ActionKind::View))
            .command(raster_internal_command("setBrushHardness", LocalizedLabel::native("Set Brush Hardness", "Pinselhärte festlegen"), "painting", ActionKind::View))
            .command(raster_internal_command("setPaintTarget",LocalizedLabel::native("Set Paint Target","Bearbeitungsziel festlegen"), "painting", ActionKind::View))
            .command(raster_internal_command("selectPixels",LocalizedLabel::native("Select Pixels","Pixel auswählen"),"selection",ActionKind::View))
            .command(raster_internal_command("setMaskValue",LocalizedLabel::native("Set Mask Value","Maskenwert festlegen"), "painting", ActionKind::View))
            .command(raster_internal_command("setFillTolerance", LocalizedLabel::native("Set Fill Tolerance", "Fülltoleranz festlegen"), "painting", ActionKind::View))
            .command(raster_internal_command("setSelectionRadius", LocalizedLabel::native("Set Selection Radius", "Auswahlradius festlegen"), "selection", ActionKind::View))
            .command(raster_internal_command("setFilterKind", LocalizedLabel::native("Choose Filter", "Filter auswählen"), "document", ActionKind::View))
            .command(raster_internal_command("setFilterAmount", LocalizedLabel::native("Set Filter Amount", "Filterstärke festlegen"), "document", ActionKind::View))
            .command(raster_internal_command("setImageGrid", LocalizedLabel::native("Set Image Grid", "Bildraster festlegen"), "document", ActionKind::View))
            .command(semio_plugin::CommandDefinition::bounded_catalog("deleteSelection", LocalizedLabel::native("Delete", "Löschen"), "selection", ActionKind::Mutation))
            .command(semio_plugin::CommandDefinition::bounded_catalog("duplicateSelection", LocalizedLabel::native("Duplicate Selected Layer", "Ausgewählte Ebene duplizieren"), "document", ActionKind::Mutation))
            .command(semio_plugin::CommandDefinition::bounded_catalog("selectAllPixels", LocalizedLabel::native("Select All Pixels", "Alle Pixel auswählen"), "selection", ActionKind::View))
            .command(semio_plugin::CommandDefinition::bounded_catalog("deselectPixels", LocalizedLabel::native("Deselect Pixels", "Pixelauswahl aufheben"), "selection", ActionKind::View))
            .command(semio_plugin::CommandDefinition::bounded_catalog("invertPixelSelection", LocalizedLabel::native("Invert Pixel Selection", "Pixelauswahl umkehren"), "selection", ActionKind::View))
            .command(semio_plugin::CommandDefinition::bounded_catalog("increaseBrushSize", LocalizedLabel::native("Larger Brush", "Pinsel vergrößern"), "painting", ActionKind::View))
            .command(semio_plugin::CommandDefinition::bounded_catalog("decreaseBrushSize", LocalizedLabel::native("Smaller Brush", "Pinsel verkleinern"), "painting", ActionKind::View))
            .command(semio_plugin::CommandDefinition::bounded_catalog("swapColors", LocalizedLabel::native("Swap Colors", "Farben tauschen"), "painting", ActionKind::View))
            .command(raster_internal_command("setSecondaryColor", LocalizedLabel::native("Set Background Color", "Hintergrundfarbe festlegen"), "painting", ActionKind::View))
            .command_args("addLayer", vec![
                ActionArgDef::select("kind", LocalizedLabel::native("Layer Kind", "Ebenenart"), vec![
                    ActionArgOption::new("pixel", LocalizedLabel::native("Pixel", "Pixel")),
                    ActionArgOption::new("group", LocalizedLabel::native("Group", "Gruppe")),
                    ActionArgOption::new("adjustment", LocalizedLabel::native("Adjustment", "Anpassung")),
                ]).required().default_value(&"pixel"),
            ])
            .action_describe("addLayer", LocalizedLabel::native("Adds a new raster layer to the image — a pixel layer, a group, or an adjustment layer.", "Fügt dem Bild eine neue Rasterebene hinzu — Pixelebene, Gruppe oder Anpassungsebene."))
            .action_use_when("addLayer", vec!["add a pixel layer".into(), "add an adjustment layer".into(), "new layer in the image".into()])
            .action_describe("setActiveExample", LocalizedLabel::native("Replaces the whole image with one of the plugin's declared playground examples.", "Ersetzt das gesamte Bild durch eines der deklarierten Beispiele des Plugins."))
            .action_describe("setLayerVisible", LocalizedLabel::native("Shows or hides one raster layer explicitly.", "Blendet eine Rasterebene gezielt ein oder aus."))
            .action_describe("toggleLayerVisible", LocalizedLabel::native("Flips one raster layer between visible and hidden.", "Schaltet eine Rasterebene zwischen sichtbar und ausgeblendet um."))
            .action_describe("dropLayerKind", LocalizedLabel::native("Creates a raster layer of the given kind at a drop target in the layer tree.", "Erzeugt eine Rasterebene der angegebenen Art an einer Ablagestelle im Ebenenbaum."))
            .action_describe("deleteLayer", LocalizedLabel::native("Removes one raster layer from the image by id.", "Entfernt eine Rasterebene anhand ihrer Id aus dem Bild."))
            .action_describe("duplicateLayer", LocalizedLabel::native("Copies one raster layer and inserts the copy above the original.", "Kopiert eine Rasterebene und fügt die Kopie über dem Original ein."))
            .action_describe("patchLayer", LocalizedLabel::native("Sets one named property of one raster layer — its name, opacity, blend mode or visibility.", "Setzt eine benannte Eigenschaft einer Rasterebene — Name, Deckkraft, Mischmodus oder Sichtbarkeit."))
            .action_use_when("patchLayer", vec!["rename a layer".into(), "change the layer opacity".into(), "set the blend mode".into()])
            .action_describe("patchLayers", LocalizedLabel::native("Sets the same named property on several raster layers at once.", "Setzt dieselbe benannte Eigenschaft auf mehreren Rasterebenen gleichzeitig."))
            .action_describe("moveLayer", LocalizedLabel::native("Reorders one raster layer within the layer stack.", "Ordnet eine Rasterebene im Ebenenstapel um."))
            .action_describe("setBrushSize", LocalizedLabel::native("Sets the painting brush diameter for this session.", "Legt den Pinseldurchmesser für diese Sitzung fest."))
            .action_describe("setFillTolerance", LocalizedLabel::native("Sets how far a pixel's colour may differ from the clicked pixel for the bucket to fill it, for this session.", "Legt fest, wie weit die Farbe eines Pixels vom angeklickten Pixel abweichen darf, damit der Farbeimer ihn füllt, für diese Sitzung."))
            .action_describe("setSelectionRadius", LocalizedLabel::native("Sets how far grow, shrink and feather reach from the selection edge, for this session.", "Legt fest, wie weit Erweitern, Verkleinern und weiche Kante von der Auswahlkante reichen, für diese Sitzung."))
            .action_describe("setBrushOpacity", LocalizedLabel::native("Sets the painting brush opacity for this session.", "Legt die Pinseldeckkraft für diese Sitzung fest."))
            .action_describe("deleteSelection", LocalizedLabel::native("Clears the selected pixels of the selected layer, or deletes the layer when no pixels are selected.", "Leert die ausgewählten Pixel der ausgewählten Ebene oder löscht die Ebene, wenn keine Pixel ausgewählt sind."))
            .action_describe("duplicateSelection", LocalizedLabel::native("Copies the selected layer and inserts the copy above it.", "Kopiert die ausgewählte Ebene und fügt die Kopie darüber ein."))
            .action_describe("selectAllPixels", LocalizedLabel::native("Selects every pixel of the selected layer in the current edit target.", "Wählt alle Pixel der ausgewählten Ebene im aktuellen Bearbeitungsziel aus."))
            .action_describe("deselectPixels", LocalizedLabel::native("Drops the pixel selection.", "Hebt die Pixelauswahl auf."))
            .action_describe("invertPixelSelection", LocalizedLabel::native("Selects exactly the pixels that are not selected on the selected layer.", "Wählt auf der ausgewählten Ebene genau die nicht ausgewählten Pixel aus."))
            .action_describe("increaseBrushSize", LocalizedLabel::native("Makes the brush one step larger.", "Vergrößert den Pinsel um eine Stufe."))
            .action_describe("decreaseBrushSize", LocalizedLabel::native("Makes the brush one step smaller.", "Verkleinert den Pinsel um eine Stufe."))
            .action_describe("swapColors", LocalizedLabel::native("Exchanges the foreground and background colors.", "Vertauscht Vorder- und Hintergrundfarbe."))
            .action_describe("setSecondaryColor", LocalizedLabel::native("Sets the background color for this session.", "Legt die Hintergrundfarbe für diese Sitzung fest."))
            .action_destructive("deleteLayer")
            .action_destructive("deleteSelection")
            .action_destructive("setActiveExample")
            .action_interactive_job("addLayer", InteractiveJobClassification::Migrated)
            .action_interactive_job("dropLayerKind", InteractiveJobClassification::Migrated)
            .action_interactive_job("setLayerVisible", InteractiveJobClassification::Migrated)
            .action_interactive_job("toggleLayerVisible", InteractiveJobClassification::Migrated)
            .action_interactive_job("deleteLayer", InteractiveJobClassification::Migrated)
            .action_interactive_job("duplicateLayer", InteractiveJobClassification::Migrated)
            .action_interactive_job("patchLayer", InteractiveJobClassification::Migrated)
            .action_interactive_job("patchLayers", InteractiveJobClassification::Migrated)
            .action_interactive_job("moveLayer", InteractiveJobClassification::Migrated)
            .action_interactive_job("setBrushSize", InteractiveJobClassification::Migrated)
            .action_interactive_job("setBrushOpacity", InteractiveJobClassification::Migrated)
            .action_interactive_job("setBrushColor", InteractiveJobClassification::Migrated)
            .action_interactive_job("setBrushHardness", InteractiveJobClassification::Migrated)
            .action_interactive_job("setPaintTarget",InteractiveJobClassification::Migrated)
            .action_interactive_job("selectPixels",InteractiveJobClassification::Migrated)
            .action_interactive_job("setMaskValue",InteractiveJobClassification::Migrated)
            .action_interactive_job("setFillTolerance", InteractiveJobClassification::Migrated)
            .action_interactive_job("setSelectionRadius", InteractiveJobClassification::Migrated)
            .action_interactive_job("deleteSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("duplicateSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("selectAllPixels", InteractiveJobClassification::Migrated)
            .action_interactive_job("deselectPixels", InteractiveJobClassification::Migrated)
            .action_interactive_job("invertPixelSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("increaseBrushSize", InteractiveJobClassification::Migrated)
            .action_interactive_job("decreaseBrushSize", InteractiveJobClassification::Migrated)
            .action_interactive_job("swapColors", InteractiveJobClassification::Migrated)
            .action_interactive_job("setSecondaryColor", InteractiveJobClassification::Migrated)
            .action_interactive_job("setFilterKind", InteractiveJobClassification::Migrated)
            .action_interactive_job("setFilterAmount", InteractiveJobClassification::Migrated)
            .action_interactive_job("setImageGrid", InteractiveJobClassification::Migrated)
            .action_interactive_job("setActiveExample", InteractiveJobClassification::Migrated)
            .tool(semio_plugin::ToolDefinition { id: "selectLayers".into(), label: LocalizedLabel::native("Select Layers", "Ebenen auswählen"), icon_id: "mouse-pointer-2".into(), keys: Some("v".into()), run: None })
            .tool(semio_plugin::ToolDefinition { id: "selectMarquee".into(), label: LocalizedLabel::native("Marquee Select", "Rahmenauswahl"), icon_id: "square-dashed".into(), keys: Some("m".into()), run: None })
            .tool(semio_plugin::ToolDefinition { id: "selectEllipse".into(), label: LocalizedLabel::native("Ellipse Select", "Ellipsenauswahl"), icon_id: "circle".into(), keys: None, run: None })
            .tool(semio_plugin::ToolDefinition { id: "selectLasso".into(), label: LocalizedLabel::native("Lasso Select", "Lassoauswahl"), icon_id: "lasso".into(), keys: Some("l".into()), run: None })
            .tool(semio_plugin::ToolDefinition { id: "selectWand".into(), label: LocalizedLabel::native("Wand Select", "Zauberstabauswahl"), icon_id: "magnet".into(), keys: Some("w".into()), run: None })
            .tool(semio_plugin::ToolDefinition { id: "paintBrush".into(), label: LocalizedLabel::native("Brush", "Pinsel"), icon_id: "paintbrush".into(), keys: Some("b".into()), run: None })
            .tool(semio_plugin::ToolDefinition { id: "paintEraser".into(), label: LocalizedLabel::native("Eraser", "Radiergummi"), icon_id: "eraser".into(), keys: Some("e".into()), run: None })
            .tool(semio_plugin::ToolDefinition { id: "paintBucket".into(), label: LocalizedLabel::native("Bucket", "Farbeimer"), icon_id: "paint-bucket".into(), keys: Some("g".into()), run: None })
            .tool(semio_plugin::ToolDefinition { id: "sampleColor".into(), label: LocalizedLabel::native("Sample Color", "Farbe aufnehmen"), icon_id: "pipette".into(), keys: Some("i".into()), run: None })
            .utility(UtilityDefinition {
                category: Some(UtilityCategory::Utilities),
                allows_actions_while_active: true,
                ..UtilityDefinition::new("panCanvas", LocalizedLabel::native("Pan", "Verschieben"), "hand")
            })
            .window_kind_utilities(composite::RASTER_PLAY_WINDOW_COMPOSITE, vec!["panCanvas".into()])
            .window_kind_utilities(navigator::RASTER_PLAY_WINDOW_NAVIGATOR, vec!["panCanvas".into()])
            .keybinding("mod+z", "undo")
            .keybinding("mod+shift+z", "redo")
            .keybinding("delete,backspace", "deleteSelection")
            .keybinding("mod+j", "duplicateSelection")
            .keybinding("mod+a", "selectAllPixels")
            .keybinding("mod+d", "deselectPixels")
            .keybinding("mod+shift+i", "invertPixelSelection")
            .keybinding("]", "increaseBrushSize")
            .keybinding("[", "decreaseBrushSize")
            .keybinding("x", "swapColors")
            .build_definition()
}
//#endregion 🔖️Manifest

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod shortcut_tests;
