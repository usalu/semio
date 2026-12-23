//! 🧱️ Create layout app: the manifest stitch that builds the layout app definition from the per node definitions..

use semio_framework::InteractiveJobClassification;
use semio_plugin::{ActionArgDef,ActionArgOption,ActionDefinition,ActionKind,ArtifactKindSpec,Editor,GranularityDefinition,HierarchyProvider,HoverSpec,InteractionDefinition,InteractionRef,MediaClass,MediaForm,MediaType,MergeMode,OsMediaCapability,SelectionMethod,SelectionMode,SelectionSpec};
use semio_ui_locale::LocalizedLabel;
use semio_s_artifact_layout_layout_editor_commands::{cards,import_file,LAYOUT_GRANULARITY_ELEMENT,LAYOUT_INTERACTION_ELEMENTS};
use semio_s_artifact_layout_layout_editor_commands::modes::edit;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::{blueprint,preview};
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::LAYOUT_PLAY_WINDOW_BLUEPRINT;
use semio_s_artifact_layout_layout_editor_panels::{catalogue as catalogue_panel,document as document_panel,inspection as inspection_panel,preflight as preflight_panel};

fn layout_internal_action(id:&str,label:impl Into<LocalizedLabel>,kind:ActionKind)->ActionDefinition {
    ActionDefinition { in_palette:false, ..ActionDefinition::bounded_catalog(id,label,kind) }
}

fn layout_internal_command(id:&str,label:impl Into<LocalizedLabel>,category:&str,kind:ActionKind)->semio_plugin::CommandDefinition {
    semio_plugin::CommandDefinition { in_palette:false, ..semio_plugin::CommandDefinition::bounded_catalog(id,label,category,kind) }
}

/// 🗂️ The kinds `addFrame` offers: the built-in tools, then one per registered card.
fn frame_kind_options() -> Vec<ActionArgOption> {
    [("rect", "Rectangle", "Rechteck"), ("text", "Text Frame", "Textrahmen")]
        .into_iter()
        .map(|(value, en, de)| ActionArgOption::new(value, LocalizedLabel::native(en, de)))
        .chain(cards::entries().iter().map(|card| ActionArgOption::new(cards::catalogue_id(card), LocalizedLabel::native(card.descriptor.label.en, card.descriptor.label.de))))
        .collect()
}

/// 🔎️ What a person would type to find `addFrame`, including every card's name in both languages.
fn frame_search_phrases() -> Vec<String> {
    ["add a frame", "add a text frame", "Rahmen hinzufügen"]
        .into_iter()
        .map(str::to_string)
        .chain(cards::entries().iter().flat_map(|card| [format!("add {}", card.descriptor.label.en), format!("{} hinzufügen", card.descriptor.label.de)]))
        .collect()
}

//#region 🔖️Manifest
/// 🧲️ Blueprint gesture actions update one window. Transform commands commit geometry to the shared document.
/// 🧱️ The manifest stitch: one call per taxonomy node, each sourced from that node's own `definition()`.
/// Only the leaf action/keybinding declarations (which have no dedicated `_def` passthrough) are written
/// out inline.
pub fn create_layout_app() -> semio_plugin::AppDefinition {
    Editor::builder(semio_s_artifact_layout_layout_model::LAYOUT_DIALECT)
            .artifact_kind(ArtifactKindSpec {
                id: "2d.layout".into(),
                label: LocalizedLabel::native("Layout", "Layout"),
                source_format: "layout.layout".into(),
                component_kind: "layout".into(),
                dimension: "2d".into(),
                media_capability: OsMediaCapability::MeshOnly,
                media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Vector },
                schema: "layout.layout".into(),
                export_formats: vec![],
                import_formats: vec![],
                export_stdio_kinds: ["stdio.svg", "stdio.png", "stdio.pdf", "stdio.step", "stdio.idml", "stdio.dxf", "stdio.dwg"].into_iter().map(str::to_string).collect(),
                import_stdio_kinds: ["stdio.svg", "stdio.pdf", "stdio.step", "stdio.idml", "stdio.dxf", "stdio.dwg"].into_iter().map(str::to_string).collect(),
            })
            .document(["semio", "layout"])
            .icon_id("layout")
            .mode_def(edit::definition())
            .default_mode_id(edit::LAYOUT_PLAY_MODE_EDIT)
            .window_kind_def(blueprint::definition())
            .window_kind_def(preview::definition())
            .tool(edit::tools::select::definition())
            .tool(edit::tools::transform::definition())
            .default_layout(edit::layout())
            .panel_tab_def(document_panel::definition())
            .panel_tab_def(catalogue_panel::definition())
            .panel_tab_def(preflight_panel::definition())
            .panel_tab_def(inspection_panel::definition())
            .mutation_command("addFrame", LocalizedLabel::native("Add Frame", "Rahmen hinzufügen"), "document")
            .command(semio_plugin::CommandDefinition::bounded_catalog("addPage", LocalizedLabel::native("Add Page", "Seite hinzufügen"), "document", ActionKind::Mutation).with_keys("mod+alt+n"))
            .command_args("addPage", vec![ActionArgDef::text("afterPageId", LocalizedLabel::native("After Page", "Nach Seite"))])
            .command_args("addFrame", vec![
                ActionArgDef::select("kind", LocalizedLabel::native("Kind", "Art"), frame_kind_options()).default_value(&"rect"),
                ActionArgDef::number("x", LocalizedLabel::native("X", "X")),
                ActionArgDef::number("y", LocalizedLabel::native("Y", "Y")),
                ActionArgDef::text("pageId", LocalizedLabel::native("Page", "Seite")),
            ])
            .shell_command("pickImage", LocalizedLabel::native("Place Image", "Bild platzieren"), "document")
            .shell_command("exportPng", LocalizedLabel::native("Export Png", "Png exportieren"), "transfer")
            .shell_command("exportSvg", LocalizedLabel::native("Export Svg", "Svg exportieren"), "transfer")
            .shell_command("exportPdf", LocalizedLabel::native("Export Pdf", "Pdf exportieren"), "transfer")
            .shell_command("exportStep", LocalizedLabel::native("Export STEP", "STEP exportieren"), "transfer")
            .shell_command("exportIdml", LocalizedLabel::native("Export IDML", "IDML exportieren"), "transfer")
            .shell_command("exportDxf", LocalizedLabel::native("Export DXF", "DXF exportieren"), "transfer")
            .shell_command("exportDwg", LocalizedLabel::native("Export DWG", "DWG exportieren"), "transfer")
            .shell_command("exportPackage", LocalizedLabel::native("Export Package", "Paket exportieren"), "transfer")
            .command(layout_internal_command("patchPage", LocalizedLabel::native("Patch Page", "Seite aktualisieren"), "document", ActionKind::Mutation))
            .command(layout_internal_command("patchFrame", LocalizedLabel::native("Patch Frame", "Rahmen aktualisieren"), "document", ActionKind::Mutation))
            .command(layout_internal_command("patchDocument", LocalizedLabel::native("Patch Document", "Dokument aktualisieren"), "document", ActionKind::Mutation))
            .command(semio_plugin::CommandDefinition { in_palette: false, ..semio_plugin::CommandDefinition::bounded_catalog("deleteSelection", LocalizedLabel::native("Delete Selection", "Auswahl löschen"), "selection", ActionKind::Mutation) }.destructive().with_keys("delete").with_keys("backspace"))
            .action_with(layout_internal_action("canvasDrop", LocalizedLabel::native("Canvas Drop", "Ablegen auf Leinwand"), ActionKind::Mutation))
            .command(layout_internal_command("importFile", LocalizedLabel::native("Import File", "Datei importieren"), "document", ActionKind::Mutation))
            .command_args("importFile", [ActionArgDef::media_clipboard(&import_file::media_types(), import_file::MAX_FILE_BYTES), ActionArgDef::file_drop(&import_file::drop_types().iter().map(String::as_str).collect::<Vec<_>>(), import_file::MAX_FILE_BYTES)].concat())
            .action_with(layout_internal_action("setActivePage", LocalizedLabel::native("Set Active Page", "Aktive Seite festlegen"), ActionKind::View))
            .command(layout_internal_command("focusPreflightIssue", LocalizedLabel::native("Focus Preflight Issue", "Preflight-Problem fokussieren"), "document", ActionKind::View))
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::new("canvasPointerDown", LocalizedLabel::native("Canvas Pointer Down", "Leinwand-Zeiger gedrückt"), ActionKind::View, "mouse-pointer") })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::new("canvasPointerMove", LocalizedLabel::native("Canvas Pointer Move", "Leinwand-Zeiger bewegen"), ActionKind::View, "mouse-pointer") })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::new("canvasPointerUp", LocalizedLabel::native("Canvas Pointer Up", "Leinwand-Zeiger losgelassen"), ActionKind::View, "mouse-pointer") })
            .action_with(layout_internal_action("canvasDragOver", LocalizedLabel::native("Canvas Drag Over", "Ziehen über Leinwand"), ActionKind::View))
            .action_with(layout_internal_action("canvasDragLeave", LocalizedLabel::native("Canvas Drag Leave", "Ziehen verlässt Leinwand"), ActionKind::View))
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::new("setCamera", LocalizedLabel::native("Set Camera", "Kamera festlegen"), ActionKind::View, "camera") })
            .action_describe("pickImage", LocalizedLabel::native("Opens the image file picker in the running app and places the chosen file in the layout; takes no arguments and needs a person to choose the file.", "Öffnet die Bilddateiauswahl in der laufenden App und platziert die gewählte Datei im Layout; braucht keine Argumente, die Datei muss eine Person auswählen."))
            .action_describe("addPage", LocalizedLabel::native("Appends a new page to the layout document.", "Fügt dem Layoutdokument eine neue Seite hinzu."))
            .action_use_when("addPage", vec!["add a page".into(), "new page in the layout".into()])
            .action_describe("addFrame", LocalizedLabel::native("Places a new frame on a page — the box that holds an image, a text block or a nested artifact.", "Platziert einen neuen Rahmen auf einer Seite — den Kasten für Bild, Textblock oder eingebettetes Artefakt."))
            .action_use_when("addFrame", frame_search_phrases())
            .action_describe("patchPage", LocalizedLabel::native("Sets one named property of one page — its size, orientation, margins or name.", "Setzt eine benannte Eigenschaft einer Seite — Größe, Ausrichtung, Ränder oder Name."))
            .action_use_when("patchPage", vec!["make the page A4".into(), "change the page margins".into()])
            .action_describe("patchFrame", LocalizedLabel::native("Sets one named property of one frame — its position, size, content binding or style.", "Setzt eine benannte Eigenschaft eines Rahmens — Position, Größe, Inhaltsbindung oder Stil."))
            .action_use_when("patchFrame", vec!["move a frame".into(), "resize this frame".into()])
            .action_describe("importFile", LocalizedLabel::native("Places a dropped or pasted file on the active page as the card that reads it.", "Platziert eine abgelegte oder eingefügte Datei auf der aktiven Seite als die Karte, die sie liest."))
            .action_describe("patchDocument", LocalizedLabel::native("Sets one named property of the layout document — its name, print target, or data fields.", "Setzt eine benannte Eigenschaft des Layoutdokuments — Name, Druckziel oder Datenfelder."))
            .action_use_when("patchDocument", vec!["rename the layout".into(), "set the print target".into()])
            .action_describe("deleteSelection", LocalizedLabel::native("Removes the selected frames from the layout.", "Entfernt die ausgewählten Rahmen aus dem Layout."))
            .action_describe("exportPdf", LocalizedLabel::native("Renders the whole layout to a downloadable PDF.", "Rendert das gesamte Layout in eine herunterladbare PDF-Datei."))
            .action_use_when("exportPdf", vec!["export the document as pdf".into(), "print this layout to pdf".into()])
            .action_describe("exportPng", LocalizedLabel::native("Renders the layout to downloadable PNG raster images.", "Rendert das Layout in herunterladbare PNG-Rasterbilder."))
            .action_describe("exportSvg", LocalizedLabel::native("Renders the layout to a downloadable SVG vector document.", "Rendert das Layout in ein herunterladbares SVG-Vektordokument."))
            .action_describe("exportStep", LocalizedLabel::native("Exports the active page geometry and text annotations as STEP.", "Exportiert Geometrie und Textanmerkungen der aktiven Seite als STEP."))
            .action_describe("exportIdml", LocalizedLabel::native("Exports editable pages, text and supported assets as an IDML package.", "Exportiert bearbeitbare Seiten, Text und unterstützte Assets als IDML-Paket."))
            .action_destructive("exportPng")
            .action_destructive("exportSvg")
            .action_destructive("exportPdf")
            .action_destructive("exportPackage")
            .action_destructive("exportStep")
            .action_destructive("exportIdml")
            .action_describe("exportDxf", LocalizedLabel::native("Exports the page geometry as DXF; fills, colours and images are not carried.", "Exportiert die Seitengeometrie als DXF; Füllungen, Farben und Bilder entfallen."))
            .action_describe("exportDwg", LocalizedLabel::native("Exports the page geometry as DWG; fills, colours and images are not carried.", "Exportiert die Seitengeometrie als DWG; Füllungen, Farben und Bilder entfallen."))
            .action_describe("exportPackage", LocalizedLabel::native("Bundles the layout and every asset it references into one downloadable package.", "Bündelt das Layout und alle referenzierten Assets in ein herunterladbares Paket."))
            .action_describe("setActivePage", LocalizedLabel::native("Brings one page of the layout into view.", "Holt eine Seite des Layouts in die Ansicht."))
            .action_describe("focusPreflightIssue", LocalizedLabel::native("Selects the frame of one reported preflight issue and frames it in every Blueprint window.", "Wählt den Rahmen eines gemeldeten Preflight-Problems aus und zeigt ihn in jedem Blueprint-Fenster."))
            .action_audience("canvasDrop", semio_plugin::CapabilityAudience::Input)
            .action_audience("canvasDragOver", semio_plugin::CapabilityAudience::Input)
            .action_audience("canvasDragLeave", semio_plugin::CapabilityAudience::Input)
            .action_audience("canvasPointerDown", semio_plugin::CapabilityAudience::Input)
            .action_audience("canvasPointerMove", semio_plugin::CapabilityAudience::Input)
            .action_audience("canvasPointerUp", semio_plugin::CapabilityAudience::Input)
            .action_interactive_job("setActivePage", InteractiveJobClassification::Migrated)
            .action_interactive_job("focusPreflightIssue", InteractiveJobClassification::Migrated)
            .action_interactive_job("canvasPointerUp", InteractiveJobClassification::Migrated)
            .action_interactive_job("canvasDragOver", InteractiveJobClassification::Migrated)
            .action_interactive_job("canvasDragLeave", InteractiveJobClassification::Migrated)
            .action_interactive_job("setCamera", InteractiveJobClassification::Migrated)
            .action_interactive_job("exportPng", InteractiveJobClassification::Migrated)
            .action_interactive_job("exportSvg", InteractiveJobClassification::Migrated)
            .action_interactive_job("exportPdf", InteractiveJobClassification::Migrated)
            .action_interactive_job("exportStep", InteractiveJobClassification::Migrated)
            .action_interactive_job("exportIdml", InteractiveJobClassification::Migrated)
            .action_interactive_job("exportDxf", InteractiveJobClassification::Migrated)
            .action_interactive_job("exportDwg", InteractiveJobClassification::Migrated)
            .action_interactive_job("exportPackage", InteractiveJobClassification::Migrated)
            .action_interactive_job("pickImage", InteractiveJobClassification::Migrated)
            .action_interactive_job("addFrame", InteractiveJobClassification::Migrated)
            .action_interactive_job("addPage", InteractiveJobClassification::Migrated)
            .action_interactive_job("patchPage", InteractiveJobClassification::Migrated)
            .action_interactive_job("patchFrame", InteractiveJobClassification::Migrated)
            .action_interactive_job("patchDocument", InteractiveJobClassification::Migrated)
            .action_interactive_job("deleteSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("importFile", InteractiveJobClassification::Migrated)
            .action_interactive_job("canvasDrop", InteractiveJobClassification::Migrated)
            .action_interactive_job("canvasPointerDown", InteractiveJobClassification::Migrated)
            .action_interactive_job("canvasPointerMove", InteractiveJobClassification::Migrated)
            .command(layout_internal_command("translateSelection", LocalizedLabel::native("Translate Selection", "Auswahl verschieben"), "selection", ActionKind::Mutation))
            .command(layout_internal_command("rotateSelection", LocalizedLabel::native("Rotate Selection", "Auswahl drehen"), "selection", ActionKind::Mutation))
            .command(layout_internal_command("scaleSelection", LocalizedLabel::native("Scale Selection", "Auswahl skalieren"), "selection", ActionKind::Mutation))
            .action_with(layout_internal_action("streamTranslateSelection", LocalizedLabel::native("Preview Move", "Verschieben vorschauen"), ActionKind::View))
            .action_audience("streamTranslateSelection", semio_plugin::CapabilityAudience::Input)
            .action_interactive_job("streamTranslateSelection", InteractiveJobClassification::Migrated)
            .action_with(layout_internal_action("streamRotateSelection", LocalizedLabel::native("Preview Rotation", "Drehen vorschauen"), ActionKind::View))
            .action_audience("streamRotateSelection", semio_plugin::CapabilityAudience::Input)
            .action_interactive_job("streamRotateSelection", InteractiveJobClassification::Migrated)
            .action_with(layout_internal_action("streamScaleSelection", LocalizedLabel::native("Preview Scale", "Skalieren vorschauen"), ActionKind::View))
            .action_audience("streamScaleSelection", semio_plugin::CapabilityAudience::Input)
            .action_interactive_job("streamScaleSelection", InteractiveJobClassification::Migrated)
            .action_with(layout_internal_action("abortTransform", LocalizedLabel::native("Cancel Transform", "Transformation abbrechen"), ActionKind::View))
            .action_audience("abortTransform", semio_plugin::CapabilityAudience::Input)
            .action_interactive_job("abortTransform", InteractiveJobClassification::Migrated)
            .action_interactive_job("translateSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("rotateSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("scaleSelection", InteractiveJobClassification::Migrated)
            .action_describe("translateSelection", LocalizedLabel::native("Moves the selected frames by a delta in page units.", "Verschiebt die ausgewählten Rahmen um einen Versatz in Seiteneinheiten."))
            .action_use_when("translateSelection", vec!["move the selected frames".into(), "shift this frame to the right".into()])
            .action_describe("rotateSelection", LocalizedLabel::native("Rotates the selected frames by an angle in radians about the centroid of their centres.", "Dreht die ausgewählten Rahmen um einen Winkel im Bogenmaß um den Schwerpunkt ihrer Mittelpunkte."))
            .action_describe("scaleSelection", LocalizedLabel::native("Scales the selected frames by a factor per axis about the centroid of their centres.", "Skaliert die ausgewählten Rahmen um einen Faktor je Achse um den Schwerpunkt ihrer Mittelpunkte."))
            .utility(edit::windows::pan::definition())
            .action_with(edit::windows::zoom::page_definition())
            .action_with(edit::windows::zoom::selection_definition())
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::new("setWindowOption", LocalizedLabel::native("Set Window Option", "Fensteroption festlegen"), ActionKind::View, "settings") })
            .command(layout_internal_command("clearPageDrawing", LocalizedLabel::native("Clear Page Drawing", "Seitenzeichnung entfernen"), "document", ActionKind::Mutation).destructive())
            .action_describe("clearPageDrawing", LocalizedLabel::native("Removes the Drawing of one named page from the layout.", "Entfernt die Zeichnung einer benannten Seite aus dem Layout."))
            .action_interactive_job("clearPageDrawing", InteractiveJobClassification::Migrated)
            .command(layout_internal_command("createPageDrawing", LocalizedLabel::native("Create Page Drawing", "Seitenzeichnung anlegen"), "document", ActionKind::Mutation))
            .action_describe("createPageDrawing", LocalizedLabel::native("Gives one named page without a Drawing an empty one in the size of the page.", "Gibt einer benannten Seite ohne Zeichnung eine leere in Seitengrösse."))
            .action_interactive_job("createPageDrawing", InteractiveJobClassification::Migrated)
            .command(layout_internal_command("setTransformHandle", LocalizedLabel::native("Set Transform Handle", "Transformationsgriff festlegen"), "settings", ActionKind::Mutation))
            .action_describe("zoomToPage", LocalizedLabel::native("Fits the active page into the window.", "Passt die aktive Seite in das Fenster ein."))
            .action_use_when("zoomToPage", vec!["fit the page".into(), "show the whole page".into()])
            .action_describe("zoomToSelection", LocalizedLabel::native("Fits the selected frames into the window.", "Passt die ausgewählten Rahmen in das Fenster ein."))
            .action_use_when("zoomToSelection", vec!["zoom to the selected frames".into(), "frame the selection".into()])
            .action_describe("setWindowOption", LocalizedLabel::native("Switches one chrome option of the Blueprint window: guides, margins or inherited-frame strokes.", "Schaltet eine Anzeigeoption des Entwurfsfensters um: Hilfslinien, Ränder oder Striche geerbter Rahmen."))
            .action_interactive_job("zoomToPage", InteractiveJobClassification::Migrated)
            .action_interactive_job("zoomToSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("setWindowOption", InteractiveJobClassification::Migrated)
            .action_describe("setTransformHandle", LocalizedLabel::native("Arms or disarms one handle of the Transform tool's gumball (move axes, rotate, scale axes or uniform scale) for every window.", "Schaltet einen Griff des Transformieren-Werkzeugs (Verschiebeachsen, Drehen, Skalierachsen oder gleichmäßiges Skalieren) für alle Fenster ein oder aus."))
            .action_interactive_job("setTransformHandle", InteractiveJobClassification::Migrated)
            .window_kind_action_refs(LAYOUT_PLAY_WINDOW_BLUEPRINT, vec![
                "streamTranslateSelection".into(), "streamRotateSelection".into(), "streamScaleSelection".into(), "abortTransform".into(),
                "setActivePage".into(), "setCamera".into(), "zoomToPage".into(), "zoomToSelection".into(), "setWindowOption".into(),
                "canvasPointerDown".into(), "canvasPointerMove".into(), "canvasPointerUp".into(),
                "canvasDragOver".into(), "canvasDragLeave".into(), "canvasDrop".into(),
            ])
            .window_kind_action_refs(preview::LAYOUT_PLAY_WINDOW_PREVIEW, vec!["setActivePage".into(), "setCamera".into(), "zoomToPage".into()])
            .interaction(InteractionDefinition {
                id: LAYOUT_INTERACTION_ELEMENTS.into(),
                label: LocalizedLabel::native("Elements", "Elemente"),
                granularities: vec![GranularityDefinition { id: LAYOUT_GRANULARITY_ELEMENT.into(), label: LocalizedLabel::native("Element", "Element"), icon_id: "square".into() }],
                hierarchy: HierarchyProvider::Topology,
                hover: HoverSpec::default(),
                selection: SelectionSpec {
                    modes: vec![SelectionMode::Multiple, SelectionMode::Single],
                    methods: vec![SelectionMethod::Pick],
                    merges: vec![MergeMode::Replace, MergeMode::Invertive],
                    transitive: false,
                    broadcast: true,
                },
            })
            .window_kind_interactions(LAYOUT_PLAY_WINDOW_BLUEPRINT, vec![InteractionRef::new(LAYOUT_INTERACTION_ELEMENTS)])
            .io(semio_s_artifact_layout_layout_engine::layout_io())
            .build_definition()
}
//#endregion 🔖️Manifest
