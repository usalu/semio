//! 🪟️ PDF page editor windows: the page and inspector window definitions, their rendering and the document layout.

use semio_plugin::{WindowLayoutNode, Axis};
use super::*;
use semio_plugin::{tree_window_indexed_section, TreeWindows};

//#region 🪟️Windows
/// 🎬️ One canvas pointer gesture: a window action carrying the pointer position of the page canvas.
fn edit_action(id: &str, en: &str, de: &str, args: Vec<ActionArgDef>) -> ActionDefinition {
    let mut definition = ActionDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), ActionKind::Mutation).with_args(args);
    definition.semantics.execution.interactive_job = semio_plugin::InteractiveJobClassification::Migrated;
    definition
}

/// 🎬️ One document edit verb: a bounded whole-artifact mutation every pane commits through the shared worker job.
fn edit_command(id: &str, en: &str, de: &str, args: Vec<ActionArgDef>) -> CommandDefinition {
    let mut definition = CommandDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), "document", ActionKind::Mutation).with_args(args);
    definition.semantics.execution.interactive_job = semio_plugin::InteractiveJobClassification::Migrated;
    definition
}

/// 🪟 The page window: a canvas that owns exactly the actions only it dispatches (its pointer gestures, the view tools and the presence lane). The document edits it publishes are [`edit_command_definitions`], declared once on the app roster.
pub fn window_definition() -> WindowKindDefinition {
    let coordinates = || vec![ActionArgDef::number("x", LocalizedLabel::native("X", "X")), ActionArgDef::number("y", LocalizedLabel::native("Y", "Y")), ActionArgDef::number("worldX", LocalizedLabel::native("Scene X", "Szene X")), ActionArgDef::number("worldY", LocalizedLabel::native("Scene Y", "Szene Y"))];
    let mut definition = WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Page", "Seite"),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "file-text".into(),
        options: WindowOptions::default(),
        actions: vec![
            edit_action("canvasPointerDown", "Canvas Pointer Down", "Leinwandzeiger", coordinates()).input_event(),
            edit_action("canvasPointerMove", "Canvas Pointer Move", "Leinwandzeiger bewegt", coordinates()).input_event(),
            edit_action("canvasPointerUp", "Canvas Pointer Up", "Leinwandzeiger losgelassen", coordinates()).input_event(),
            edit_action("canvasDoubleClick", "Canvas Double Click", "Leinwand-Doppelklick", coordinates()).input_event(),
        ],
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    };
    definition.actions.extend(view_action_definitions().into_iter().filter(|action| action.id != CONTINUE_FIND));
    definition.actions.extend(semio_s_artifact_stdio_pdf_presence_lane::presence_action_definitions());
    definition
}

/// 🔁️ Declares the window-independent continuation of an admitted Find scan.
pub fn find_continuation_command() -> CommandDefinition {
    let mut definition = CommandDefinition::bounded_catalog(CONTINUE_FIND, LocalizedLabel::native("Continue search", "Suche fortsetzen"), "document", ActionKind::View).with_args(vec![ActionArgDef::text("text", LocalizedLabel::native("Search cursor", "Suchposition")).min_length(3).required()]);
    definition.in_palette = false;
    definition.semantics.execution.view_only = true;
    definition.semantics.execution.interactive_job = semio_plugin::InteractiveJobClassification::Migrated;
    definition
}

/// ✏️ Declares every document edit verb once on the app roster of `builder`, where the page canvas, the Object pane and the thumbnail strip all resolve it (`window_kind_actions`): a verb no window kind claims is dispatchable from every window of the app, so no pane copies another pane's actions into the descriptor.
pub fn edit_commands_with(builder: semio_plugin::app::EditorBuilder) -> semio_plugin::app::EditorBuilder {
    edit_command_definitions().into_iter().fold(builder.command(find_continuation_command()), semio_plugin::app::EditorBuilder::command)
}

/// 🙈️ Verbs that take object ids, resource names or raw PDF values. Panels, the canvas and agents dispatch them; the command list does not offer them.
const PANEL_ONLY_COMMANDS: [&str; 56] = ["set-text", "move", "resize", "delete", "arrange-objects", "set-text-style", "set-text-block", "replace-match", "set-fill", "set-stroke", "set-image", "set-info-field", "set-annotation", "set-annotation-style", "set-annotation-border", "set-annotation-markup", "set-annotation-kind", "set-annotation-appearance", "set-form-settings", "set-form-field", "set-field-data", "fill-form-field", "set-extra-entry", "set-page-extra", "set-entry", "set-catalog-entry", "set-trailer-entry", "set-indirect-object", "set-mesh-reference", "set-glyph", "set-font", "set-font-size", "set-font-reference", "set-font-metrics", "set-graphics-state", "set-pattern", "set-color-space", "set-properties", "set-image-mask", "set-form-content", "set-resource-detail", "set-output-intent", "set-open-action", "set-document-id", "set-mark-info", "set-metadata", "set-page-box", "set-page-user-unit", "set-optional-content", "set-embedded-file", "remove-embedded-file", "set-named-destination", "remove-named-destination", "compare-document", "set-outline", "set-encryption"];

/// ✏️ The document edit verbs: one action per edit the page canvas, the Object pane or the thumbnail strip can publish.
pub fn edit_command_definitions() -> Vec<CommandDefinition> {
    relax_optional_numbers(edit_command_declarations()).into_iter().map(|action| if action.id == "set-form-field" {
        action.describe(LocalizedLabel::native(
            "Creates or retypes a form field by name. A created field is a hidden field without a widget on any page, so Fill Form Field sets its value but nothing is drawn; an empty name is refused, kind remove clears the whole form.",
            "Legt ein Formularfeld nach Namen an oder ändert seinen Typ. Ein neues Feld ist ein verstecktes Feld ohne Widget auf einer Seite, Formularfeld ausfüllen setzt also nur den Wert und zeichnet nichts; ein leerer Name wird abgelehnt, die Art remove löscht das ganze Formular.",
        ))
    } else if action.id == "apply-redactions" {
        action.describe(LocalizedLabel::native(
            "Asks first, then removes the text, graphics, image pixels and annotations under every redaction mark, together with all hidden information, from the open document. This cannot be undone here; save to write a clean file. The original file and earlier copies keep the content.",
            "Fragt zuerst nach und entfernt dann Text, Grafiken, Bildpunkte und Anmerkungen unter jeder Schwärzungsmarkierung sowie alle verborgenen Informationen aus dem geöffneten Dokument. Dies lässt sich hier nicht rückgängig machen; speichern Sie, um eine bereinigte Datei zu schreiben. Die Originaldatei und frühere Kopien behalten die Inhalte.",
        ))
    } else if action.id == "remove-hidden-information" {
        action.describe(LocalizedLabel::native(
            "Asks first, then removes metadata, earlier versions, unused objects, attachments, scripts and actions, hidden layers and thumbnails from the open document. This cannot be undone here; save to write a clean file. The original file and earlier copies keep the content.",
            "Fragt zuerst nach und entfernt dann Metadaten, frühere Fassungen, ungenutzte Objekte, Anhänge, Skripte und Aktionen, ausgeblendete Ebenen und Miniaturansichten aus dem geöffneten Dokument. Dies lässt sich hier nicht rückgängig machen; speichern Sie, um eine bereinigte Datei zu schreiben. Die Originaldatei und frühere Kopien behalten die Inhalte.",
        ))
    } else { action }).map(|action| {
        let offered = action.in_palette && !PANEL_ONLY_COMMANDS.contains(&action.id.as_str());
        action.with_in_palette(offered)
    }).collect()
}

/// 🔢 The number arguments each handler reads with a fallback (`opt_num`); the form must not demand them.
const OPTIONAL_NUMBERS: &[(&str, &[&str])] = &[
    ("create-annotation", &["x", "y", "width", "height", "red", "green", "blue"]),
    ("set-annotation-style", &["x", "red", "green", "blue"]),
    ("stamp-pages", &["x", "y"]),
    ("set-annotation-border", &["x", "y", "width"]),
    ("set-annotation-markup", &["x"]),
    ("set-annotation-kind", &["x", "y", "width", "height", "red", "green", "blue"]),
    ("set-form-settings", &["x"]),
    ("set-field-data", &["x"]),
    ("set-resource-detail", &["x", "y", "width", "height", "red", "green", "blue"]),
    ("set-optional-content", &["x"]),
    ("set-pattern", &["x", "y", "width", "height"]),
    ("set-font-metrics", &["x", "y"]),
    ("set-form-content", &["x", "y", "width", "height"]),
    ("set-glyph", &["x", "y", "width", "height"]),
    ("set-page-extra", &["x", "y"]),
];

fn relax_optional_numbers(mut actions: Vec<CommandDefinition>) -> Vec<CommandDefinition> {
    for action in &mut actions {
        if let Some((_, keys)) = OPTIONAL_NUMBERS.iter().find(|(id, _)| *id == action.id) {
            for arg in action.args.iter_mut().filter(|arg| keys.contains(&arg.id.as_str())) {
                arg.required = false;
            }
        }
    }
    actions
}

/// 🔐️ The fields of the protection dialog.
pub(super) fn protection_args() -> Vec<ActionArgDef> {
    let algorithms = [("aes256", "AES 256"), ("aes128", "AES 128"), ("rc4-128", "RC4 128"), ("rc4-40", "RC4 40")].map(|(value, label)| semio_plugin::ActionArgOption::new(value, LocalizedLabel::native(label, label))).to_vec();
    let mut args = vec![
        ActionArgDef::select("text", LocalizedLabel::native("Algorithm", "Algorithmus"), algorithms).default_value(&"aes256"),
        ActionArgDef::secret("extra", LocalizedLabel::native("Password to open", "Kennwort zum Öffnen")).min_length(0),
        ActionArgDef::secret("object", LocalizedLabel::native("Password to change permissions", "Kennwort zum Ändern der Berechtigungen")).min_length(0),
    ];
    args.extend(PERMISSION_BITS.iter().map(|(id, _, en, de)| ActionArgDef::toggle(*id, LocalizedLabel::native(*en, *de)).default_value(&true)));
    args
}

/// 📤️ The fields of the export form: format, resolution of a picture, and the pages (a selection wins over the page number; neither means every page).
fn export_args() -> Vec<ActionArgDef> {
    let formats = [("text", "Text", "Text"), ("svg", "SVG", "SVG"), ("png", "PNG", "PNG"), ("images", "All images", "Alle Bilder")].map(|(value, en, de)| semio_plugin::ActionArgOption::new(value, LocalizedLabel::native(en, de))).to_vec();
    vec![
        ActionArgDef::select("object", LocalizedLabel::native("Format", "Format"), formats).default_value(&"png"),
        ActionArgDef::number("x", LocalizedLabel::native("PNG resolution (72, 150 or 300 ppi)", "PNG-Auflösung (72, 150 oder 300 ppi)")),
        ActionArgDef::text("extra", LocalizedLabel::native("Pages (all or e.g. 1,3-5)", "Seiten (all für alle oder z. B. 1,3-5)")).min_length(0),
        ActionArgDef::number("page", LocalizedLabel::native("Page number", "Seitenzahl")),
        ActionArgDef::text("text", LocalizedLabel::native("Notice language", "Sprache der Meldung")).min_length(0),
    ]
}

/// 📜 The edit verbs as declared, before the optional numbers are relaxed.
fn edit_command_declarations() -> Vec<CommandDefinition> {
    let page = || ActionArgDef::number("page", LocalizedLabel::native("Page number", "Seitenzahl")).required();
    let page_index = || ActionArgDef::index("page", LocalizedLabel::native("Page index", "Seitenindex")).required();
    let object = || ActionArgDef::text("object", LocalizedLabel::native("Object", "Objekt")).min_length(1).required();
    let text = || ActionArgDef::text("text", LocalizedLabel::native("Text", "Text")).min_length(0).required();
    let x = || ActionArgDef::number("x", LocalizedLabel::native("X", "X")).required();
    let y = || ActionArgDef::number("y", LocalizedLabel::native("Y", "Y")).required();
    let width = || ActionArgDef::number("width", LocalizedLabel::native("Width", "Breite")).required();
    let height = || ActionArgDef::number("height", LocalizedLabel::native("Height", "Höhe")).required();
    let red = || ActionArgDef::number("red", LocalizedLabel::native("Red", "Rot")).required();
    let green = || ActionArgDef::number("green", LocalizedLabel::native("Green", "Grün")).required();
    let blue = || ActionArgDef::number("blue", LocalizedLabel::native("Blue", "Blau")).required();
    let action = edit_command;
    vec![
        action(
            "set-page",
            "Set Page Text",
            "Seitentext setzen",
            vec![page_index(), ActionArgDef::number("item", LocalizedLabel::native("Text Item", "Textelement")).required(), ActionArgDef::target_revision("revision", LocalizedLabel::native("Revision", "Revision")).min_length(1), text()],
        )
        .describe(LocalizedLabel::native(
            "Replaces the addressed page text when its revision still matches; the previous text remains available through undo.",
            "Ersetzt den adressierten Seitentext, wenn seine Revision noch übereinstimmt; der bisherige Text bleibt über Rückgängig verfügbar.",
        ))
        .with_in_palette(false),
        action("set-text", "Set Text", "Text setzen", vec![page(), object(), text()]),
        action("move", "Move", "Verschieben", vec![page(), object(), x(), y()]),
        action("resize", "Resize", "Größe ändern", vec![page(), object(), x(), y(), width(), height()]),
        action("delete", "Delete", "Löschen", vec![page(), object()]),
        action("transform-objects", "Transform Objects", "Objekte transformieren", vec![text()]).with_in_palette(false),
        action("crop-pages", "Crop Pages By Margins", "Seiten um Ränder zuschneiden", vec![page(), ActionArgDef::text("text", LocalizedLabel::native("Margins left top right bottom, or reset", "Ränder links oben rechts unten, oder reset")).min_length(1).required(), ActionArgDef::text("extra", LocalizedLabel::native("Pages", "Seiten")).min_length(0)]),
        action("stamp-pages", "Stamp Pages", "Seiten stempeln", vec![ActionArgDef::text("object", LocalizedLabel::native("Slot (header-left, header-center, header-right, footer-left, footer-center, footer-right, watermark)", "Position (header-left, header-center, header-right, footer-left, footer-center, footer-right, watermark)")).min_length(1).required(), ActionArgDef::text("text", LocalizedLabel::native("Text with {page}, {pages}, {bates}", "Text mit {page}, {pages}, {bates}")).min_length(1).required(), ActionArgDef::text("extra", LocalizedLabel::native("Pages", "Seiten")).min_length(0), ActionArgDef::number("x", LocalizedLabel::native("First number", "Erste Nummer")), ActionArgDef::number("y", LocalizedLabel::native("Font size", "Schriftgröße"))]),
        action("remove-stamps", "Remove Stamps", "Stempel entfernen", vec![ActionArgDef::text("object", LocalizedLabel::native("header, footer, watermark, or all when empty", "header, footer, watermark, leer für alle")).min_length(0)]),
        action("arrange-objects", "Arrange Objects", "Objekte anordnen", vec![page(), object(), text()]),
        action("save-image", "Save Image", "Bild speichern", vec![page(), object()]),
        action("set-text-style", "Set Text Style", "Textstil setzen", vec![page(), object(), text(), x()]),
        action("set-text-block", "Set Text Block", "Textblock setzen", vec![page(), object(), text(), ActionArgDef::number("width", LocalizedLabel::native("Wrap width", "Umbruchbreite"))]),
        action("replace-match", "Replace Hit", "Treffer ersetzen", vec![page(), object(), ActionArgDef::text("text", LocalizedLabel::native("Replacement", "Ersatz")).min_length(0).required(), ActionArgDef::text("extra", LocalizedLabel::native("Search text", "Suchtext")).min_length(1).required(), ActionArgDef::number("x", LocalizedLabel::native("Match case (1 yes, 0 no)", "Groß-/Kleinschreibung (1 ja, 0 nein)")), y(),
            ActionArgDef::number("sourceInstance", LocalizedLabel::native("Source instance", "Quellinstanz")).required(),
            ActionArgDef::text("sourceDocument", LocalizedLabel::native("Source document", "Quelldokument")).min_length(1).required(),
            ActionArgDef::text("sourceRevision", LocalizedLabel::native("Source revision", "Quellrevision")).min_length(64).required(),
        ]).with_in_palette(false),
        action("replace-all", "Replace All", "Alle ersetzen", vec![ActionArgDef::text("text", LocalizedLabel::native("Replacement", "Ersatz")).min_length(0).required(), ActionArgDef::text("extra", LocalizedLabel::native("Search text", "Suchtext")).min_length(1).required(), ActionArgDef::number("x", LocalizedLabel::native("Match case (1 yes, 0 no)", "Groß-/Kleinschreibung (1 ja, 0 nein)")), ActionArgDef::text("object", LocalizedLabel::native("Notice language", "Sprache der Meldung")).min_length(2).required(), ActionArgDef::text_list("layers", LocalizedLabel::native("Toggled layers", "Umgeschaltete Ebenen")), ActionArgDef::toggle("hidden", LocalizedLabel::native("Include hidden layers", "Ausgeblendete Ebenen einbeziehen")),
            ActionArgDef::number("sourceInstance", LocalizedLabel::native("Source instance", "Quellinstanz")).required(),
            ActionArgDef::text("sourceDocument", LocalizedLabel::native("Source document", "Quelldokument")).min_length(1).required(),
            ActionArgDef::text("sourceRevision", LocalizedLabel::native("Source revision", "Quellrevision")).min_length(64).required(),
        ]).with_in_palette(false),
        action("set-fill", "Set Fill", "Füllung setzen", vec![page(), object(), red(), green(), blue()]),
        action("set-stroke", "Set Stroke", "Linie setzen", vec![page(), object(), red(), green(), blue(), width()]),
        action("insert-text", "Insert Text", "Text einfügen", vec![page(), x(), y(), text(), height()]),
        action("insert-rectangle", "Insert Rectangle", "Rechteck einfügen", vec![page(), x(), y(), width(), height(), red(), green(), blue()]),
        action("insert-line", "Insert Line", "Linie einfügen", vec![page(), x(), y(), width(), height(), red(), green(), blue()]),
        action("insert-ellipse", "Insert Ellipse", "Ellipse einfügen", vec![page(), x(), y(), width(), height(), red(), green(), blue()]),
        action("insert-image", "Insert Image", "Bild einfügen", vec![page(), x(), y(), width(), height()]),
        action("set-image", "Set Image Samples", "Bildpunkte setzen", vec![page(), object(), width(), height(), text()]),
        action("insert-page", "Insert Page", "Seite einfügen", vec![page(), width(), height()]),
        action("remove-page", "Remove Page", "Seite entfernen", vec![page()]),
        action("move-page", "Move Page", "Seite verschieben", vec![ActionArgDef::number("page", LocalizedLabel::native("Page number", "Seitenzahl")), ActionArgDef::number("x", LocalizedLabel::native("Target page number", "Zielseitenzahl")).required()]),
        action("set-page-size", "Set Page Size", "Seitengröße setzen", vec![page(), width(), height()]),
        action("set-info", "Set Document Info", "Dokumentinfo setzen", vec![ActionArgDef::text("text", LocalizedLabel::native("Title", "Titel")).min_length(0), ActionArgDef::text("extra", LocalizedLabel::native("Author", "Autor")).min_length(0), ActionArgDef::text("object", LocalizedLabel::native("Subject", "Thema")).min_length(0)]),
        action("set-info-field", "Set Info Field", "Infofeld setzen", vec![object(), text()]),
        action("set-annotation", "Set Annotation", "Anmerkung setzen", vec![page(), object(), text(), x(), y(), width(), height()]),
        action("set-annotation-style", "Set Annotation Style", "Anmerkung gestalten", vec![page(), object(), text(), ActionArgDef::text("extra", LocalizedLabel::native("Value", "Wert")).min_length(0), x(), red(), green(), blue()]),
        action("set-annotation-border", "Set Annotation Border", "Rahmen setzen", vec![page(), object(), ActionArgDef::text("text", LocalizedLabel::native("Style", "Stil")).min_length(0), ActionArgDef::text("extra", LocalizedLabel::native("Dash", "Strich")).min_length(0), x(), y(), width()]),
        action("set-annotation-markup", "Set Annotation Markup", "Markierung setzen", vec![page(), object(), text(), ActionArgDef::text("extra", LocalizedLabel::native("Value", "Wert")).min_length(0), x()]),
        action("set-form-settings", "Set Form Settings", "Formular setzen", vec![object(), ActionArgDef::text("text", LocalizedLabel::native("Value", "Wert")).min_length(0), ActionArgDef::text("extra", LocalizedLabel::native("Key", "Schlüssel")).min_length(0), x()]),
        action("set-extra-entry", "Set Extra Entry", "Zusatzeintrag setzen", vec![object(), ActionArgDef::text("extra", LocalizedLabel::native("Key", "Schlüssel")).min_length(1).required(), ActionArgDef::text("text", LocalizedLabel::native("Value", "Wert")).min_length(0)]),
        action("set-annotation-kind", "Set Annotation Kind", "Anmerkungsart setzen", vec![page(), object(), text(), ActionArgDef::text("extra", LocalizedLabel::native("Value", "Wert")).min_length(0), x(), y(), width(), height(), red(), green(), blue()]),
        action("set-field-data", "Set Field Data", "Felddaten setzen", vec![object(), text(), ActionArgDef::text("extra", LocalizedLabel::native("Value", "Wert")).min_length(0), x()]),
        action("set-resource-detail", "Set Resource Detail", "Ressource setzen", vec![object(), text(), ActionArgDef::text("extra", LocalizedLabel::native("Value", "Wert")).min_length(0), x(), y(), width(), height(), red(), green(), blue()]),
        action("set-page-extra", "Set Page Extra", "Seite ergänzen", vec![page(), object(), text(), ActionArgDef::text("extra", LocalizedLabel::native("Key", "Schlüssel")).min_length(0), x(), y()]),
        action("set-font", "Set Font", "Schrift setzen", vec![page(), object(), text()]),
        action("set-font-size", "Set Font Size", "Schriftgröße setzen", vec![page(), object(), ActionArgDef::number("size", LocalizedLabel::native("Font size", "Schriftgröße")).required()]),
        action("set-outline", "Set Outline", "Lesezeichen setzen", vec![page(), x(), text()]),
        action("edit-outline", "Edit Bookmarks", "Lesezeichen bearbeiten", vec![ActionArgDef::text("extra", LocalizedLabel::native("Operation", "Vorgang")).required(), ActionArgDef::text("object", LocalizedLabel::native("Bookmark path", "Lesezeichenpfad")).min_length(0), ActionArgDef::text("text", LocalizedLabel::native("Title", "Titel")).min_length(0), ActionArgDef::number("page", LocalizedLabel::native("Page number", "Seitenzahl"))]),
        action("edit-pages", "Edit Pages", "Seiten bearbeiten", vec![ActionArgDef::text("extra", LocalizedLabel::native("Operation", "Vorgang")).required(), ActionArgDef::text("text", LocalizedLabel::native("Pages", "Seiten")).required()]),
        action("attachment", "Attachments", "Anhänge", vec![ActionArgDef::text("extra", LocalizedLabel::native("Operation", "Vorgang")).required(), ActionArgDef::text("object", LocalizedLabel::native("Attachment", "Anhang")).min_length(0), ActionArgDef::text("name", LocalizedLabel::native("File name", "Dateiname")).min_length(0), ActionArgDef::text("text", LocalizedLabel::native("Description", "Beschreibung")).min_length(0), ActionArgDef::text("payload", LocalizedLabel::native("File data", "Dateidaten")).min_length(0)]),
        action("set-page-rotation", "Set Page Rotation", "Seitendrehung setzen", vec![page(), x()]),
        action("set-page-box", "Set Page Box", "Seitenbox setzen", vec![page(), text(), x(), y(), width(), height()]),
        action("set-page-user-unit", "Set Page User Unit", "Seiteneinheit setzen", vec![page(), x()]),
        action("set-alt-text", "Set Alternative Text", "Alternativtext setzen", vec![object(), ActionArgDef::text("text", LocalizedLabel::native("Alternative Text", "Alternativtext")).min_length(0).required()]),
        action("set-language", "Set Language", "Sprache setzen", vec![ActionArgDef::text("text", LocalizedLabel::native("Language", "Sprache")).min_length(0).required()]),
        action("set-page-layout", "Set Page Layout", "Seitenlayout setzen", vec![ActionArgDef::text("text", LocalizedLabel::native("Layout", "Layout")).min_length(0).required()]),
        action("set-page-mode", "Set Page Mode", "Seitenmodus setzen", vec![ActionArgDef::text("text", LocalizedLabel::native("Mode", "Modus")).min_length(0).required()]),
        action("set-optional-content", "Set Optional Content", "Ebene setzen", vec![object(), ActionArgDef::text("text", LocalizedLabel::native("Layer name", "Ebenenname")).min_length(1), ActionArgDef::number("x", LocalizedLabel::native("Visible (1 yes, 0 no)", "Sichtbar (1 ja, 0 nein)"))]),
        action("set-embedded-file", "Set Embedded File", "Datei einbetten", vec![object(), ActionArgDef::text("text", LocalizedLabel::native("File Name", "Dateiname")).min_length(0), ActionArgDef::text("extra", LocalizedLabel::native("Contents", "Inhalt")).min_length(0)]),
        action("remove-embedded-file", "Remove Embedded File", "Datei entfernen", vec![object()]),
        action("set-named-destination", "Set Named Destination", "Ziel setzen", vec![page(), object()]),
        action("remove-named-destination", "Remove Named Destination", "Ziel entfernen", vec![object()]),
        action("set-page-label", "Set Page Label", "Seitenbeschriftung setzen", vec![page(), ActionArgDef::text("text", LocalizedLabel::native("Style", "Stil")).min_length(0), ActionArgDef::text("extra", LocalizedLabel::native("Prefix", "Präfix")).min_length(0), x()]),
        action("set-mark-info", "Set Mark Info", "Markierung setzen", vec![ActionArgDef::number("x", LocalizedLabel::native("Tagged (1 yes, 0 no)", "Getaggt (1 ja, 0 nein)")).required(), ActionArgDef::number("y", LocalizedLabel::native("User properties (1 yes, 0 no)", "Benutzereigenschaften (1 ja, 0 nein)")).required(), ActionArgDef::number("width", LocalizedLabel::native("Suspects (1 yes, 0 no)", "Verdachtsfälle (1 ja, 0 nein)")).required()]),
        action("set-metadata", "Set Metadata", "Metadaten setzen", vec![ActionArgDef::text("text", LocalizedLabel::native("XMP", "XMP")).min_length(0).required()]),
        action("set-viewer-preferences", "Set Viewer Preference", "Betrachter setzen", vec![object(), ActionArgDef::text("text", LocalizedLabel::native("Text", "Text")).min_length(0), ActionArgDef::number("x", LocalizedLabel::native("Value (1 on, 0 off, copies)", "Wert (1 an, 0 aus, Kopien)"))]),
        action("set-encryption", "Protect Document", "Dokument schützen", protection_args()),
        action("protect-document", "Protect…", "Schützen…", Vec::new()),
        action("remove-protection", "Remove Protection", "Schutz entfernen", Vec::new()),
        action("create-form-field", "Create Form Field", "Formularfeld erstellen", vec![page(), ActionArgDef::text("object", LocalizedLabel::native("Kind (text, multiline, checkbox, radio, list, combo, button)", "Art (text, multiline, checkbox, radio, list, combo, button)")).min_length(1).required(), ActionArgDef::text("text", LocalizedLabel::native("Name", "Name")).min_length(0), ActionArgDef::text("extra", LocalizedLabel::native("Options, radio value or caption", "Optionen, Optionsfeldwert oder Beschriftung")).min_length(0), ActionArgDef::number("x", LocalizedLabel::native("X", "X")), ActionArgDef::number("y", LocalizedLabel::native("Y", "Y")), ActionArgDef::number("width", LocalizedLabel::native("Width", "Breite")), ActionArgDef::number("height", LocalizedLabel::native("Height", "Höhe"))]),
        action("export-document", "Export Pages", "Seiten exportieren", export_args()),
        action("optimise-copy", "Optimise a Copy", "Optimierte Kopie erstellen", Vec::new()),
        action("print-document", "Print", "Drucken", vec![ActionArgDef::text("extra", LocalizedLabel::native("Pages (e.g. 1,3-5)", "Seiten (z. B. 1,3-5)")).min_length(0), ActionArgDef::number("page", LocalizedLabel::native("Page number", "Seitenzahl"))]),
        action("set-output-intent", "Set Output Intent", "Ausgabebedingung setzen", vec![ActionArgDef::text("object", LocalizedLabel::native("Subtype", "Untertyp")).min_length(0), ActionArgDef::text("text", LocalizedLabel::native("Identifier", "Kennung")).min_length(0), ActionArgDef::text("extra", LocalizedLabel::native("Info", "Info")).min_length(0)]),
        action("set-form-field", "Set Form Field", "Formularfeld setzen", vec![ActionArgDef::text("object", LocalizedLabel::native("Name", "Name")).min_length(0), ActionArgDef::text("text", LocalizedLabel::native("Value", "Wert")).min_length(0), ActionArgDef::text("extra", LocalizedLabel::native("Kind", "Art")).min_length(0)]),
        action("set-open-action", "Set Open Action", "Öffnen-Aktion setzen", vec![ActionArgDef::number("page", LocalizedLabel::native("Page number", "Seitenzahl")), ActionArgDef::text("object", LocalizedLabel::native("Kind (page, uri, empty clears)", "Art (page, uri, leer löscht)")).min_length(0), ActionArgDef::text("text", LocalizedLabel::native("URI", "URI")).min_length(0)]),
        action("set-document-id", "Set Document Id", "Dokumentkennung setzen", vec![ActionArgDef::text("text", LocalizedLabel::native("Permanent", "Dauerhaft")).min_length(0), ActionArgDef::text("extra", LocalizedLabel::native("Changing", "Wechselnd")).min_length(0)]),
        action("set-font-reference", "Set Font Reference", "Schriftreferenz setzen", vec![object(), text(), ActionArgDef::text("extra", LocalizedLabel::native("Artifact Identity", "Artefaktidentität")).min_length(1).required()]),
        action("set-graphics-state", "Set Graphics State", "Grafikzustand setzen", vec![object(), ActionArgDef::text("text", LocalizedLabel::native("Blend Mode", "Mischmodus")).min_length(0), x(), y()]),
        action("set-pattern", "Set Pattern", "Muster setzen", vec![object(), ActionArgDef::text("text", LocalizedLabel::native("Shading", "Verlauf")).min_length(0), x(), y(), width(), height()]),
        action("set-color-space", "Set Color Space", "Farbraum setzen", vec![object(), text(), ActionArgDef::text("extra", LocalizedLabel::native("Separation", "Sonderfarbe")).min_length(0)]),
        action("set-properties", "Set Properties", "Eigenschaften setzen", vec![object(), text(), ActionArgDef::text("extra", LocalizedLabel::native("Value", "Wert")).min_length(0)]),
        action("set-font-metrics", "Set Font Metrics", "Schriftmetrik setzen", vec![object(), ActionArgDef::text("text", LocalizedLabel::native("Encoding", "Kodierung")).min_length(0), ActionArgDef::text("extra", LocalizedLabel::native("Widths", "Breiten")).min_length(0), x(), y()]),
        action("set-image-mask", "Set Image Mask", "Bildmaske setzen", vec![object(), ActionArgDef::text("text", LocalizedLabel::native("Kind", "Art")).min_length(0), ActionArgDef::text("extra", LocalizedLabel::native("Mask", "Maske")).min_length(0)]),
        action("set-form-content", "Set Form Content", "Formularinhalt setzen", vec![object(), ActionArgDef::text("text", LocalizedLabel::native("Text", "Text")).min_length(0), x(), y(), width(), height()]),
        action("set-page-transition", "Set Page Transition", "Seitenübergang setzen", vec![page(), ActionArgDef::text("text", LocalizedLabel::native("Style", "Stil")).min_length(0), ActionArgDef::text("extra", LocalizedLabel::native("Direction", "Richtung")).min_length(0), x()]),
        action("set-catalog-entry", "Set Catalog Entry", "Katalogeintrag setzen", vec![object(), ActionArgDef::text("text", LocalizedLabel::native("Value", "Wert")).min_length(0)]),
        action("set-trailer-entry", "Set Trailer Entry", "Anhang setzen", vec![object(), ActionArgDef::text("text", LocalizedLabel::native("Value", "Wert")).min_length(0)]),
        action("set-annotation-appearance", "Set Annotation Appearance", "Erscheinungsbild setzen", vec![page(), object(), ActionArgDef::text("text", LocalizedLabel::native("Form", "Formular")).min_length(0)]),
        action("set-glyph", "Set Glyph", "Glyphe setzen", vec![object(), text(), x(), y(), width(), height()]),
        action("set-indirect-object", "Set Indirect Object", "Objekt setzen", vec![ActionArgDef::number("x", LocalizedLabel::native("Object number", "Objektnummer")).required(), ActionArgDef::number("y", LocalizedLabel::native("Generation", "Generation")).required(), ActionArgDef::text("text", LocalizedLabel::native("Name", "Name")).min_length(0)]),
        action("set-mesh-reference", "Set Mesh Reference", "Netzreferenz setzen", vec![object(), ActionArgDef::text("text", LocalizedLabel::native("Decode", "Dekodierung")).min_length(0), ActionArgDef::text("extra", LocalizedLabel::native("Artifact Identity", "Artefaktidentität")).min_length(0)]),
        action("set-entry", "Set Entry", "Eintrag setzen", vec![ActionArgDef::text("object", LocalizedLabel::native("Family (catalog, trailer, info, viewer)", "Familie (catalog, trailer, info, viewer)")).min_length(1).required(), ActionArgDef::text("text", LocalizedLabel::native("Value (key=value to add)", "Wert (key=value zum Hinzufügen)")).min_length(0), ActionArgDef::text("extra", LocalizedLabel::native("Key", "Schlüssel")).min_length(0)]),
        action("create-annotation", "Create Annotation", "Anmerkung erstellen", vec![page(), ActionArgDef::text("object", LocalizedLabel::native("Kind (note, freeText, stamp, reply, highlight, underline, strikeOut, squiggly, ink, link, redact)", "Art (note, freeText, stamp, reply, highlight, underline, strikeOut, squiggly, ink, link, redact)")).min_length(1).required(), ActionArgDef::text("text", LocalizedLabel::native("Contents or link", "Inhalt oder Link")).min_length(0), ActionArgDef::text("extra", LocalizedLabel::native("Quad points, text objects, strokes, stamp name or comment", "Quadpunkte, Textobjekte, Striche, Stempelname oder Kommentar")).min_length(0), x(), y(), ActionArgDef::number("width", LocalizedLabel::native("Width", "Breite")), ActionArgDef::number("height", LocalizedLabel::native("Height", "Höhe")), ActionArgDef::number("red", LocalizedLabel::native("Red", "Rot")), ActionArgDef::number("green", LocalizedLabel::native("Green", "Grün")), ActionArgDef::number("blue", LocalizedLabel::native("Blue", "Blau"))]),
        action("fill-form-field", "Fill Form Field", "Formularfeld ausfüllen", vec![ActionArgDef::text("object", LocalizedLabel::native("Field name", "Feldname")).min_length(1).required(), ActionArgDef::text("text", LocalizedLabel::native("Value", "Wert")).min_length(0), ActionArgDef::text("widget", LocalizedLabel::native("Radio widget address", "Adresse des Optionsfelds")).min_length(1), ActionArgDef::text("membership", LocalizedLabel::native("List selection change", "Änderung der Listenauswahl")).min_length(1), ActionArgDef::text("option", LocalizedLabel::native("List option index", "Index der Listenoption")).min_length(1)]),
        action("replace-page", "Replace Page", "Seite ersetzen", vec![page(), ActionArgDef::text("payload", LocalizedLabel::native("PDF Data", "PDF-Daten")).min_length(0), ActionArgDef::text("extra", LocalizedLabel::native("Source Page", "Quellseite")).min_length(0), ActionArgDef::number("width", LocalizedLabel::native("Width", "Breite")), ActionArgDef::number("height", LocalizedLabel::native("Height", "Höhe"))]),
        action("replace-page-pick", "Replace Page from PDF", "Seite aus PDF ersetzen", vec![page(), ActionArgDef::text("extra", LocalizedLabel::native("Source Page", "Quellseite")).min_length(0)]),
        action("merge-document", "Merge PDF Pages", "PDF-Seiten zusammenführen", vec![page(), ActionArgDef::text("payload", LocalizedLabel::native("PDF Data", "PDF-Daten")).min_length(1).required(), ActionArgDef::text("extra", LocalizedLabel::native("Source Pages", "Quellseiten")).min_length(0)]),
        action("font-pick", "Use a Font File", "Schriftdatei verwenden", vec![ActionArgDef::text("extra", LocalizedLabel::native("Text Object", "Textobjekt")).min_length(0)]),
        action("embed-font", "Embed Font File", "Schriftdatei einbetten", vec![ActionArgDef::text("payload", LocalizedLabel::native("Font Data", "Schriftdaten")).min_length(1).required(), ActionArgDef::text("extra", LocalizedLabel::native("Text Object", "Textobjekt")).min_length(0)]),
        action("compare-pick", "Compare with PDF", "Mit PDF vergleichen", vec![page()]),
        action("compare-document", "Compare PDF Data", "PDF-Daten vergleichen", vec![page(), ActionArgDef::text("payload", LocalizedLabel::native("PDF Data", "PDF-Daten")).min_length(1).required(), ActionArgDef::text("extra", LocalizedLabel::native("Source Pages", "Quellseiten")).min_length(0)]),
        action("merge-pick", "Insert Pages from PDF", "Seiten aus PDF einfügen", vec![page(), ActionArgDef::text("extra", LocalizedLabel::native("Source Pages", "Quellseiten")).min_length(0)]),
        action("extract-pages", "Extract Pages to PDF", "Seiten als PDF extrahieren", vec![ActionArgDef::text("extra", LocalizedLabel::native("Pages (1-3,5; next file after ;)", "Seiten (1-3,5; weitere Datei nach ;)")).min_length(1).required()]),
        action("remove-signatures", "Remove Signatures", "Signaturen entfernen", Vec::new()),
        action("apply-redactions", "Apply Redactions", "Schwärzungen anwenden", Vec::new()),
        action("remove-hidden-information", "Remove Hidden Information", "Verborgene Informationen entfernen", Vec::new()),
    ]
}

/// 🫥️ Says beside the object window what a removal cannot give back; its confirmation dialog names everything it takes out.
pub fn removal_notice(locale: Locale) -> &'static str {
    pick_label(locale, "Removal asks first and cannot be undone here; the original file and earlier copies keep the content.", "Entfernen fragt zuerst und lässt sich hier nicht rückgängig machen; Originaldatei und frühere Kopien behalten die Inhalte.")
}

/// 🖼️ Paints every page, stacked top to bottom, with one layer per object.
pub fn render_window(snapshot: &PdfSnapshot, locale: Locale) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    render_window_with_selection(snapshot, None, locale)
}

/// 🖼️ Paints every page and outlines `selected` when the host has one.
pub fn render_window_with_selection<'a>(snapshot: &PdfSnapshot, selected: impl IntoIterator<Item = &'a str>, locale: Locale) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let labels = pdf_editor_labels(locale);
    let paint = canvas_paint(snapshot, &PageSheet::arranged(snapshot, PageLayout::COLUMN), selected, locale);
    semio_plugin::scene_surface(BODY_KEY, semio_ui_contract::SurfaceKind::Canvas2d, &Canvas2dScene::base(0.0, 0.0, 1.0, paint.layers_json()), labels.canvas_name.as_str(), Some(paint.description(locale).as_str()))
}

/// 🖼️ Paints the page window from the framework-owned object selection.
pub fn render_selected(snapshot: &PdfSnapshot, interaction: &semio_plugin::app::InteractionView<'_>, locale: Locale) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    render_window_with_selection(snapshot, interaction.selection(OBJECT_DOMAIN).ids.iter().map(String::as_str), locale)
}

/// 🪟 Fields for the object selected on the page. The canvas window stays a canvas.
/// The object window owns no action of its own: every field, page button, entry form and authoring control commits a document edit verb from [`edit_command_definitions`], which the app roster declares once for every window, so a commit addressed to the focused Object pane resolves without the pane copying the page window's actions.
pub fn inspector_window_definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: INSPECTOR_WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Object", "Objekt"),
        body_key: INSPECTOR_BODY_KEY.into(),
        surface_kind: SurfaceKind::BlockList,
        icon_id: "square".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}

/// 🪟️ The default layout: navigation tabs left, the page in the wide centre, the tools above the object and text tabs right. Phones show the same windows as one tab strip.
pub fn document_layout(main_window_kind_id: &str) -> WindowLayout {
    let stack = |size: f64, kinds: &[&str]| WindowLayoutNode::Stack {
        size: Some(size),
        active_window_id: None,
        children: kinds.iter().map(|id| WindowLayoutNode::Window { window_kind_id: (*id).into(), title: None, instance_id: None, template_id: None, corner: None }).collect(),
    };
    WindowLayout {
        root: WindowLayoutNode::Split { axis: Axis::Horizontal, size: None, children: vec![
            stack(0.16, &[THUMBNAILS_WINDOW_KIND_ID, OUTLINE_WINDOW_KIND_ID, LAYERS_WINDOW_KIND_ID, ATTACHMENTS_WINDOW_KIND_ID, SIGNATURES_WINDOW_KIND_ID]),
            stack(0.58, &[main_window_kind_id]),
            WindowLayoutNode::Split { axis: Axis::Vertical, size: Some(0.26), children: vec![stack(0.64, &[VIEW_CONTROLS_WINDOW_KIND_ID]), stack(0.36, &[INSPECTOR_WINDOW_KIND_ID, TEXT_LAYER_WINDOW_KIND_ID, COMMENTS_WINDOW_KIND_ID, semio_s_artifact_stdio_contract::editing::SNAPSHOT_DETAILS_WINDOW_KIND_ID, semio_s_artifact_stdio_contract::editing::SNAPSHOT_SOURCE_WINDOW_KIND_ID])] },
        ] },
    }
}

/// 📲️ The tablet layout: the page beside one side pane with the tools above the tabs; maximizing the page collapses the pane.
/// Shells seed it for the tablet device class.
pub fn tablet_layout(main_window_kind_id: &str) -> semio_plugin::NamedLayout {
    let stack = |size: f64, kinds: &[&str]| WindowLayoutNode::Stack {
        size: Some(size),
        active_window_id: None,
        children: kinds.iter().map(|id| WindowLayoutNode::Window { window_kind_id: (*id).into(), title: None, instance_id: None, template_id: None, corner: None }).collect(),
    };
    let layout = WindowLayout {
        root: WindowLayoutNode::Split { axis: Axis::Horizontal, size: None, children: vec![
            stack(0.66, &[main_window_kind_id]),
            WindowLayoutNode::Split { axis: Axis::Vertical, size: Some(0.34), children: vec![stack(0.55, &[VIEW_CONTROLS_WINDOW_KIND_ID]), stack(0.45, &[THUMBNAILS_WINDOW_KIND_ID, OUTLINE_WINDOW_KIND_ID, LAYERS_WINDOW_KIND_ID, ATTACHMENTS_WINDOW_KIND_ID, SIGNATURES_WINDOW_KIND_ID, INSPECTOR_WINDOW_KIND_ID, TEXT_LAYER_WINDOW_KIND_ID, COMMENTS_WINDOW_KIND_ID, semio_s_artifact_stdio_contract::editing::SNAPSHOT_DETAILS_WINDOW_KIND_ID, semio_s_artifact_stdio_contract::editing::SNAPSHOT_SOURCE_WINDOW_KIND_ID])] },
        ] },
    };
    semio_plugin::create_named_layout("pdf-tablet", "Tablet", layout, "builtin", None, None)
}

/// 🗂️ Declares the outline, layers and attachments windows.
pub fn navigation_windows_with(builder: semio_plugin::app::EditorBuilder) -> semio_plugin::app::EditorBuilder {
    builder.window_kind_def(outline_window_definition()).window_kind_def(layers_window_definition()).window_kind_def(attachments_window_definition()).window_kind_def(signatures_window_definition())
}

/// 🪜️ One windowed, labelled section of the object window.
fn inspector_section(windows: &TreeWindows<'_>, id: &str, title: &str, default_open: bool, total: usize, row: impl FnMut(usize) -> UiAssemblyResult<semio_ui_contract::BuiltNode>) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    tree_window_indexed_section(windows, id, ui::Label(UiText::clipped(title)), default_open, total, row)
}

/// 📝️ A fixed line of prose above or below the object window's tree.
fn inspector_note(id: &str, text: &str) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    ui::text(ui::Label(UiText::clipped(text))).try_id(id).map_err(|_| inspector_error("pdf.object.note-id"))?.try_build().map_err(|_| inspector_error("pdf.object.note"))
}

/// 🎛️ The object window: the selected object's fields, or the page and document settings, as windowed tree sections of labelled rows, so any PDF stays inside the UI document node budget. A commit names `field` and lets the host supply `value`.
pub fn render_inspector(
    snapshot: &PdfSnapshot,
    current_page: usize,
    selected: Option<&str>,
    windows: &TreeWindows<'_>,
    controller_id: &str,
    publication_revision: semio_plugin::UiPublicationRevision,
    locale: Locale,
) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let label = |en: &'static str, de: &'static str| pick_label(locale, en, de);
    let empty = snapshot.pages.is_empty();
    let page_index = current_page.min(snapshot.pages.len().saturating_sub(1));
    let object = selected.and_then(|ids| ids.split(',').find(|id| object_page_index(id) == Some(page_index) && paper_page_index(snapshot, id).is_none()))
        .and_then(|id| find_object(snapshot, id)).map(|mut object| {
        let ids: Vec<String> = selected.unwrap_or_default().split(',').map(str::to_string).collect();
        if is_block(snapshot, &ids) {
            let joined = block_ids(snapshot, &object.id).join(",");
            if UiText::try_from_str(&joined).is_some() { object.id = joined; }
        }
        object
    });
    let heading = match &object {
        None if empty => empty_label(locale).into(),
        None => format!("{} {}", label("Page", "Seite"), page_number(page_index)),
        Some(object) if form_widget(snapshot, &object.id).is_some() => label("Form field", "Formularfeld").to_string(),
        Some(object) => match object.kind {
            ObjectKind::Text => label("Text", "Text"),
            ObjectKind::Vector => label("Vector", "Vektor"),
            ObjectKind::Image => label("Image", "Bild"),
            ObjectKind::Form => label("Form", "Formular"),
            ObjectKind::Shading => label("Shading", "Verlauf"),
            ObjectKind::Annotation => label("Annotation", "Anmerkung"),
        }.to_string(),
    };
    let mut fixed = Vec::new();
    if let Some(note) = retained_content_note(&snapshot.objects, locale) {
        fixed.push(inspector_note("pdf-object-retained", note)?);
    }
    if object.is_none() && !empty {
        fixed.push(inspector_note("pdf-object-empty", label("Select an object on the page.", "Wählen Sie ein Objekt auf der Seite."))?);
    }
    fixed.push(ui::heading(ui::Label(UiText::clipped(&heading)), 2).try_id("pdf-object-kind").map_err(|_| inspector_error("pdf.object.kind-id"))?.try_build().map_err(|_| inspector_error("pdf.object.kind"))?);
    let mut sections = Vec::new();
    let mut notes = Vec::new();
    if let Some(object) = object {
        let widget = form_widget(snapshot, &object.id);
        let fields = inspector_fields(snapshot, &object);
        let replacement = object.kind == ObjectKind::Image && controller_id == "s.stdio.pdf@1.7/*#editor";
        let first = usize::from(replacement);
        let save = (object.kind == ObjectKind::Image).then(|| ActionRow { id: "pdf-save-image", label: label("Save image", "Bild speichern"), icon: "file-code", action: "save-image", page: object.page, object: object.id.clone(), kind: "", numbers: Vec::new(), extra: String::new() });
        let arranged: Vec<&str> = selected.unwrap_or_default().split(',').filter(|id| paper_page_index(snapshot, id).is_none() && object_page_index(id) == Some(object.page)).collect();
        let joined = arranged.join(",");
        let delete = ActionRow { id: "pdf-object-delete", label: label("Delete", "Löschen"), icon: "trash-2", action: "delete", page: object.page, object: object.id.clone(), kind: "", numbers: Vec::new(), extra: String::new() };
        let mut extras = object_actions(snapshot, &object, selected.unwrap_or_default(), locale);
        let values = if widget.is_some() { std::mem::take(&mut extras) } else { Vec::new() };
        if let (Some(widget), false) = (&widget, values.is_empty()) {
            sections.push(inspector_section(windows, "pdf-object-field", UiText::clipped(&widget.label).as_str(), true, values.len(), |index| match values.get(index) {
                Some(ObjectRow::Action(row)) => action_row(row, controller_id),
                Some(ObjectRow::Field(field)) => field_row(object.page, &object.id, field, controller_id, publication_revision, locale),
                Some(ObjectRow::Choice(choice)) => choice_row(object.page, choice, controller_id, locale),
                Some(ObjectRow::Value { id, label, value }) => value_row(id, label, value.as_str()),
                None => Err(inspector_error("pdf.object.field")),
            })?);
        }
        sections.push(inspector_section(windows, "pdf-object-selection", label("Selected object", "Ausgewähltes Objekt"), true, first + fields.len() + usize::from(save.is_some()) + extras.len() + 1, |index| {
            if index < first {
                let button = image_replacement_button(controller_id, object.page, object.end, publication_revision.0, locale)?;
                let name = button.accessibility.label.as_ref().map_or_else(String::new, |name| name.0.as_str().to_string());
                return control_row("pdf-replace-image", &name, button);
            }
            if let Some(save) = save.as_ref().filter(|_| index - first == fields.len()) {
                return action_row(save, controller_id);
            }
            match fields.get(index - first) {
                Some(field) if field.id == "pdf-object-font" => font_row(snapshot, &object, &field.value, controller_id, locale),
                Some(field) => field_row(object.page, &object.id, field, controller_id, publication_revision, locale),
                None => match extras.get(index - first - fields.len() - usize::from(save.is_some())) {
                    Some(ObjectRow::Action(row)) => action_row(row, controller_id),
                    Some(ObjectRow::Field(field)) => field_row(object.page, &object.id, field, controller_id, publication_revision, locale),
                    Some(ObjectRow::Choice(choice)) => choice_row(object.page, choice, controller_id, locale),
                    Some(ObjectRow::Value { id, label, value }) => value_row(id, label, value.as_str()),
                    None => action_row(&delete, controller_id),
                },
            }
        })?);
        if object.kind != ObjectKind::Annotation && UiText::try_from_str(&joined).is_some() {
            let rows = arrange_rows(arranged.len());
            sections.push(inspector_section(windows, "pdf-object-arrange", label("Arrange", "Anordnen"), true, rows.len(), |index| arrange_row(object.page, &joined, rows[index], controller_id, locale))?);
        }
    } else {
        let page = snapshot.pages.get(page_index);
        let size = page.map_or((612.0, 792.0), |page| (page.width(), page.height()));
        let [mut info, mut setup, mut document, mut tagging, mut identifiers]: [Vec<InspectorField>; 5] = Default::default();
        for field in page_fields(snapshot, page_index) {
            match field.id {
                "pdf-page-width" | "pdf-page-height" | "pdf-page-rotation" | "pdf-page-user-unit" | "pdf-page-label-prefix" | "pdf-page-bookmark" | "pdf-page-destination" => setup.push(field),
                "pdf-doc-layout" | "pdf-doc-mode" | "pdf-doc-metadata" | "pdf-doc-open-link" => document.push(field),
                "pdf-doc-marked" | "pdf-doc-user-properties" | "pdf-doc-suspects" => tagging.push(field),
                "pdf-doc-id-permanent" | "pdf-doc-id-changing" => identifiers.push(field),
                _ => info.push(field),
            }
        }
        let insert = if empty { label("Insert first page", "Erste Seite einfügen") } else { label("Insert page after", "Seite danach einfügen") };
        let mut page_actions = vec![("pdf-insert-page", "insert-page", "plus", insert, page_index.saturating_add(1).min(snapshot.pages.len()), vec![("width", size.0), ("height", size.1)])];
        if page_index > 0 {
            page_actions.push(("pdf-move-page-earlier", "move-page", "arrow-up", label("Move page earlier", "Seite nach vorne"), page_index, vec![("x", page_number(page_index - 1) as f64)]));
        }
        if page_index + 1 < snapshot.pages.len() {
            page_actions.push(("pdf-move-page-later", "move-page", "arrow-down", label("Move page later", "Seite nach hinten"), page_index, vec![("x", page_number(page_index + 1) as f64)]));
        }
        if snapshot.pages.len() > 1 {
            page_actions.push(("pdf-remove-page", "remove-page", "trash-2", label("Remove page", "Seite entfernen"), page_index, Vec::new()));
        }
        let page_actions: Vec<ActionRow> = page_actions.into_iter().map(|(id, action, icon, label, page, numbers)| ActionRow { id, label, icon, action, page, object: String::new(), kind: "", numbers, extra: String::new() }).collect();
        let mut authoring = authoring_actions(page_index, size, locale);
        if empty { authoring.retain(|row| matches!(row.action, "merge-pick" | "remove-hidden-information")); }
        let inputs: Vec<InspectorField> = page.into_iter().flat_map(|_| [link_field(size), signature_field()]).collect();
        let boxes: Vec<InspectorField> = page.into_iter().flat_map(page_boundary_fields).collect();
        let field = |fields: &[InspectorField], index: usize| fields.get(index).ok_or_else(|| inspector_error("pdf.object.field")).and_then(|field| field_row(page_index, "", field, controller_id, publication_revision, locale));
        sections.push(inspector_section(windows, "pdf-object-info", label("Document information", "Dokumentinformationen"), true, info.len(), |index| field(&info, index))?);
        if !empty {
            sections.push(inspector_section(windows, "pdf-object-page", label("Page settings", "Seiteneinstellungen"), true, setup.len(), |index| field(&setup, index))?);
        }
        sections.push(inspector_section(windows, "pdf-object-page-actions", label("Page actions", "Seitenaktionen"), true, page_actions.len(), |index| action_row(&page_actions[index], controller_id))?);
        sections.push(inspector_section(windows, "pdf-object-add", label("Add and review", "Hinzufügen und prüfen"), true, authoring.len() + inputs.len(), |index| match authoring.get(index) {
            Some(row) => action_row(row, controller_id),
            None => field(&inputs, index - authoring.len()),
        })?);
        if !boxes.is_empty() {
            let help = [("pdf-page-boundary-order", label("Order", "Reihenfolge"), label("left bottom right top", "links unten rechts oben")), ("pdf-page-boundary-empty", label("Empty box", "Leerer Rahmen"), label("uses default", "Standardwert"))];
            sections.push(inspector_section(windows, "pdf-object-boxes", label("Page boxes", "Seitenrahmen"), true, help.len() + boxes.len(), |index| match help.get(index) {
                Some((id, name, value)) => value_row(id, name, value),
                None => field(&boxes, index - help.len()),
            })?);
        }
        sections.push(inspector_section(windows, "pdf-object-document", label("Document settings", "Dokumenteinstellungen"), true, document.len(), |index| field(&document, index))?);
        sections.push(inspector_section(windows, "pdf-object-tagging", label("Tagging", "Strukturkennzeichnung"), false, tagging.len(), |index| field(&tagging, index))?);
        sections.push(inspector_section(windows, "pdf-object-identifiers", label("Document identifiers", "Dokumentkennungen"), false, identifiers.len(), |index| field(&identifiers, index))?);
        for (family, title) in entry_families(locale) {
            let rows = entry_rows(snapshot, family);
            sections.push(inspector_section(windows, &format!("pdf-entries-{family}"), title, false, rows.len() + 1, |index| entry_row(family, &rows, index, controller_id, publication_revision, locale))?);
        }
        let protection = protection_actions(snapshot, page_index, locale);
        let security = if empty { label("Security", "Sicherheit") } else { label("Security and export", "Sicherheit und Export") };
        sections.push(inspector_section(windows, "pdf-object-security", security, true, protection.len(), |index| action_row(&protection[index], controller_id))?);
        notes.push(inspector_note("pdf-removal-notice", removal_notice(locale))?);
    }
    let mut tree = semio_ui_contract::tree().try_id("pdf-object-tree").map_err(|_| inspector_error("pdf.object.tree-id"))?;
    for section in sections {
        tree = tree.try_child(section).map_err(|_| inspector_error("pdf.object.section"))?;
    }
    fixed.push(tree.try_build().map_err(|_| inspector_error("pdf.object.tree"))?);
    fixed.append(&mut notes);
    let mut column = ui::column().try_id("pdf-object").map_err(|_| inspector_error("pdf.object.root-id"))?;
    for node in fixed {
        column = column.try_child(node).map_err(|_| inspector_error("pdf.object.root"))?;
    }
    column.try_build().map_err(|_| inspector_error("pdf.object.root"))
}

//#region 🔭️ViewGlue
/// 🛬️ The meta layer that declares the `shown` pages as places for dropped or pasted images: each page's rectangle, the insert call and the map from a canvas point to its page coordinates; `None` while the view is read-only.
pub fn media_intake_layer(sheet: &PageSheet, shown: std::ops::Range<usize>, view: &ViewState) -> Option<Value> {
    (!view.fixed).then(|| {
        let regions: Vec<Value> = sheet.viewports().iter().enumerate().skip(shown.start).take(shown.len()).map(|(index, viewport)| {
            let (origin, across, down) = (viewport.user_point(0.0, 0.0), viewport.user_point(1.0, 0.0), viewport.user_point(0.0, 1.0));
            json!({ "rect": viewport.clip_rect(), "current": index == view.page, "action": INSERT, "delivers": IMPORT, "args": { "page": page_number(index), "width": 0.0, "height": 0.0 }, "point": [across.0 - origin.0, across.1 - origin.1, down.0 - origin.0, down.1 - origin.1, origin.0, origin.1] })
        }).collect();
        json!({ "id": "media-intake", "role": "meta", "mediaIntake": { "accept": IMAGE_ACCEPT, "maximumBytes": IMAGE_MAXIMUM_BYTES, "maximumPixels": { "image/png": STREAMED_PNG_MAXIMUM_PIXELS, "image/jpeg": JPEG_MAXIMUM_PIXELS }, "regions": regions } })
    })
}

/// 🔑️ Names the document for the host's view memory: its permanent file identifier, else its title, page count and first page box.
fn view_key(snapshot: &PdfSnapshot) -> String {
    match &snapshot.document_id {
        Some([permanent, _]) => permanent.iter().map(|byte| format!("{byte:02x}")).collect(),
        None => format!("{}|{}|{:?}", snapshot.info.title.as_deref().unwrap_or(""), snapshot.pages.len(), snapshot.pages.first().map(|page| page.media_box)),
    }
}

/// 🧠️ The meta layer the host remembers the page and zoom of a document by: the calls that reproduce them.
pub fn view_memory_layer(snapshot: &PdfSnapshot, view: &ViewState) -> Value {
    let page = page_number(view.page.min(snapshot.pages.len().saturating_sub(1)));
    let calls = match view.mode {
        ZoomMode::Factor(zoom) => vec![json!({ "action": "go-to-page", "args": { "page": page, "extra": zoom.to_string() } })],
        ZoomMode::FitPage => vec![json!({ "action": "go-to-page", "args": { "page": page } }), json!({ "action": "fit-page" })],
        ZoomMode::FitWidth => vec![json!({ "action": "go-to-page", "args": { "page": page } }), json!({ "action": "fit-width" })],
        ZoomMode::ActualSize | ZoomMode::Automatic(_) => vec![json!({ "action": "go-to-page", "args": { "page": page } }), json!({ "action": "actual-size" })],
    };
    let initial = view.page == 0 && matches!(view.mode, ZoomMode::ActualSize | ZoomMode::Automatic(_));
    json!({ "id": "view-memory", "role": "meta", "viewMemory": { "key": view_key(snapshot), "initial": initial, "calls": calls } })
}

/// 🎦️ The meta layer that makes the host fill the screen and drive the pages by key while the view presents.
pub fn presentation_layer(view: &ViewState, locale: Locale) -> Option<Value> {
    ToolSettings::decode(&view.tools).presenting.then(|| {
        let label = match locale { Locale::De => "Präsentation", _ => "Presentation" };
        json!({ "id": "presentation", "role": "meta", "presentation": { "next": "next-page", "previous": "previous-page", "exit": "cancel-placement", "label": label } })
    })
}

/// 🖼️ Paints the page window through the ephemeral local view with `overlay` layers on top.
pub fn render_view(snapshot: &PdfSnapshot, selected: &[String], view: &ViewState, viewport: (f64, f64), overlay: Vec<OverlayLayer>, locale: Locale) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let sheet = PageSheet::of(snapshot, view);
    let selected: &[String] = if ToolSettings::decode(&view.tools).presenting { &[] } else { selected };
    let labels = pdf_editor_labels(locale);
    let paint = canvas_paint_layers(snapshot, &sheet, shown_pages(snapshot, view), selected.iter().map(String::as_str), locale, &view.layers);
    let description = paint.description(locale);
    let mut layers = paint.layers;
    layers.extend(media_intake_layer(&sheet, shown_pages(snapshot, view), view));
    layers.push(view_memory_layer(snapshot, view));
    layers.extend(presentation_layer(view, locale));
    let mut scene = scene_for_view(snapshot, layers, view, viewport, overlay);
    scene.overlay_layers_json = interaction_overlay(snapshot, selected, view, locale);
    semio_plugin::scene_surface(BODY_KEY, semio_ui_contract::SurfaceKind::Canvas2d, &scene, labels.canvas_name.as_str(), Some(description.as_str()))
}

/// 🧊️ Smallest scene lane worth retaining between page requests: below it the paint costs less than the retained copy of the document.
const PAGED_CANVAS_MEMO_MIN_BYTES: usize = 512 * 1024;

/// 🎨️ One paint of the shown pages and the exact inputs it came from; view changes within the page window, overlay and window changes reuse it.
struct PaintedCanvas {
    shown: std::ops::Range<usize>,
    selected: Vec<String>,
    locale: Locale,
    layers: Vec<Value>,
    description: String,
}

/// 🧊️ The last paged canvas: the paint and the pages split and hashed for one view and overlay over it.
struct PagedCanvasMemo {
    snapshot: std::rc::Rc<PdfSnapshot>,
    painted: std::rc::Rc<PaintedCanvas>,
    view: ViewState,
    viewport: (f64, f64),
    overlay: Vec<OverlayLayer>,
    pages: std::rc::Rc<semio_plugin::PreparedScenePages<Canvas2dScene>>,
}

thread_local! {
    static PAGED_CANVAS: std::cell::RefCell<Option<PagedCanvasMemo>> = const { std::cell::RefCell::new(None) };
    static CANVAS_PAINTS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// 🧮️ Page window paints the paged canvas has made on this thread, for work laws.
pub fn paged_canvas_paints() -> u64 {
    CANVAS_PAINTS.with(std::cell::Cell::get)
}

/// 🚚️ Paints the complete page scene through addressed, bounded resource pages.
///
/// 🐛️ Every page request used to repaint, serialise, hash and clone the whole scene to publish one 128 KiB page: 3 s per request for the 1550-page thesis (6.7 MB lane, 52 requests, ~170 s) while both host threads idled. Consecutive requests of an unchanged scene now reuse the prepared pages and pay only for the requested one.
pub fn render_view_with_resources(snapshot: &PdfSnapshot, selected: &[String], view: &ViewState, viewport: (f64, f64), overlay: Vec<OverlayLayer>, locale: Locale, requests: &semio_plugin::WindowResourceRequests<'_>) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    render_view_retaining(PAGED_CANVAS_MEMO_MIN_BYTES, snapshot, selected, view, viewport, overlay, locale, requests)
}

/// 🧊️ The identity of the retained paged canvas (its allocation address), for laws that assert a request reused or replaced it.
pub fn paged_canvas_identity() -> Option<usize> {
    PAGED_CANVAS.with(|slot| slot.borrow().as_ref().map(|memo| std::rc::Rc::as_ptr(&memo.pages) as usize))
}

/// 🧊️ [`render_view_with_resources`] retaining scenes of at least `min_bytes`.
pub fn render_view_retaining(min_bytes: usize, snapshot: &PdfSnapshot, selected: &[String], view: &ViewState, viewport: (f64, f64), overlay: Vec<OverlayLayer>, locale: Locale, requests: &semio_plugin::WindowResourceRequests<'_>) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let settings = ToolSettings::decode(&view.tools);
    let selected: &[String] = if settings.presenting { &[] } else { selected };
    let labels = pdf_editor_labels(locale);
    let shown = shown_pages(snapshot, view);
    let arranged = ToolSettings { spread: settings.spread, cover: settings.cover, presenting: settings.presenting, ..Default::default() }.encode();
    let still = ViewState { gesture: String::new(), editing: String::new(), tools: arranged, ..view.clone() };
    let painted = PAGED_CANVAS.with(|slot| slot.borrow().as_ref().filter(|memo| memo.painted.shown == shown && memo.painted.locale == locale && memo.painted.selected == selected && memo.view.layers == view.layers && PageLayout::of(&memo.view) == PageLayout::of(view) && *memo.snapshot == *snapshot)
        .map(|memo| (memo.painted.clone(), memo.snapshot.clone(), (memo.pages.window_id() == requests.window_id && memo.viewport == viewport && memo.view == still && memo.overlay == overlay).then(|| memo.pages.clone()))));
    let (painted, pages) = match painted {
        Some((painted, _, Some(pages))) => (painted, pages),
        retained => {
            let held = retained.as_ref().map(|(_, held, _)| held.clone());
            let painted = retained.map(|(painted, ..)| painted).unwrap_or_else(|| {
                CANVAS_PAINTS.with(|count| count.set(count.get() + 1));
                let paint = canvas_paint_layers(snapshot, &PageSheet::of(snapshot, view), shown.clone(), selected.iter().map(String::as_str), locale, &view.layers);
                let description = paint.description(locale);
                std::rc::Rc::new(PaintedCanvas { shown, selected: selected.to_vec(), locale, layers: paint.layers, description })
            });
            let mut layers = painted.layers.clone();
            layers.extend(media_intake_layer(&PageSheet::of(snapshot, view), painted.shown.clone(), view));
            layers.push(view_memory_layer(snapshot, view));
            layers.extend(presentation_layer(view, locale));
            let scene = scene_for_view(snapshot, layers, view, viewport, overlay.clone());
            let pages = std::rc::Rc::new(semio_plugin::prepare_scene_pages(BODY_KEY, &scene, requests.window_id)?);
            let memo = (pages.payload_bytes() >= min_bytes).then(|| PagedCanvasMemo { snapshot: held.unwrap_or_else(|| std::rc::Rc::new(snapshot.clone())), painted: painted.clone(), view: still, viewport, overlay, pages: pages.clone() });
            PAGED_CANVAS.with(|slot| *slot.borrow_mut() = memo);
            (painted, pages)
        }
    };
    let pages = match interaction_overlay(snapshot, selected, view, locale) {
        Some(layers) => {
            let mut live = Canvas2dScene::base(0.0, 0.0, 1.0, "[]".into());
            live.overlay_layers_json = Some(layers);
            std::rc::Rc::new(pages.with_overlay(&live))
        }
        None => pages,
    };
    semio_plugin::scene_surface_from_pages(BODY_KEY, semio_ui_contract::SurfaceKind::Canvas2d, &pages, labels.canvas_name.as_str(), Some(painted.description.as_str()), requests)
}

/// 🪟️ Selects addressed resource paging when the host advertises its receiver.
pub fn render_view_hosted(snapshot: &PdfSnapshot, selected: &[String], view: &ViewState, viewport: (f64, f64), overlay: Vec<OverlayLayer>, view_model: &semio_plugin::ViewModel, locale: Locale) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    match semio_plugin::WindowResourceRequests::scene(view_model, BODY_KEY) {
        Some(requests) => render_view_with_resources(snapshot, selected, view, viewport, overlay, locale, &requests),
        None => render_view(snapshot, selected, view, viewport, overlay, locale),
    }
}

/// 🔎 Hits of `query` over the text of every page object.
pub fn search(snapshot: &PdfSnapshot, query: &str, match_case: bool, control: &mut SearchControl<'_>) -> SearchOutcome {
    if query.is_empty() { return find_hits(&[], snapshot.pages.len(), query, match_case, control); }
    let texts: Vec<_> = visible_objects(snapshot, "").into_iter().filter(|o| o.kind == ObjectKind::Text).map(|o| SearchText { page: o.page, object: o.id, text: o.text }).collect();
    find_hits(&texts, snapshot.pages.len(), query, match_case, control)
}

/// 🖍️ Highlight layers over the objects holding `hits`; only pages with a hit are placed.
pub fn hit_layers(snapshot: &PdfSnapshot, sheet: &PageSheet, hits: &[SearchHit], active: Option<usize>) -> Vec<OverlayLayer> {
    indexed_hit_layers(&mut DocumentIndex::new(snapshot, sheet), snapshot, hits, active)
}

/// 🖍️ [`hit_layers`] over an index that already holds the placements.
pub fn indexed_hit_layers(index: &mut DocumentIndex, snapshot: &PdfSnapshot, hits: &[SearchHit], active: Option<usize>) -> Vec<OverlayLayer> {
    highlight_hits(hits, active, |id| index.object(snapshot, id).map(|object| object.rect))
}

/// 👥️ The page every object lives on, by object id.
pub fn object_page_of(snapshot: &PdfSnapshot) -> impl Fn(&str) -> Option<u32> + '_ {
    let pages = snapshot.pages.len();
    move |id| object_page_index(id).filter(|page| *page < pages).map(|page| page as u32).or_else(|| semio_s_artifact_stdio_pdf_presence_lane::page_of_object(id))
}

/// 👥️ Collaborator layers over the page `overlay` was projected for: selection frames, visible-area frames, carets and pointers.
pub fn peer_overlay_layers(index: &mut DocumentIndex, snapshot: &PdfSnapshot, overlay: &semio_s_artifact_stdio_pdf_presence_lane::PeerOverlay) -> Vec<OverlayLayer> {
    if overlay.selections.is_empty() && overlay.pointers.is_empty() && overlay.viewports.is_empty() && overlay.carets.is_empty() {
        return Vec::new();
    }
    let Some(page) = index.page_clip(overlay.page as usize) else { return Vec::new() };
    let index = std::cell::RefCell::new(index);
    semio_s_artifact_stdio_pdf_presence_lane::peer_layers(overlay, page, &|id| index.borrow_mut().object(snapshot, id).map(|object| object.rect))
}

/// 📣️ What an opened file's object window states: Save appends to the file, so removed content stays inside it until the file is rewritten. `None` for a document no file was opened into.
pub fn retained_content_note(objects: &[semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::PdfIndirectObject], locale: Locale) -> Option<&'static str> {
    if objects.is_empty() { return None; }
    Some(if semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::signature::inspect(objects).is_some() {
        pick_label(locale, "Save keeps removed content in this signed file. To erase it, run “Remove Signatures”, then “Remove hidden information”; this makes the signatures invalid.", "Speichern behält Entferntes in dieser signierten Datei. Zum Löschen „Signaturen entfernen“, dann „Verborgene Informationen entfernen“; das macht die Signaturen ungültig.")
    } else {
        pick_label(locale, "Save keeps removed content inside the file. Run “Remove hidden information” before sharing.", "Speichern behält Entferntes in der Datei. Vor dem Weitergeben „Verborgene Informationen entfernen“ ausführen.")
    })
}

//#endregion 🔭️ViewGlue
