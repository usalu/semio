//! 🧱️ Create layout app: the manifest stitch that builds the layout app definition from the per node definitions..

use semio_framework::InteractiveJobClassification;
use semio_plugin::{ActionArgDef,ActionArgOption,ActionDefinition,ActionKind,ArtifactKindSpec,Editor,GranularityDefinition,HierarchyProvider,HoverSpec,InteractionDefinition,InteractionRef,MediaClass,MediaForm,MediaType,MergeMode,OsMediaCapability,SelectionMethod,SelectionMode,SelectionSpec};
use semio_ui_locale::LocalizedLabel;
use semio_s_artifact_layout_layout_editor_commands::patch_page::page_format;
use semio_s_artifact_layout_layout_editor_commands::{align_selection,arrange_page,cards,flag_selection,import_document,import_file,nudge_selection,order_selection,zoom_view,LAYOUT_GRANULARITY_ELEMENT,LAYOUT_INTERACTION_ELEMENTS};
use semio_s_artifact_layout_layout_editor_commands::modes::edit;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::{blueprint,preview};
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::LAYOUT_PLAY_WINDOW_BLUEPRINT;
use semio_s_artifact_layout_layout_editor_panels::{catalogue as catalogue_panel,document as document_panel,find as find_panel,inspection as inspection_panel,preflight as preflight_panel,activity as activity_panel};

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

/// 📄️ The page choice of the export dialog: the format's default first, then a range field that overrides it.
fn export_page_args(rows: [(&str, &str, &str); 2]) -> Vec<ActionArgDef> {
    vec![
        choice("pages", "Pages", "Seiten", rows),
        ActionArgDef::text("range", LocalizedLabel::native("Page range", "Seitenbereich")).describe(LocalizedLabel::native("Such as 1-3, 5. Replaces the choice above.", "Zum Beispiel 1-3, 5. Ersetzt die Auswahl darüber.")),
    ]
}

const ALL_PAGES: (&str, &str, &str) = ("all", "All pages", "Alle Seiten");
const ACTIVE_PAGE: (&str, &str, &str) = ("active", "Active Page", "Aktive Seite");

/// 🔍️ The PNG export dialog: the pages, then the resolution. A scale is for callers that pass it themselves.
fn export_png_args() -> Vec<ActionArgDef> {
    let mut args = export_page_args([ACTIVE_PAGE, ALL_PAGES]);
    args.push(choice("dpi", "Resolution", "Auflösung", [("72", "72 dpi (screen)", "72 dpi (Bildschirm)"), ("150", "150 dpi (draft print)", "150 dpi (Probedruck)"), ("300", "300 dpi (print)", "300 dpi (Druck)"), ("600", "600 dpi (fine print)", "600 dpi (Feindruck)")]));
    args.push(ActionArgDef::number("scale", LocalizedLabel::native("Scale", "Maßstab")).hidden());
    args
}

/// 🎚️ One select argument over `(value, en, de)` rows, preset to the first.
fn choice<'a>(id: &str, en: &str, de: &str, rows: impl IntoIterator<Item = (&'a str, &'a str, &'a str)>) -> ActionArgDef {
    let rows: Vec<_> = rows.into_iter().collect();
    let first = rows.first().map_or("", |row| row.0);
    ActionArgDef::select(id, LocalizedLabel::native(en, de), rows.into_iter().map(|(value, en, de)| ActionArgOption::new(value, LocalizedLabel::native(en, de))).collect()).default_value(&first)
}

/// 🧺️ The palette commands on the selection and on pages, with their labels, arguments, descriptions and chords.
fn with_arrangements(editor: semio_plugin::plugin_app_close_prelude::EditorBuilder) -> semio_plugin::plugin_app_close_prelude::EditorBuilder {
    let commands = [
        ("nudgeSelection", "Nudge Selection", "Auswahl schrittweise verschieben", "selection", "Moves the selected frames by one page unit, or ten, in one direction.", "Verschiebt die ausgewählten Rahmen um eine oder zehn Seiteneinheiten in eine Richtung.", vec![choice("direction", "Direction", "Richtung", nudge_selection::DIRECTIONS.map(|row| (row.0, row.1, row.2))), ActionArgDef::toggle("large", LocalizedLabel::native("Ten units", "Zehn Einheiten")).default_value(&false)]),
        ("duplicateSelection", "Duplicate Selection", "Auswahl duplizieren", "selection", "Copies the selected frames beside themselves and selects the copies.", "Kopiert die ausgewählten Rahmen neben sich und wählt die Kopien aus.", vec![]),
        ("groupSelection", "Group", "Gruppieren", "selection", "Makes the selected frames and groups one group that is selected and moved as one.", "Fasst die ausgewählten Rahmen und Gruppen zu einer Gruppe zusammen, die gemeinsam gewählt und bewegt wird.", vec![]),
        ("ungroupSelection", "Ungroup", "Gruppierung aufheben", "selection", "Dissolves the selected groups; their frames stay selected.", "Löst die ausgewählten Gruppen auf; ihre Rahmen bleiben ausgewählt.", vec![]),
        ("renamePageGroup", "Rename Group", "Gruppe umbenennen", "selection", "Names one group of a page.", "Benennt eine Gruppe einer Seite.", vec![ActionArgDef::text("pageId", LocalizedLabel::native("Page", "Seite")), ActionArgDef::text("groupId", LocalizedLabel::native("Group", "Gruppe")), ActionArgDef::text("value", LocalizedLabel::native("Name", "Name"))]),
        ("alignSelection", "Align Selection", "Auswahl ausrichten", "selection", "Aligns the selected frames to each other, or one frame to its page.", "Richtet die ausgewählten Rahmen aneinander aus, oder einen Rahmen an seiner Seite.", vec![choice("edge", "Alignment", "Ausrichtung", align_selection::EDGES)]),
        ("distributeSelection", "Distribute Selection", "Auswahl verteilen", "selection", "Spaces three or more selected frames evenly.", "Verteilt drei oder mehr ausgewählte Rahmen gleichmässig.", vec![choice("axis", "Direction", "Richtung", align_selection::AXES)]),
        ("orderSelection", "Change Stacking Order", "Reihenfolge ändern", "selection", "Moves the selected frames forward or backward in the paint order.", "Schiebt die ausgewählten Rahmen in der Zeichenreihenfolge nach vorne oder hinten.", vec![choice("to", "Position", "Position", order_selection::ORDERS.map(|row| (row.0, row.1, row.2)))]),
        ("flagSelection", "Lock or Hide Selection", "Auswahl sperren oder ausblenden", "selection", "Locks, unlocks, hides or shows the selected frames.", "Sperrt, entsperrt, blendet ausgewählte Rahmen aus oder ein.", vec![choice("flag", "Change", "Änderung", flag_selection::FLAGS.map(|row| (row.0, row.1, row.2)))]),
        ("arrangePage", "Arrange Page", "Seite anordnen", "document", "Duplicates, deletes or moves the shown page.", "Dupliziert, löscht oder verschiebt die angezeigte Seite.", vec![choice("operation", "Operation", "Vorgang", arrange_page::PAGE_OPERATIONS.map(|row| (row.0, row.1, row.2)))]),
        ("setPageFormat", "Page Format", "Seitenformat", "document", "Sizes the shown page to a paper or screen format, keeping its orientation.", "Stellt die angezeigte Seite auf ein Papier- oder Bildschirmformat und behält die Ausrichtung.", vec![choice("format", "Format", "Format", page_format::choices().filter(|row| row.0 != page_format::CUSTOM))]),
        ("setPageOrientation", "Page Orientation", "Seitenausrichtung", "document", "Turns the shown page to portrait or landscape.", "Dreht die angezeigte Seite ins Hoch- oder Querformat.", vec![choice("orientation", "Orientation", "Ausrichtung", page_format::ORIENTATIONS)]),
    ];
    let editor = editor
        .command(semio_plugin::CommandDefinition::bounded_catalog("leaveGroup", LocalizedLabel::native("Leave Group", "Gruppe verlassen"), "selection", ActionKind::View).with_keys("escape"))
        .action_describe("leaveGroup", LocalizedLabel::native("Selects the entered group as a whole, or clears the selection outside every group.", "Wählt die betretene Gruppe als Ganzes aus oder hebt ausserhalb jeder Gruppe die Auswahl auf."))
        .action_interactive_job("leaveGroup", InteractiveJobClassification::Migrated);
    let editor = [("selectNextFrame", "Select Next Frame", "Nächsten Rahmen auswählen", "Selects the next frame of the shown page in reading order.", "Wählt den nächsten Rahmen der angezeigten Seite in Lesereihenfolge aus."), ("selectPreviousFrame", "Select Previous Frame", "Vorherigen Rahmen auswählen", "Selects the previous frame of the shown page in reading order.", "Wählt den vorherigen Rahmen der angezeigten Seite in Lesereihenfolge aus.")].into_iter().fold(editor, |editor, (id, en, de, en_about, de_about)| {
        editor.command(semio_plugin::CommandDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), "selection", ActionKind::View)).action_describe(id, LocalizedLabel::native(en_about, de_about)).action_interactive_job(id, InteractiveJobClassification::Migrated)
    });
    let editor = commands.into_iter().fold(editor, |editor, (id, en, de, category, en_about, de_about, args)| {
        let command = semio_plugin::CommandDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), category, ActionKind::Mutation);
        let command = match id { "duplicateSelection" => command.with_keys("mod+d"), "groupSelection" => command.with_keys("mod+g"), "ungroupSelection" => command.with_keys("mod+shift+g"), _ => command };
        editor.command(command).command_args(id, args).action_describe(id, LocalizedLabel::native(en_about, de_about)).action_interactive_job(id, InteractiveJobClassification::Migrated)
    });
    let editor = editor
        .action_use_when("setPageFormat", vec!["make the page A4".into(), "Seite auf A4 stellen".into()])
        .action_use_when("setPageOrientation", vec!["make the page landscape".into(), "Seite ins Querformat drehen".into()]);
    let editor = nudge_selection::DIRECTIONS.iter().fold(editor, |editor, (direction, .., key)| {
        [(false, (*key).to_string()), (true, format!("shift+{key}"))].into_iter().fold(editor, |editor, (large, keys)| editor.keybinding_with_args(keys, "nudgeSelection", semio_framework::dsl_value!({ "direction": direction.to_string(), "large": large })))
    });
    let editor = order_selection::ORDERS.iter().fold(editor, |editor, (to, .., keys)| editor.keybinding_with_args(*keys, "orderSelection", semio_framework::dsl_value!({ "to": to.to_string() })));
    with_text_editing(with_find(editor))
}

/// 🔎️ Find and replace over every story: `mod+f` opens the panel on its query field, `f3` and `shift+f3` repeat the last search.
fn with_find(editor: semio_plugin::plugin_app_close_prelude::EditorBuilder) -> semio_plugin::plugin_app_close_prelude::EditorBuilder {
    let query = || ActionArgDef::text("query", LocalizedLabel::native("Find", "Suchen"));
    let replacement = || ActionArgDef::text("replacement", LocalizedLabel::native("Replace with", "Ersetzen durch"));
    let options = || [ActionArgDef::toggle("matchCase", LocalizedLabel::native("Match case", "Groß-/Kleinschreibung beachten")).default_value(&false), ActionArgDef::toggle("wholeWord", LocalizedLabel::native("Whole word", "Ganzes Wort")).default_value(&false)];
    let search = || [query()].into_iter().chain(options()).collect::<Vec<_>>();
    let replace = || [query(), replacement()].into_iter().chain(options()).collect::<Vec<_>>();
    let commands = [
        ("findNext", "Find Next", "Weitersuchen", ActionKind::View, Some("f3"), "Selects the next match in the text of all stories and shows it; without a text it repeats the last search.", "Wählt den nächsten Treffer in den Texten aller Textflüsse aus und zeigt ihn; ohne Text wird die letzte Suche wiederholt.", search()),
        ("findPrevious", "Find Previous", "Rückwärts suchen", ActionKind::View, Some("shift+f3"), "Selects the match before the current one.", "Wählt den Treffer vor dem aktuellen aus.", search()),
        ("replaceText", "Replace", "Ersetzen", ActionKind::Mutation, None, "Replaces the current match, keeping the style at its start, and selects the next one.", "Ersetzt den aktuellen Treffer im Stil seines Anfangs und wählt den nächsten aus.", replace()),
        ("replaceAllText", "Replace All", "Alle ersetzen", ActionKind::Mutation, None, "Replaces every match in all stories as one undo step.", "Ersetzt alle Treffer in allen Textflüssen als einen Rückgängig-Schritt.", replace()),
    ];
    let editor = editor
        .command(layout_internal_command("setFind", LocalizedLabel::native("Set Search Option", "Suchoption festlegen"), "document", ActionKind::View))
        .action_interactive_job("setFind", InteractiveJobClassification::Migrated);
    let editor = editor.keybinding_with_args("mod+f", semio_framework::manifest::shortcuts::APP_FIND_ACTION_ID, semio_framework::dsl_value!({ "panelTabId": find_panel::LAYOUT_PLAY_FIND_TAB_ID.to_string(), "fieldKey": find_panel::LAYOUT_PLAY_FIND_QUERY_KEY.to_string() }));
    commands.into_iter().fold(editor, |editor, (id, en, de, kind, keys, en_about, de_about, args)| {
        let command = semio_plugin::CommandDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), "document", kind);
        let editor = editor.command(command).command_args(id, args).action_describe(id, LocalizedLabel::native(en_about, de_about)).action_interactive_job(id, InteractiveJobClassification::Migrated);
        match keys {
            Some(keys) => editor.keybinding_with_args(keys, id, semio_framework::dsl_value!({ "query": String::new() })),
            None => editor,
        }
    })
}

/// 🔤️ On-canvas text editing: what the canvas and its text field send, the Enter chord and the style, bold and italic of the selected text.
fn with_text_editing(editor: semio_plugin::plugin_app_close_prelude::EditorBuilder) -> semio_plugin::plugin_app_close_prelude::EditorBuilder {
    let inputs = [("canvasDoubleClick", "Canvas Double Click", "Leinwand-Doppelklick", ActionKind::View), ("textEditInput", "Type Text", "Text tippen", ActionKind::Mutation), ("textEditCommit", "Finish Text Editing", "Textbearbeitung beenden", ActionKind::Mutation), ("textEditCancel", "Cancel Text Editing", "Textbearbeitung abbrechen", ActionKind::View)];
    let editor = inputs.into_iter().fold(editor, |editor, (id, en, de, kind)| {
        editor.action_with(ActionDefinition { in_palette: false, ..ActionDefinition::new(id, LocalizedLabel::native(en, de), kind, "text-cursor") }).action_audience(id, semio_plugin::CapabilityAudience::Input).action_interactive_job(id, InteractiveJobClassification::Migrated)
    });
    let commands = [
        ("editText", "Edit Text", "Text bearbeiten", ActionKind::View, "Types into the selected text frame on the canvas.", "Schreibt auf der Leinwand in den ausgewählten Textrahmen.", vec![]),
        ("styleTextSelection", "Style Selected Text", "Markierten Text formatieren", ActionKind::Mutation, "Sets the text last selected on the canvas in a character style.", "Setzt den zuletzt auf der Leinwand markierten Text in ein Zeichenformat.", vec![ActionArgDef::text("styleId", LocalizedLabel::native("Character style", "Zeichenformat"))]),
        ("toggleBold", "Bold", "Fett", ActionKind::Mutation, "Switches bold on the text last selected on the canvas.", "Schaltet Fettdruck für den zuletzt auf der Leinwand markierten Text um.", vec![]),
        ("toggleItalic", "Italic", "Kursiv", ActionKind::Mutation, "Switches italic on the text last selected on the canvas.", "Schaltet Kursivschrift für den zuletzt auf der Leinwand markierten Text um.", vec![]),
        ("insertPageNumber", "Insert Page Number", "Seitenzahl einfügen", ActionKind::Mutation, "Inserts the number of the page into the edited text; on a parent page every page shows its own.", "Fügt die Seitenzahl in den bearbeiteten Text ein; auf einer Musterseite zeigt jede Seite ihre eigene.", vec![]),
        ("insertPageCount", "Insert Page Count", "Seitenanzahl einfügen", ActionKind::Mutation, "Inserts the number of pages of the document into the edited text.", "Fügt die Anzahl der Seiten des Dokuments in den bearbeiteten Text ein.", vec![]),
    ];
    commands.into_iter().fold(editor, |editor, (id, en, de, kind, en_about, de_about, args)| {
        let command = semio_plugin::CommandDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), "selection", kind);
        let command = match id {
            "editText" => command.with_keys("enter"),
            "toggleBold" => command.with_keys("mod+b"),
            "toggleItalic" => command.with_keys("mod+i"),
            _ => command,
        };
        editor.command(command).command_args(id, args).action_describe(id, LocalizedLabel::native(en_about, de_about)).action_interactive_job(id, InteractiveJobClassification::Migrated)
    })
}

//#region 🔖️Manifest
/// 🧲️ Blueprint gesture actions update one window. Transform commands commit geometry to the shared document.
/// 🧱️ The manifest stitch: one call per taxonomy node, each sourced from that node's own `definition()`.
/// Only the leaf action/keybinding declarations (which have no dedicated `_def` passthrough) are written
/// out inline.
pub fn create_layout_app() -> semio_plugin::AppDefinition {
    let [zoom_in, zoom_out, zoom_actual] = zoom_view::definitions();
    let editor = Editor::builder(semio_s_artifact_layout_layout_model::LAYOUT_DIALECT)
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
                export_stdio_kinds: semio_s_artifact_layout_layout_model::LAYOUT_EXPORT_STDIO_KINDS.iter().map(|kind| (*kind).into()).collect(),
                import_stdio_kinds: semio_s_artifact_layout_layout_model::LAYOUT_IMPORT_STDIO_KINDS.iter().map(|kind| (*kind).into()).collect(),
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
            .panel_tab_def(find_panel::definition())
            .panel_tab_def(preflight_panel::definition())
            .panel_tab_def(inspection_panel::definition())
            .panel_tab_def(activity_panel::definition())
            .panel_slot(activity_panel::LAYOUT_PLAY_BODY_ACTIVITY, semio_plugin::PanelSlot::Status)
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
            .shell_command("pickImportFile", LocalizedLabel::native("Import File…", "Datei importieren…"), "transfer")
            .shell_command("exportPdf", LocalizedLabel::native("Export PDF", "PDF exportieren"), "transfer")
            .shell_command("exportPng", LocalizedLabel::native("Export PNG", "PNG exportieren"), "transfer")
            .shell_command("exportSvg", LocalizedLabel::native("Export SVG", "SVG exportieren"), "transfer")
            .shell_command("exportPackage", LocalizedLabel::native("Export Package", "Paket exportieren"), "transfer")
            .shell_command("exportIdml", LocalizedLabel::native("Export IDML", "IDML exportieren"), "transfer")
            .shell_command("exportDxf", LocalizedLabel::native("Export DXF", "DXF exportieren"), "transfer")
            .shell_command("exportDwg", LocalizedLabel::native("Export DWG", "DWG exportieren"), "transfer")
            .shell_command("exportStep", LocalizedLabel::native("Export STEP", "STEP exportieren"), "transfer")
            .shell_command("exportJson", LocalizedLabel::native("Export JSON", "JSON exportieren"), "transfer")
            .command_args("exportPdf", export_page_args([ALL_PAGES, ACTIVE_PAGE]))
            .command_args("exportPng", export_png_args())
            .command_args("exportSvg", export_page_args([ACTIVE_PAGE, ALL_PAGES]))
            .command(layout_internal_command("patchPage", LocalizedLabel::native("Patch Page", "Seite aktualisieren"), "document", ActionKind::Mutation))
            .command(layout_internal_command("patchFrame", LocalizedLabel::native("Patch Frame", "Rahmen aktualisieren"), "document", ActionKind::Mutation))
            .command(layout_internal_command("patchDocument", LocalizedLabel::native("Patch Document", "Dokument aktualisieren"), "document", ActionKind::Mutation))
            .command(semio_plugin::CommandDefinition::bounded_catalog("deleteSelection", LocalizedLabel::native("Delete", "Löschen"), "selection", ActionKind::Mutation).destructive().with_keys("delete").with_keys("backspace"))
            .action_with(layout_internal_action("canvasDrop", LocalizedLabel::native("Canvas Drop", "Ablegen auf Leinwand"), ActionKind::Mutation))
            .shell_command("importDocumentRequest", LocalizedLabel::native("Open Document", "Dokument öffnen"), "transfer")
            .command(layout_internal_command("importDocument", LocalizedLabel::native("Import Document", "Dokument importieren"), "document", ActionKind::Mutation))
            .command_args("importDocument", ActionArgDef::file_drop(&import_document::DOCUMENT_FORMATS.iter().map(|(extension, _)| format!(".{extension}")).collect::<Vec<_>>().iter().map(String::as_str).collect::<Vec<_>>(), import_file::MAX_FILE_BYTES))
            .command(layout_internal_command("importFile", LocalizedLabel::native("Import File", "Datei importieren"), "document", ActionKind::Mutation))
            .command_args("importFile", [ActionArgDef::media_clipboard(&import_file::media_types(), import_file::MAX_FILE_BYTES), ActionArgDef::file_drop(&import_file::drop_types().iter().map(String::as_str).collect::<Vec<_>>(), import_file::MAX_FILE_BYTES), ActionArgDef::picture_original(import_file::MAX_PICTURE_BYTES)].concat())
            .action_with(layout_internal_action("setActivePage", LocalizedLabel::native("Set Active Page", "Aktive Seite festlegen"), ActionKind::View))
            .command(layout_internal_command("focusPreflightIssue", LocalizedLabel::native("Focus Preflight Issue", "Preflight-Problem fokussieren"), "document", ActionKind::View))
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::new("canvasPointerDown", LocalizedLabel::native("Canvas Pointer Down", "Leinwand-Zeiger gedrückt"), ActionKind::View, "mouse-pointer") })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::new("canvasPointerMove", LocalizedLabel::native("Canvas Pointer Move", "Leinwand-Zeiger bewegen"), ActionKind::View, "mouse-pointer") })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::new("canvasPointerUp", LocalizedLabel::native("Canvas Pointer Up", "Leinwand-Zeiger losgelassen"), ActionKind::Mutation, "mouse-pointer") })
            .action_with(layout_internal_action("canvasDragOver", LocalizedLabel::native("Canvas Drag Over", "Ziehen über Leinwand"), ActionKind::View))
            .action_with(layout_internal_action("canvasDragLeave", LocalizedLabel::native("Canvas Drag Leave", "Ziehen verlässt Leinwand"), ActionKind::View))
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::new("setCamera", LocalizedLabel::native("Set Camera", "Kamera festlegen"), ActionKind::View, "camera") })
            .action_describe("pickImage", LocalizedLabel::native("Opens the image file picker in the running app and places the chosen file in the layout; takes no arguments and needs a person to choose the file.", "Öffnet die Bilddateiauswahl in der laufenden App und platziert die gewählte Datei im Layout; braucht keine Argumente, eine Person muss die Datei auswählen."))
            .action_describe("pickImportFile", LocalizedLabel::native("Opens the file picker: a layout, package or IDML file replaces the document, PDF and STEP add pages, DXF, DWG and pictures are placed on the page. A person has to choose the file.", "Öffnet die Dateiauswahl: Layout-, Paket- oder IDML-Datei ersetzt das Dokument, PDF und STEP fügen Seiten hinzu, DXF, DWG und Bilder werden auf der Seite platziert. Eine Person muss die Datei auswählen."))
            .action_describe("addPage", LocalizedLabel::native("Appends a new page to the layout document.", "Fügt dem Layoutdokument eine neue Seite hinzu."))
            .action_use_when("addPage", vec!["add a page".into(), "new page in the layout".into()])
            .action_describe("addFrame", LocalizedLabel::native("Places a new frame on a page — the box that holds an image, a text block or a nested artifact.", "Platziert einen neuen Rahmen auf einer Seite — den Rahmen für ein Bild, einen Textblock oder ein eingebettetes Artefakt."))
            .action_use_when("addFrame", frame_search_phrases())
            .action_describe("patchPage", LocalizedLabel::native("Sets one named property of one page — its size, orientation, margins or name.", "Setzt eine benannte Eigenschaft einer Seite — Größe, Ausrichtung, Ränder oder Name."))
            .action_use_when("patchPage", vec!["change the page margins".into(), "rename the page".into()])
            .action_describe("patchFrame", LocalizedLabel::native("Sets one named property of one frame — its position, size, content binding or style.", "Setzt eine benannte Eigenschaft eines Rahmens — Position, Größe, Inhaltsbindung oder Stil."))
            .action_use_when("patchFrame", vec!["move a frame".into(), "resize this frame".into()])
            .action_describe("importDocumentRequest", LocalizedLabel::native("Opens an SVG, DXF, DWG, PDF, JSON, IDML or STEP file as this document.", "Öffnet eine SVG-, DXF-, DWG-, PDF-, JSON-, IDML- oder STEP-Datei als dieses Dokument."))
            .action_describe("importDocument", LocalizedLabel::native("Replaces the document with the handed-over file; geometry becomes drawings and text stays text.", "Ersetzt das Dokument durch die übergebene Datei; Geometrie wird zu Zeichnungen und Text bleibt Text."))
            .action_describe("exportJson", LocalizedLabel::native("Exports the whole document as JSON.", "Exportiert das gesamte Dokument als JSON."))
            .action_describe("importFile", LocalizedLabel::native("Places a dropped or pasted file on the active page as the card that reads it.", "Platziert eine abgelegte oder eingefügte Datei auf der aktiven Seite als die Karte, die sie liest."))
            .action_describe("patchDocument", LocalizedLabel::native("Sets one named property of the layout document — its name, print target, or data fields.", "Setzt eine benannte Eigenschaft des Layoutdokuments — Name, Druckziel oder Datenfelder."))
            .action_use_when("patchDocument", vec!["rename the layout".into(), "set the print target".into()])
            .action_describe("deleteSelection", LocalizedLabel::native("Removes the selected frames from the layout.", "Entfernt die ausgewählten Rahmen aus dem Layout."))
            .action_describe("exportPdf", LocalizedLabel::native("Renders the layout to a downloadable PDF: every page, or the pages chosen.", "Rendert das Layout in eine herunterladbare PDF-Datei: alle Seiten oder die gewählten."))
            .action_use_when("exportPdf", vec!["export the document as pdf".into(), "print this layout to pdf".into()])
            .action_describe("exportPng", LocalizedLabel::native("Renders the active page to a PNG at 72 to 600 dpi; several chosen pages download as one zip.", "Rendert die aktive Seite als PNG mit 72 bis 600 dpi; mehrere gewählte Seiten werden als eine Zip-Datei heruntergeladen."))
            .action_describe("exportSvg", LocalizedLabel::native("Renders the active page to an SVG vector document; several chosen pages download as one zip.", "Rendert die aktive Seite als SVG-Vektordokument; mehrere gewählte Seiten werden als eine Zip-Datei heruntergeladen."))
            .action_describe("exportStep", LocalizedLabel::native("Exports the active page geometry and text annotations as STEP.", "Exportiert Geometrie und Textanmerkungen der aktiven Seite als STEP."))
            .action_describe("exportIdml", LocalizedLabel::native("Exports editable pages, text and supported assets as an IDML package.", "Exportiert bearbeitbare Seiten, Text und unterstützte Assets als IDML-Paket."))
            .action_destructive("exportJson")
            .action_destructive("exportPng")
            .action_destructive("exportSvg")
            .action_destructive("exportPdf")
            .action_destructive("exportPackage")
            .action_destructive("exportStep")
            .action_destructive("exportIdml")
            .action_describe("exportDxf", LocalizedLabel::native("Exports all pages side by side as DXF: outlines, text and solid fills in the nearest AutoCAD colours; images and transparency are not carried.", "Exportiert alle Seiten nebeneinander als DXF: Umrisse, Text und Vollfüllungen in den nächstliegenden AutoCAD-Farben; Bilder und Transparenz entfallen."))
            .action_describe("exportDwg", LocalizedLabel::native("Exports all pages side by side as DWG: coloured outlines, text and fills as faces that show in shaded views; images and transparency are not carried.", "Exportiert alle Seiten nebeneinander als DWG: farbige Umrisse, Text und Füllungen als Flächen, die in schattierten Ansichten sichtbar sind; Bilder und Transparenz entfallen."))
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
            .action_interactive_job("pickImportFile", InteractiveJobClassification::Migrated)
            .action_interactive_job("addFrame", InteractiveJobClassification::Migrated)
            .action_interactive_job("addPage", InteractiveJobClassification::Migrated)
            .action_interactive_job("patchPage", InteractiveJobClassification::Migrated)
            .action_interactive_job("patchFrame", InteractiveJobClassification::Migrated)
            .action_interactive_job("patchDocument", InteractiveJobClassification::Migrated)
            .action_interactive_job("deleteSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("importFile", InteractiveJobClassification::Migrated)
            .action_interactive_job("importDocument", InteractiveJobClassification::Migrated)
            .action_interactive_job("importDocumentRequest", InteractiveJobClassification::Migrated)
            .action_interactive_job("exportJson", InteractiveJobClassification::Migrated)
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
            .action_describe("createPageDrawing", LocalizedLabel::native("Gives one named page without a Drawing an empty one in the size of the page.", "Gibt einer benannten Seite ohne Zeichnung eine leere Zeichnung in Seitengröße."))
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
            .action_with(zoom_in)
            .action_with(zoom_out)
            .action_with(zoom_actual)
            .action_describe("zoomIn", LocalizedLabel::native("Zooms the window in about its centre.", "Vergrössert das Fenster um seine Mitte."))
            .action_describe("zoomOut", LocalizedLabel::native("Zooms the window out about its centre.", "Verkleinert das Fenster um seine Mitte."))
            .action_describe("zoomActual", LocalizedLabel::native("Shows the window at 100 % about its centre.", "Zeigt das Fenster mit 100 % um seine Mitte."))
            .action_interactive_job("zoomIn", InteractiveJobClassification::Migrated)
            .action_interactive_job("zoomOut", InteractiveJobClassification::Migrated)
            .action_interactive_job("zoomActual", InteractiveJobClassification::Migrated)
            .window_kind_action_refs(LAYOUT_PLAY_WINDOW_BLUEPRINT, vec![
                "streamTranslateSelection".into(), "streamRotateSelection".into(), "streamScaleSelection".into(), "abortTransform".into(),
                "setActivePage".into(), "setCamera".into(), "zoomToPage".into(), "zoomIn".into(), "zoomOut".into(), "zoomActual".into(), "zoomToSelection".into(), "setWindowOption".into(),
                "canvasPointerDown".into(), "canvasPointerMove".into(), "canvasPointerUp".into(),
                "canvasDragOver".into(), "canvasDragLeave".into(), "canvasDrop".into(),
                "canvasDoubleClick".into(), "textEditInput".into(), "textEditCommit".into(), "textEditCancel".into(),
            ])
            .window_kind_action_refs(preview::LAYOUT_PLAY_WINDOW_PREVIEW, vec!["setActivePage".into(), "setCamera".into(), "zoomToPage".into(), "zoomIn".into(), "zoomOut".into(), "zoomActual".into()])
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
            .io(semio_s_artifact_layout_layout_engine::layout_io());
    with_arrangements(edit::tools::draw::definitions().into_iter().fold(editor, |editor, tool| editor.tool(tool))).build_definition()
}
//#endregion 🔖️Manifest
