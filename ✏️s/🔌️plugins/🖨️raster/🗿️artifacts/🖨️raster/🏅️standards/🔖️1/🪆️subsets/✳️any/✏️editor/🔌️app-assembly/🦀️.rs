//! 🔌️ Raster editor app assembly: the typed media io ports, the composite media, the internal action and utility ids and the raster app definition.
//!
//! 🔗 Its own crate: it composes only the session, mode, panel and command crates, and the editor root re-exports it.

#![allow(clippy::result_large_err)]

use semio_s_artifact_raster_raster_editor_commands::commands;
use semio_s_artifact_raster_raster_editor_modes::modes;
use semio_s_artifact_raster_raster_editor_session::{RASTER_INTERACTION_DOMAIN, RASTER_INTERACTION_GRANULARITY};
use semio_s_artifact_raster_raster_editor_panels::panels;
use crate::modes::edit;
use crate::modes::edit::windows::{composite, navigator};
use semio_s_artifact_raster_raster_model::RASTER_DOCUMENT_SCHEMA;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_framework::InteractiveJobClassification;
use semio_plugin::ActionArgDef;
use semio_plugin::ActionArgOption;
use semio_plugin::ActionKind;
use semio_plugin::ArgSchema;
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

/// 📐️ The optional size of an export, shared by the six download commands.
fn export_size_args() -> Vec<ActionArgDef> {
    vec![
        ActionArgDef::with_schema("percent", LocalizedLabel::native("Scale (%)", "Skalierung (%)"), ArgSchema::number(Some(1.0), Some(1600.0), Some(1.0), true)),
        ActionArgDef::with_schema("width", LocalizedLabel::native("Width (pixels)", "Breite (Pixel)"), ArgSchema::number(Some(1.0), Some(16384.0), Some(1.0), true)),
        ActionArgDef::with_schema("height", LocalizedLabel::native("Height (pixels)", "Höhe (Pixel)"), ArgSchema::number(Some(1.0), Some(16384.0), Some(1.0), true)),
        ActionArgDef::toggle("pixelated", LocalizedLabel::native("Keep hard pixel edges", "Harte Pixelkanten behalten")),
    ]
}

/// 🥞️ The layered Photoshop representation behind the normal file chooser.
pub const RASTER_PSD_CODEC: semio_plugin::NaturalFileCodec = semio_plugin::NaturalFileCodec {
    format_kind: "s.stdio.psd@1",
    extension: ".psd",
    media_type: "image/vnd.adobe.photoshop",
    binary: true,
};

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
        ports: vec![raster_image_in_port(), raster_image_out_port(), semio_framework::MediaPortSpec {
            id: semio_plugin::NATURAL_FILE_PORT.into(),
            label: LocalizedLabel::native("Photoshop document", "Photoshop-Dokument"),
            direction: semio_framework::MediaPortDirection::Out,
            media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Raster },
            kind_id: Some(RASTER_PSD_CODEC.format_kind.into()),
            required: false,
            multiplicity: semio_framework::PortMultiplicity::Many,
        }],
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
    let builder = Editor::builder(semio_s_artifact_raster_raster_model::RASTER_DIALECT).document(["semio", "raster"])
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
                    export_stdio_kinds: semio_s_artifact_raster_raster_model::snapshot::RASTER_EXPORT_STDIO_KINDS.iter().map(|kind| (*kind).to_owned()).collect(),
                import_stdio_kinds: semio_s_artifact_raster_raster_model::snapshot::RASTER_IMPORT_STDIO_KINDS.iter().map(|kind| (*kind).to_owned()).collect(),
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
            .panel_tab_def(crate::panels::inspection::arrange_definition())
            .panel_tab_def(crate::panels::inspection::selection_definition())
            .panel_tab_def(crate::panels::inspection::filter_definition())
            .panel_tab_def(crate::panels::inspection::colors_definition())
            .panel_tab_def(crate::panels::style::definition())
            .panel_tab_def(crate::panels::inspection::image_definition())
            .shell_command("importPng", LocalizedLabel::native("Import Image", "Bild importieren"), "transfer")
            .action_describe("importPng", LocalizedLabel::native("Adds a PNG, JPEG, GIF, BMP, TIFF or WebP file as an editable layer. Supported SVG shapes and gradients are rasterized on import. Supported RGB8 PSD and PSB files import as one flattened image without the original layers or colour profile. Photos are turned upright. Only the first frame of an animated GIF is imported. A raster document exported as JSON adds its layers with their pixels.", "Fügt eine PNG-, JPEG-, GIF-, BMP-, TIFF- oder WebP-Datei als bearbeitbare Ebene hinzu. Unterstützte SVG-Formen und Farbverläufe werden beim Import gerastert. Unterstützte RGB8-PSD- und PSB-Dateien werden als zusammengesetztes Bild ohne ursprüngliche Ebenen und Farbprofil importiert. Fotos werden aufrecht gedreht. Von animierten GIFs wird nur das erste Bild importiert. Ein als JSON exportiertes Rasterdokument fügt seine Ebenen mit ihren Pixeln hinzu."))
            .action_interactive_job("importPng", InteractiveJobClassification::Migrated)
            .command(raster_internal_command("importPngFile", LocalizedLabel::native("Add Image Layer", "Bildebene hinzufügen"), "transfer", ActionKind::Mutation))
            .action_interactive_job("importPngFile", InteractiveJobClassification::Migrated)
            .action_describe("importPngFile", LocalizedLabel::native("Adds an image file as a new pixel layer, or the layers of a raster JSON document; the file comes from the clipboard, a drop or a picker.", "Fügt eine Bilddatei als neue Pixelebene oder die Ebenen eines Raster-JSON-Dokuments ein; die Datei kommt aus der Zwischenablage, per Ablegen oder aus einer Dateiauswahl."))
            .command_args("importPngFile", ActionArgDef::media_clipboard(&["image/png", "image/jpeg", "image/gif", "image/bmp", "image/tiff", "image/webp", "application/json"], crate::commands::import_png::MAX_FILE_BYTES).into_iter().chain(ActionArgDef::file_drop(crate::commands::import_png::FILE_ACCEPT_TYPES, crate::commands::import_png::MAX_FILE_BYTES)).chain(ActionArgDef::picture_bounds(crate::commands::import_png::PICTURE_MAXIMUM_PIXELS, crate::commands::import_png::PICTURE_PEAK_BYTES_PER_PIXEL)).chain(std::iter::once(ActionArgDef::toggle("vectorPicture", LocalizedLabel::native("SVG picture", "SVG-Bild")).hidden())).collect())
            .command(raster_internal_command("importCube", LocalizedLabel::native("Load .cube File", ".cube-Datei laden"), "transfer", ActionKind::View))
            .action_interactive_job("importCube", InteractiveJobClassification::Migrated)
            .action_describe("importCube", LocalizedLabel::native("Opens a .cube lookup table file for the filter draft or for the named lookup table adjustment layers.", "Öffnet eine .cube-Farbtabelle für den Filterentwurf oder für die genannten Farbtabellen-Korrekturebenen."))
            .command(raster_internal_command("importCubeFile", LocalizedLabel::native("Set Lookup Table", "Farbtabelle festlegen"), "transfer", ActionKind::Mutation))
            .action_interactive_job("importCubeFile", InteractiveJobClassification::Migrated)
            .action_describe("importCubeFile", LocalizedLabel::native("Stores the text of a picked .cube file as the colour lookup table.", "Speichert den Text einer gewählten .cube-Datei als Farbtabelle."))
            .shell_command("exportPng", LocalizedLabel::native("Export PNG", "PNG exportieren"), "transfer")
            .action_describe("exportPng", LocalizedLabel::native("Downloads the visible image as PNG with transparency. Layers remain editable. Optionally scaled by a percentage or to a width or height; the aspect ratio is kept.", "Lädt das sichtbare Bild als PNG mit Transparenz herunter. Die Ebenen bleiben bearbeitbar. Wahlweise um einen Prozentwert oder auf eine Breite oder Höhe skaliert; das Seitenverhältnis bleibt erhalten."))
            .command_args("exportPng", export_size_args())
            .action_interactive_job("exportPng", InteractiveJobClassification::Migrated)
            .shell_command("exportJpeg", LocalizedLabel::native("Export JPEG", "JPEG exportieren"), "transfer")
            .command_args("exportJpeg", vec![ActionArgDef::with_schema("quality", LocalizedLabel::native("Quality", "Qualität"), ArgSchema::number(Some(1.0), Some(100.0), Some(1.0), true)), ActionArgDef::text("background", LocalizedLabel::native("Background Colour (#rrggbb)", "Hintergrundfarbe (#rrggbb)"))].into_iter().chain(export_size_args()).collect::<Vec<_>>())
            .action_describe("exportJpeg", LocalizedLabel::native("Downloads the visible image as a JPEG. Quality 1 to 100, 90 if left empty. Transparent pixels are filled with the background colour, white if left empty. Optionally scaled by a percentage or to a width or height; the aspect ratio is kept.", "Lädt das sichtbare Bild als JPEG herunter. Qualität 1 bis 100, ohne Angabe 90. Transparente Pixel werden mit der Hintergrundfarbe gefüllt, ohne Angabe weiß. Wahlweise um einen Prozentwert oder auf eine Breite oder Höhe skaliert; das Seitenverhältnis bleibt erhalten."))
            .action_interactive_job("exportJpeg", InteractiveJobClassification::Migrated);
    let builder = crate::commands::export_formats::EXPORT_FORMAT_COMMANDS.iter().fold(builder, |builder, (id, name, text)| {
        let builder = builder.shell_command(*id, LocalizedLabel::native(name[0], name[1]), "transfer");
        let builder = if *id == "exportPsd" { builder } else { builder.command_args(*id, export_size_args()) };
        builder.action_describe(*id, LocalizedLabel::native(text[0], text[1])).action_interactive_job(*id, InteractiveJobClassification::Migrated)
    });
    let builder = semio_s_artifact_raster_raster_editor_stroke::RASTER_STROKE_COMMANDS.iter().fold(builder, |builder, (id, name, text)| {
        builder.command(raster_internal_command(id, LocalizedLabel::native(name[0], name[1]), "document", ActionKind::Mutation)).action_describe(*id, LocalizedLabel::native(text[0], text[1])).action_interactive_job(*id, InteractiveJobClassification::Migrated)
    });
    let builder = semio_s_artifact_raster_raster_editor_geometry::RASTER_GEOMETRY_COMMANDS.iter().fold(builder, |builder, (id, name, text)| {
        let kind = if *id == "setSizeOption" { ActionKind::View } else { ActionKind::Mutation };
        builder.command(raster_internal_command(id, LocalizedLabel::native(name[0], name[1]), "document", kind)).action_describe(*id, LocalizedLabel::native(text[0], text[1])).action_interactive_job(*id, InteractiveJobClassification::Migrated)
    });
    let builder = builder.command_args("transformCanvas", vec![ActionArgDef::select("operation", LocalizedLabel::native("Operation", "Vorgang"), vec![
        ActionArgOption::new("rotateClockwise", LocalizedLabel::native("Rotate Clockwise", "Im Uhrzeigersinn drehen")),
        ActionArgOption::new("rotateCounterclockwise", LocalizedLabel::native("Rotate Counterclockwise", "Gegen den Uhrzeigersinn drehen")),
        ActionArgOption::new("rotate180", LocalizedLabel::native("Rotate 180°", "Um 180° drehen")),
        ActionArgOption::new("flipHorizontal", LocalizedLabel::native("Flip Horizontally", "Horizontal spiegeln")),
        ActionArgOption::new("flipVertical", LocalizedLabel::native("Flip Vertically", "Vertikal spiegeln")),
    ]).required()]);
    let builder = semio_s_artifact_raster_raster_editor_view_aids::RASTER_VIEW_AID_COMMANDS.iter().fold(builder, |builder, (id, name, text, category)| {
        let kind = if *category == "view" { ActionKind::View } else { ActionKind::Mutation };
        builder.command(raster_internal_command(id, LocalizedLabel::native(name[0], name[1]), category, kind)).action_describe(*id, LocalizedLabel::native(text[0], text[1])).action_interactive_job(*id, InteractiveJobClassification::Migrated)
    });
    let builder = semio_s_artifact_raster_raster_editor_view::contracts::RASTER_VIEW_COMMANDS.iter().fold(builder, |builder, (id, name, text, category, keys)| {
        builder.command(semio_plugin::CommandDefinition::bounded_catalog(*id, LocalizedLabel::native(name[0], name[1]), *category, ActionKind::View)).action_describe(*id, LocalizedLabel::native(text[0], text[1])).action_interactive_job(*id, InteractiveJobClassification::Migrated).keybinding(*keys, *id)
    });
    let builder = builder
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
            .command(raster_internal_command("magicErase", LocalizedLabel::native("Magic Erase", "Magisch radieren"), "document", ActionKind::Mutation))
            .action_describe("magicErase", LocalizedLabel::native("Erases to transparency the pixels similar to the clicked one on the selected layer's pixels or mask, within the colour tolerance and the pixel selection, only the connected region while the wand is contiguous. One undoable edit.", "Macht die dem angeklickten Pixel ähnlichen Pixel oder Maskenwerte der gewählten Ebene transparent, innerhalb der Farbtoleranz und der Pixelauswahl, bei zusammenhängender Auswahl nur den verbundenen Bereich. Ein rückgängig machbarer Schritt."))
            .action_interactive_job("magicErase", InteractiveJobClassification::Migrated)
            .command(raster_internal_command("fillRegion", LocalizedLabel::native("Fill Region", "Region füllen"), "document", ActionKind::Mutation))
            .action_describe("fillRegion", LocalizedLabel::native("Fills the connected region around the clicked pixel of the selected layer's pixels or mask with the session colour, within the colour tolerance and the pixel selection. The fill is one undoable edit whose seed, tolerance and colour can be edited in history.", "Füllt die zusammenhängende Region um das angeklickte Pixel der Pixel oder der Maske der gewählten Ebene mit der Sitzungsfarbe, innerhalb der Farbtoleranz und der Pixelauswahl. Die Füllung ist ein rückgängig machbarer Schritt, dessen Startpixel, Toleranz und Farbe im Verlauf bearbeitet werden können."))
            .action_interactive_job("fillRegion", InteractiveJobClassification::Migrated)
            .command(raster_internal_command("applyFilter", LocalizedLabel::native("Apply Filter", "Filter anwenden"), "document", ActionKind::Mutation))
            .action_describe("applyFilter", LocalizedLabel::native("Runs one image filter over the selected layer's pixels, within the pixel selection: invert, grayscale, clear or flip; brightness, contrast, saturation, gamma, blur, sharpen or Gaussian blur with an amount; unsharp mask with amount, radius and threshold; levels, curves, hue and saturation, color balance, threshold, posterize or noise with their parameters. The filter is one undoable edit whose filter and parameters stay editable in history.", "Wendet einen Bildfilter auf die Pixel der gewählten Ebene innerhalb der Pixelauswahl an: Invertieren, Graustufen, Leeren oder Spiegeln; Helligkeit, Kontrast, Sättigung, Gamma, Weichzeichnen oder Schärfen mit einer Stärke, Gaußscher Weichzeichner mit Radius; Unscharf maskieren mit Stärke, Radius und Schwellenwert; Tonwerte, Kurven, Farbton und Sättigung, Farbbalance, Schwellenwert, Tontrennung oder Rauschen mit ihren Parametern. Der Filter ist eine rückgängig machbare Bearbeitung, deren Filter und Parameter im Verlauf bearbeitbar bleiben."))
            .action_interactive_job("applyFilter", InteractiveJobClassification::Migrated)
            .command(raster_internal_command("transformImage", LocalizedLabel::native("Transform Image", "Bild umformen"), "document", ActionKind::Mutation))
            .action_describe("transformImage", LocalizedLabel::native("Rotates the selected layer's image a quarter turn, resizes it or crops it to a window. The layer keeps its place and scale on the canvas; the change is one undoable edit whose operation and extent can be edited in history.", "Dreht das Bild der gewählten Ebene um eine Vierteldrehung, skaliert es oder schneidet es auf ein Fenster zu. Die Ebene behält Lage und Maßstab auf der Leinwand; die Änderung ist ein rückgängig machbarer Schritt, dessen Operation und Ausmaß im Verlauf bearbeitet werden können."))
            .action_interactive_job("transformImage", InteractiveJobClassification::Migrated)
            .command(raster_internal_command("fillSelection", LocalizedLabel::native("Fill Selection", "Auswahl füllen"), "document", ActionKind::Mutation))
            .action_describe("fillSelection", LocalizedLabel::native("Fills the pixel selection of the selected layer's pixels or mask with the session colour (the mask value at the brush opacity), or the whole image without a selection. The fill is one undoable edit whose colour and selection can be edited in history.", "Füllt die Pixelauswahl der Pixel oder der Maske der gewählten Ebene mit der Sitzungsfarbe (dem Maskenwert mit der Pinseldeckkraft), ohne Auswahl das ganze Bild. Die Füllung ist ein rückgängig machbarer Schritt, dessen Farbe und Auswahl im Verlauf bearbeitet werden können."))
            .action_interactive_job("fillSelection", InteractiveJobClassification::Migrated)
            .command(raster_internal_command("paintGradient", LocalizedLabel::native("Paint Gradient", "Verlauf malen"), "document", ActionKind::Mutation))
            .action_describe("paintGradient", LocalizedLabel::native("Paints a linear or radial gradient from the session color to the secondary color over the selected layer's pixels or mask, from a start point to an end point, within the pixel selection. The gradient is one undoable edit whose points and colors can be edited in history.", "Malt einen linearen oder radialen Verlauf von der Sitzungsfarbe zur Sekundärfarbe auf die Pixel oder die Maske der gewählten Ebene, von einem Start- zu einem Endpunkt innerhalb der Pixelauswahl. Der Verlauf ist eine rückgängig machbare Bearbeitung, deren Punkte und Farben im Verlauf bearbeitet werden können."))
            .action_interactive_job("paintGradient", InteractiveJobClassification::Migrated)
            .command(raster_internal_command("retouchStroke", LocalizedLabel::native("Retouch Stroke", "Retuschestrich"), "document", ActionKind::Mutation))
            .action_describe("retouchStroke", LocalizedLabel::native("Clones, heals, smudges, dodges or burns the selected layer's pixels along one stroke with the session brush, within the pixel selection. The stroke is one undoable edit whose points and settings can be edited in history.", "Stempelt, repariert, verwischt, hellt ab oder dunkelt nach: die Pixel der gewählten Ebene entlang eines Strichs mit dem Sitzungspinsel, innerhalb der Pixelauswahl. Der Strich ist eine rückgängig machbare Bearbeitung, deren Punkte und Einstellungen im Verlauf bearbeitet werden können."))
            .action_interactive_job("retouchStroke", InteractiveJobClassification::Migrated)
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
            .command(semio_plugin::CommandDefinition::bounded_catalog("groupLayers", LocalizedLabel::native("Group Layers", "Ebenen gruppieren"), "document", ActionKind::Mutation))
            .command(semio_plugin::CommandDefinition::bounded_catalog("ungroupLayers", LocalizedLabel::native("Ungroup Layers", "Gruppierung aufheben"), "document", ActionKind::Mutation))
            .command(semio_plugin::CommandDefinition::bounded_catalog("raiseLayers", LocalizedLabel::native("Move Layers Up", "Ebenen nach oben"), "document", ActionKind::Mutation))
            .command(semio_plugin::CommandDefinition::bounded_catalog("lowerLayers", LocalizedLabel::native("Move Layers Down", "Ebenen nach unten"), "document", ActionKind::Mutation))
            .command(semio_plugin::CommandDefinition::bounded_catalog("layersToTop", LocalizedLabel::native("Layers to Top", "Ebenen ganz nach oben"), "document", ActionKind::Mutation))
            .command(semio_plugin::CommandDefinition::bounded_catalog("layersToBottom", LocalizedLabel::native("Layers to Bottom", "Ebenen ganz nach unten"), "document", ActionKind::Mutation))
            .command(semio_plugin::CommandDefinition::bounded_catalog("selectLayerAbove", LocalizedLabel::native("Select Layer Above", "Ebene darüber auswählen"), "document", ActionKind::View))
            .command(semio_plugin::CommandDefinition::bounded_catalog("selectLayerBelow", LocalizedLabel::native("Select Layer Below", "Ebene darunter auswählen"), "document", ActionKind::View))
            .command(semio_plugin::CommandDefinition::bounded_catalog("extendLayersAbove", LocalizedLabel::native("Extend Selection Up", "Auswahl nach oben erweitern"), "document", ActionKind::View))
            .command(semio_plugin::CommandDefinition::bounded_catalog("extendLayersBelow", LocalizedLabel::native("Extend Selection Down", "Auswahl nach unten erweitern"), "document", ActionKind::View))
            .command(semio_plugin::CommandDefinition::bounded_catalog("mergeLayers", LocalizedLabel::native("Merge Selected Layers", "Ausgewählte Ebenen vereinen"), "document", ActionKind::Mutation))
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
            .command(raster_internal_command("setFilterParameter", LocalizedLabel::native("Set Filter Parameter", "Filterparameter festlegen"), "document", ActionKind::View))
            .command(raster_internal_command("setPaintTool", LocalizedLabel::native("Set Tool Option", "Werkzeugoption festlegen"), "document", ActionKind::View))
            .command(raster_internal_command("setImageGrid", LocalizedLabel::native("Set Image Grid", "Bildraster festlegen"), "document", ActionKind::View))
            .command(semio_plugin::CommandDefinition::bounded_catalog("deleteSelection", LocalizedLabel::native("Delete", "Löschen"), "selection", ActionKind::Mutation))
            .command(semio_plugin::CommandDefinition::bounded_catalog("duplicateSelection", LocalizedLabel::native("Duplicate Selected Layer", "Ausgewählte Ebene duplizieren"), "document", ActionKind::Mutation))
            .command(semio_plugin::CommandDefinition::bounded_catalog("selectOpaquePixels", LocalizedLabel::native("Select Opaque Pixels", "Deckende Pixel auswählen"), "selection", ActionKind::View))
            .command(raster_internal_command("editLayerStyle", LocalizedLabel::native("Edit Layer Style", "Ebenenstil bearbeiten"), "document", ActionKind::Mutation))
            .command(semio_plugin::CommandDefinition::bounded_catalog("toggleDropShadow", LocalizedLabel::native("Drop Shadow", "Schlagschatten"), "document", ActionKind::Mutation))
            .command(semio_plugin::CommandDefinition::bounded_catalog("selectAllPixels", LocalizedLabel::native("Select All Pixels", "Alle Pixel auswählen"), "selection", ActionKind::View))
            .command(semio_plugin::CommandDefinition::bounded_catalog("deselectPixels", LocalizedLabel::native("Deselect Pixels", "Pixelauswahl aufheben"), "selection", ActionKind::View))
            .command(semio_plugin::CommandDefinition::bounded_catalog("invertPixelSelection", LocalizedLabel::native("Invert Pixel Selection", "Pixelauswahl umkehren"), "selection", ActionKind::View))
            .command(semio_plugin::CommandDefinition::bounded_catalog("increaseBrushSize", LocalizedLabel::native("Larger Brush", "Pinsel vergrößern"), "painting", ActionKind::View))
            .command(semio_plugin::CommandDefinition::bounded_catalog("decreaseBrushSize", LocalizedLabel::native("Smaller Brush", "Pinsel verkleinern"), "painting", ActionKind::View))
            .command(semio_plugin::CommandDefinition::bounded_catalog("swapColors", LocalizedLabel::native("Swap Colors", "Farben tauschen"), "painting", ActionKind::View))
            .command(raster_internal_command("setSecondaryColor", LocalizedLabel::native("Set Background Color", "Hintergrundfarbe festlegen"), "painting", ActionKind::View))
            .command(raster_internal_command("addTextLayer", LocalizedLabel::native("Add Text", "Text hinzufügen"), "document", ActionKind::Mutation))
            .action_describe("addTextLayer", LocalizedLabel::native("Adds a text layer at a canvas point with the session colour. The text stays editable until it is turned into pixels.", "Fügt an einer Stelle der Arbeitsfläche eine Textebene in der Sitzungsfarbe hinzu. Der Text bleibt bearbeitbar, bis er in Pixel umgewandelt wird."))
            .action_interactive_job("addTextLayer", InteractiveJobClassification::Migrated)
            .command(raster_internal_command("addShapeLayer", LocalizedLabel::native("Add Shape", "Form hinzufügen"), "document", ActionKind::Mutation))
            .action_describe("addShapeLayer", LocalizedLabel::native("Adds a rectangle, rounded rectangle, ellipse, line or polygon layer. The shape stays editable until it is turned into pixels.", "Fügt eine Ebene mit Rechteck, abgerundetem Rechteck, Ellipse, Linie oder Polygon hinzu. Die Form bleibt bearbeitbar, bis sie in Pixel umgewandelt wird."))
            .action_interactive_job("addShapeLayer", InteractiveJobClassification::Migrated)
            .command(raster_internal_command("editLayerContent", LocalizedLabel::native("Edit Text or Shape", "Text oder Form bearbeiten"), "document", ActionKind::Mutation))
            .action_describe("editLayerContent", LocalizedLabel::native("Changes the wording, font, colours or geometry of a text or shape layer and draws it again.", "Ändert Wortlaut, Schrift, Farben oder Maße einer Text- oder Formebene und zeichnet sie neu."))
            .action_interactive_job("editLayerContent", InteractiveJobClassification::Migrated)
            .command(raster_internal_command("rasterizeLayer", LocalizedLabel::native("Turn into Pixels", "In Pixel umwandeln"), "document", ActionKind::Mutation))
            .action_describe("rasterizeLayer", LocalizedLabel::native("Keeps the pixels of a text or shape layer and drops the editable text or shape. Undo restores it.", "Behält die Pixel einer Text- oder Formebene und verwirft den bearbeitbaren Text oder die Form. Rückgängig stellt sie wieder her."))
            .action_interactive_job("rasterizeLayer", InteractiveJobClassification::Migrated)
            .command(raster_internal_command("commitTextEdit", LocalizedLabel::native("Finish Text", "Text übernehmen"), "document", ActionKind::Mutation))
            .action_describe("commitTextEdit", LocalizedLabel::native("Writes what was typed on the canvas into a new or an existing text layer.", "Schreibt das auf der Arbeitsfläche Getippte in eine neue oder vorhandene Textebene."))
            .action_interactive_job("commitTextEdit", InteractiveJobClassification::Migrated)
            .command(raster_internal_command("setShapeKind", LocalizedLabel::native("Choose Shape", "Form wählen"), "painting", ActionKind::View))
            .action_describe("setShapeKind", LocalizedLabel::native("Chooses which shape the shape tool draws, for this session.", "Wählt für diese Sitzung, welche Form das Formwerkzeug zeichnet."))
            .action_interactive_job("setShapeKind", InteractiveJobClassification::Migrated)
            .command(raster_internal_command("beginTextEdit", LocalizedLabel::native("Start Typing", "Texteingabe beginnen"), "painting", ActionKind::View))
            .action_describe("beginTextEdit", LocalizedLabel::native("Opens the text editor on the canvas.", "Öffnet die Texteingabe auf der Arbeitsfläche."))
            .action_interactive_job("beginTextEdit", InteractiveJobClassification::Migrated)
            .command(raster_internal_command("cancelTextEdit", LocalizedLabel::native("Discard Typing", "Texteingabe verwerfen"), "painting", ActionKind::View))
            .action_describe("cancelTextEdit", LocalizedLabel::native("Closes the text editor on the canvas and keeps the layer as it was.", "Schließt die Texteingabe auf der Arbeitsfläche; die Ebene bleibt wie zuvor."))
            .action_interactive_job("cancelTextEdit", InteractiveJobClassification::Migrated)
            .action_describe("editLayerStyle", LocalizedLabel::native("Sets one effect or one of its members: shadow, inner shadow, outer or inner glow, colour or gradient overlay, or stroke.", "Setzt einen Effekt oder eine seiner Einstellungen: Schatten, Innenschatten, Schein außen oder innen, Farb- oder Verlaufsüberlagerung oder Kontur."))
            .action_interactive_job("editLayerStyle", InteractiveJobClassification::Migrated)
            .action_describe("toggleDropShadow", LocalizedLabel::native("Switches the drop shadow of the selected layers on or off.", "Schaltet den Schlagschatten der ausgewählten Ebenen ein oder aus."))
            .action_interactive_job("toggleDropShadow", InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("toggleOutline", LocalizedLabel::native("Stroke", "Kontur"), "document", ActionKind::Mutation))
            .action_describe("toggleOutline", LocalizedLabel::native("Switches the stroke of the selected layers on or off.", "Schaltet die Kontur der ausgewählten Ebenen ein oder aus."))
            .action_interactive_job("toggleOutline", InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("copyLayerStyle", LocalizedLabel::native("Copy Layer Style", "Ebenenstil kopieren"), "document", ActionKind::View))
            .action_describe("copyLayerStyle", LocalizedLabel::native("Keeps the effects of a layer for pasting.", "Merkt sich die Effekte einer Ebene zum Einfügen."))
            .action_interactive_job("copyLayerStyle", InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("pasteLayerStyle", LocalizedLabel::native("Paste Layer Style", "Ebenenstil einfügen"), "document", ActionKind::Mutation))
            .action_describe("pasteLayerStyle", LocalizedLabel::native("Replaces the effects of the selected layers with the copied ones.", "Ersetzt die Effekte der ausgewählten Ebenen durch die kopierten."))
            .action_interactive_job("pasteLayerStyle", InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("clearLayerStyle", LocalizedLabel::native("Clear Layer Style", "Ebenenstil löschen"), "document", ActionKind::Mutation))
            .action_describe("clearLayerStyle", LocalizedLabel::native("Removes every effect from the selected layers.", "Entfernt alle Effekte von den ausgewählten Ebenen."))
            .action_interactive_job("clearLayerStyle", InteractiveJobClassification::Migrated)
            .command_args("setActiveExample", vec![
                ActionArgDef::select("example_id", LocalizedLabel::native("Example", "Beispiel"), vec![
                    ActionArgOption::new("demo", LocalizedLabel::native("Demo", "Demo")),
                    ActionArgOption::new("emblem-study", LocalizedLabel::native("Emblem Study", "Emblemstudie")),
                    ActionArgOption::new("sunset", LocalizedLabel::native("Sunset", "Sonnenuntergang")),
                ]).required(),
            ])
            .command_args("addLayer", vec![
                ActionArgDef::select("kind", LocalizedLabel::native("Layer Kind", "Ebenenart"), vec![
                    ActionArgOption::new("pixel", LocalizedLabel::native("Pixel", "Pixel")),
                    ActionArgOption::new("group", LocalizedLabel::native("Group", "Gruppe")),
                    ActionArgOption::new("adjustment", LocalizedLabel::native("Brightness/Contrast", "Helligkeit/Kontrast")),
                    ActionArgOption::new("levels", LocalizedLabel::native("Levels", "Tonwertkorrektur")),
                    ActionArgOption::new("curves", LocalizedLabel::native("Curves", "Gradationskurven")),
                    ActionArgOption::new("hueSaturation", LocalizedLabel::native("Hue/Saturation", "Farbton/Sättigung")),
                    ActionArgOption::new("colorBalance", LocalizedLabel::native("Color Balance", "Farbbalance")),
                    ActionArgOption::new("threshold", LocalizedLabel::native("Threshold", "Schwellenwert")),
                    ActionArgOption::new("posterize", LocalizedLabel::native("Posterize", "Tontrennung")),
                    ActionArgOption::new("noise", LocalizedLabel::native("Noise", "Rauschen")),
                    ActionArgOption::new("exposure", LocalizedLabel::native("Exposure", "Belichtung")),
                    ActionArgOption::new("vibrance", LocalizedLabel::native("Vibrance", "Dynamik")),
                    ActionArgOption::new("lut", LocalizedLabel::native("Colour lookup", "Farbtabelle")),
                ]).required().default_value(&"pixel"),
            ])
            .action_describe("addLayer", LocalizedLabel::native("Adds a new raster layer to the image — a pixel layer, a group, or an adjustment layer.", "Fügt dem Bild eine neue Rasterebene hinzu — Pixelebene, Gruppe oder Anpassungsebene."))
            .action_use_when("addLayer", vec!["add a pixel layer".into(), "add an adjustment layer".into(), "new layer in the image".into()])
            .action_describe("setActiveExample", LocalizedLabel::native("Replaces the whole image with one of the plugin's declared playground examples.", "Ersetzt das gesamte Bild durch eines der deklarierten Beispiele des Plugins."))
            .action_use_when("patchLayer", vec!["rename a layer".into(), "change the layer opacity".into(), "set the blend mode".into()])
            .action_describe("setBrushSize", LocalizedLabel::native("Sets the painting brush diameter for this session.", "Legt den Pinseldurchmesser für diese Sitzung fest."))
            .action_describe("setFillTolerance", LocalizedLabel::native("Sets how far a pixel's colour may differ from the clicked pixel for the bucket to fill it, for this session.", "Legt fest, wie weit die Farbe eines Pixels vom angeklickten Pixel abweichen darf, damit der Farbeimer ihn füllt, für diese Sitzung."))
            .action_describe("setSelectionRadius", LocalizedLabel::native("Sets how far grow, shrink and feather reach from the selection edge, for this session.", "Legt fest, wie weit Erweitern, Verkleinern und weiche Kante von der Auswahlkante reichen, für diese Sitzung."))
            .action_describe("setBrushOpacity", LocalizedLabel::native("Sets the painting brush opacity for this session.", "Legt die Pinseldeckkraft für diese Sitzung fest."))
            .action_describe("deleteSelection", LocalizedLabel::native("Clears the selected pixels of the selected layer, or deletes the layer when no pixels are selected.", "Leert die ausgewählten Pixel der ausgewählten Ebene oder löscht die Ebene, wenn keine Pixel ausgewählt sind."))
            .action_describe("duplicateSelection", LocalizedLabel::native("Copies the selected layer and inserts the copy above it.", "Kopiert die ausgewählte Ebene und fügt die Kopie darüber ein."))
            .action_describe("selectOpaquePixels", LocalizedLabel::native("Selects the opaque pixels of the selected layer, its mask included.", "Wählt die deckenden Pixel der ausgewählten Ebene samt Maske aus."))
            .action_describe("selectAllPixels", LocalizedLabel::native("Selects every pixel of the selected layer in the current edit target.", "Wählt alle Pixel der ausgewählten Ebene im aktuellen Bearbeitungsziel aus."))
            .action_describe("deselectPixels", LocalizedLabel::native("Drops the pixel selection.", "Hebt die Pixelauswahl auf."))
            .action_describe("invertPixelSelection", LocalizedLabel::native("Selects exactly the pixels that are not selected on the selected layer.", "Wählt auf der ausgewählten Ebene genau die nicht ausgewählten Pixel aus."))
            .action_describe("increaseBrushSize", LocalizedLabel::native("Makes the brush one step larger.", "Vergrößert den Pinsel um eine Stufe."))
            .action_describe("decreaseBrushSize", LocalizedLabel::native("Makes the brush one step smaller.", "Verkleinert den Pinsel um eine Stufe."))
            .action_describe("swapColors", LocalizedLabel::native("Exchanges the foreground and background colors.", "Vertauscht Vorder- und Hintergrundfarbe."))
            .action_describe("setSecondaryColor", LocalizedLabel::native("Sets the background color for this session.", "Legt die Hintergrundfarbe für diese Sitzung fest."))
            .action_destructive("deleteLayer")
            .action_destructive("deleteSelection")
            .action_destructive("exportPng")
            .action_destructive("exportJpeg")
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
            .action_interactive_job("groupLayers", InteractiveJobClassification::Migrated)
            .action_interactive_job("ungroupLayers", InteractiveJobClassification::Migrated)
            .action_interactive_job("raiseLayers", InteractiveJobClassification::Migrated)
            .action_interactive_job("lowerLayers", InteractiveJobClassification::Migrated)
            .action_interactive_job("layersToTop", InteractiveJobClassification::Migrated)
            .action_interactive_job("layersToBottom", InteractiveJobClassification::Migrated)
            .action_interactive_job("selectLayerAbove", InteractiveJobClassification::Migrated)
            .action_interactive_job("selectLayerBelow", InteractiveJobClassification::Migrated)
            .action_interactive_job("extendLayersAbove", InteractiveJobClassification::Migrated)
            .action_interactive_job("extendLayersBelow", InteractiveJobClassification::Migrated)
            .action_interactive_job("mergeLayers", InteractiveJobClassification::Migrated)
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
            .action_interactive_job("selectOpaquePixels", InteractiveJobClassification::Migrated)
            .action_interactive_job("selectAllPixels", InteractiveJobClassification::Migrated)
            .action_interactive_job("deselectPixels", InteractiveJobClassification::Migrated)
            .action_interactive_job("invertPixelSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("increaseBrushSize", InteractiveJobClassification::Migrated)
            .action_interactive_job("decreaseBrushSize", InteractiveJobClassification::Migrated)
            .action_interactive_job("swapColors", InteractiveJobClassification::Migrated)
            .action_interactive_job("setSecondaryColor", InteractiveJobClassification::Migrated)
            .action_interactive_job("setFilterKind", InteractiveJobClassification::Migrated)
            .action_interactive_job("setFilterParameter", InteractiveJobClassification::Migrated)
            .action_interactive_job("setPaintTool", InteractiveJobClassification::Migrated)
            .action_interactive_job("setImageGrid", InteractiveJobClassification::Migrated)
            .action_interactive_job("setActiveExample", InteractiveJobClassification::Migrated)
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
            .keybinding("mod+g", "groupLayers")
            .keybinding("mod+shift+g", "ungroupLayers")
            .keybinding("mod+shift+arrowup", "raiseLayers")
            .keybinding("mod+shift+arrowdown", "lowerLayers")
            .keybinding("mod+alt+arrowup", "layersToTop")
            .keybinding("mod+alt+arrowdown", "layersToBottom")
            .keybinding("mod+alt+c", "copyLayerStyle")
            .keybinding("mod+alt+b", "pasteLayerStyle")
            .keybinding("alt+arrowup", "selectLayerAbove")
            .keybinding("alt+arrowdown", "selectLayerBelow")
            .keybinding("alt+shift+arrowup", "extendLayersAbove")
            .keybinding("alt+shift+arrowdown", "extendLayersBelow")
            .keybinding("mod+e", "mergeLayers")
            .keybinding("mod+a", "selectAllPixels")
            .keybinding("shift+a", "selectOpaquePixels")
            .keybinding("shift+s", "toggleDropShadow")
            .keybinding("shift+o", "toggleOutline")
            .keybinding("mod+d", "deselectPixels")
            .keybinding("mod+shift+i", "invertPixelSelection")
            .keybinding("]", "increaseBrushSize")
            .keybinding("[", "decreaseBrushSize")
            .keybinding("x", "swapColors")
            .keybinding_with_args("escape", "setFilterParameter", semio_framework_value::DslValue::Object(vec![("name".into(), semio_framework_value::DslValue::String(String::new())), ("value".into(), semio_framework_value::DslValue::Null)]));
    let builder = crate::modes::edit::RASTER_TOOL_DEFINITIONS.iter().fold(builder, |builder, (id, name, icon, keys)| {
        builder.tool(semio_plugin::ToolDefinition { id: (*id).into(), label: LocalizedLabel::native(name[0], name[1]), icon_id: (*icon).into(), keys: Some((*keys).into()), run: None })
    });
    let mut definition = semio_s_artifact_raster_raster_editor_commands_2::RASTER_LAYER_COMMAND_DESCRIPTIONS.iter().fold(builder, |builder, (id, text)| builder.action_describe(*id, LocalizedLabel::native(text[0], text[1]))).build_definition();
    semio_plugin::declare_natural_open_extensions(&mut definition, RASTER_PSD_CODEC, &[".psb"]);
    definition.commands.push(semio_framework::media_file_export_command_definition(
        semio_framework::EXPORT_MEDIA_FILE_ACTION_ID, LocalizedLabel::native("Export Photoshop File", "Photoshop-Datei exportieren"),
        semio_plugin::NATURAL_FILE_PORT, "image.psd", RASTER_PSD_CODEC.media_type, RASTER_PSD_CODEC.format_kind,
    ).with_in_palette(false));
    definition
}
//#endregion 🔖️Manifest

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod shortcut_tests;
