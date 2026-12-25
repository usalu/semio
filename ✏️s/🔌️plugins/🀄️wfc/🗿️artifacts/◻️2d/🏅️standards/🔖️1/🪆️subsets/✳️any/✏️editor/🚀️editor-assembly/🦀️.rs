//! 🚀️ Editor assembly: the action and example argument helpers and the editor creation with its manifest stitch. See [`super`].

use super::*;

//#region 🔖️Manifest
/// 🀄️ One app-level catalogue action. `build_definition` pushes every action NO window kind owns
/// explicitly onto EVERY window kind, which is exactly what makes these reachable from either pane
/// and what stops `undeclaredActionDiagnostic` dropping them.
fn wfc2d_action(id: &'static str, en: &'static str, de: &'static str, kind: ActionKind) -> ActionDefinition {
    ActionDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), kind)
}

fn wfc2d_command(id: &'static str, en: &'static str, de: &'static str, kind: ActionKind) -> semio_plugin::CommandDefinition {
    semio_plugin::CommandDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), "document", kind)
}

/// 🗃️ The example picker's own argument form — one option per `crate::examples::sources()` row, in
/// picker order, defaulting to the document the editor boots on.
fn wfc2d_example_arg() -> Vec<ActionArgDef> {
    vec![ActionArgDef::select(
        "exampleId",
        LocalizedLabel::native("Example", "Beispiel"),
        vec![
            ActionArgOption::new(crate::examples::two_room_corridor::ID, crate::examples::two_room_corridor::label()),
            ActionArgOption::new(crate::examples::wall_roof_facade_strip::ID, crate::examples::wall_roof_facade_strip::label()),
            ActionArgOption::new(crate::examples::hex_ring::ID, crate::examples::hex_ring::label()),
            ActionArgOption::new(crate::examples::terrain_ring::ID, crate::examples::terrain_ring::label()),
        ],
    )]
}

/// 🗂️ The export picker: one option per declared export kind, svg first.
fn wfc2d_format_arg() -> Vec<ActionArgDef> {
    let label = |format: &str| match format {
        "svg" => LocalizedLabel::native("SVG picture", "SVG-Bild"),
        "png" => LocalizedLabel::native("PNG picture", "PNG-Bild"),
        "pdf" => LocalizedLabel::native("PDF page", "PDF-Seite"),
        "dxf" => LocalizedLabel::native("DXF drawing", "DXF-Zeichnung"),
        "dwg" => LocalizedLabel::native("DWG drawing", "DWG-Zeichnung"),
        "json" => LocalizedLabel::native("JSON problem", "JSON-Problem"),
        _ => LocalizedLabel::native("Text problem", "Text-Problem"),
    };
    vec![ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), crate::standards::v1::subsets::any::io::exchange::EXPORT_FORMATS.iter().map(|format| ActionArgOption::new(*format, label(format))).collect()).default_value(&"svg")]
}

/// 🎯️ One id argument that may stay blank: the verb then acts on the row the human selected in the artifact tree (or the slots selected on the canvas), see `dispatch_selected`.
fn wfc2d_id_arg(key: &'static str, en: &'static str, de: &'static str) -> ActionArgDef {
    ActionArgDef::text(key, LocalizedLabel::native(en, de))
}

/// 🖼️ The look an authoring verb paints: a shape picked from the list and a colour.
fn wfc2d_media_args() -> Vec<ActionArgDef> {
    vec![
        ActionArgDef::select(
            "shape",
            LocalizedLabel::native("Shape", "Form"),
            vec![
                ActionArgOption::new("empty", LocalizedLabel::native("Empty", "Leer")),
                ActionArgOption::new("square", LocalizedLabel::native("Square", "Quadrat")),
                ActionArgOption::new("diamond", LocalizedLabel::native("Diamond", "Raute")),
                ActionArgOption::new("triangle", LocalizedLabel::native("Triangle", "Dreieck")),
                ActionArgOption::new("bitmap", LocalizedLabel::native("Flat bitmap", "Flaches Bitmap")),
            ],
        )
        .default_value(&"square"),
        ActionArgDef::text("color", LocalizedLabel::native("Colour (#rrggbb)", "Farbe (#rrggbb)")).default_value(&"#94a3b8"),
    ]
}

/// 📝️ Staged argument forms. An entity-naming verb with no form dispatches an EMPTY id the
/// instant its palette row is activated, which `dispatch`'s guards now refuse by name — the
/// form is what makes the row usable rather than merely honest.
/// 🕹️ Declaring ONE interaction domain is what injects the framework's own
/// `interactionSelect`/`interactionHover`/`clearSelection`/`selectAll` verbs. Without it the
/// NodeGraph canvas' every node click is dropped as `undeclared-action`.
pub fn create_wfc2d_editor() -> semio_plugin::AppDefinition {
    let builder = Editor::builder(WFC_2D_DIALECT)
        .document(["semio", "wfc", "2d"])
        .artifact_kind(crate::artifact_kind())
        .icon_id("network")
        .mode_def(edit::definition())
        .default_mode_id(edit::WFC_2D_EDIT_MODE_ID)
        .tool(fill::definition())
        .window_kind_def(graph::definition())
        .window_kind_def(preview::definition());
    let builder = graph::commands().into_iter().fold(builder, |builder, command| builder.command(command));
    builder
        .default_layout(edit::layout())
        .panel_tab_def(artifact_panel::definition())
        .panel_tab_def(inspection_panel::definition())
        .keybinding("shift+enter", "collapse-selected-slots")
        .keybinding("shift+p", "pin-slots")
        .keybinding("shift+u", "release-slots")
        .keybinding("shift+k", "keep-preview")
        .keybinding("shift+n", "select-neighbours")
        .keybinding("shift+c", "select-connected")
        .interaction(artifact_panel::interaction())
        .window_kind_actions(preview::WFC_2D_PREVIEW_WINDOW, vec![wfc2d_action("solve", "Solve", "Lösen", ActionKind::Mutation), ActionDefinition { in_palette: false, ..wfc2d_action("canvasPointerDown", "Press on the Preview", "Vorschau drücken", ActionKind::View) }, ActionDefinition { in_palette: false, ..wfc2d_action("canvasPointerMove", "Drag on the Preview", "Auf der Vorschau ziehen", ActionKind::View) }, ActionDefinition { in_palette: false, ..wfc2d_action("canvasPointerUp", "Select on the Preview", "Auf der Vorschau wählen", ActionKind::View) }, ActionDefinition { in_palette: false, ..wfc2d_action("setCamera", "Sync Camera", "Kamera abgleichen", ActionKind::View) }])
        .window_kind_interactions(graph::WFC_GRAPH_WINDOW, vec![InteractionRef::new(artifact_panel::WFC_2D_SLOT_DOMAIN)])
        .window_kind_interactions(preview::WFC_2D_PREVIEW_WINDOW, vec![InteractionRef::new(artifact_panel::WFC_2D_SLOT_DOMAIN)])
        .command(wfc2d_command("pin-slots", "Pin Selected Slots", "Gewählte Slots anheften", ActionKind::Mutation))
        .command(wfc2d_command("restrict-slots", "Restrict Selected Slots", "Gewählte Slots einschränken", ActionKind::Mutation))
        .command(wfc2d_command("release-slots", "Release Selected Slots", "Gewählte Slots freigeben", ActionKind::Mutation))
        .command(wfc2d_command("keep-preview", "Keep Shown Result", "Angezeigtes Ergebnis übernehmen", ActionKind::Mutation))
        .command(wfc2d_command("collapse-selected-slots", "Collapse Selected Slots", "Gewählte Slots kollabieren", ActionKind::Mutation))
        .command(wfc2d_command("select-neighbours", "Select Neighbours", "Nachbarn auswählen", ActionKind::View))
        .command(wfc2d_command("select-connected", "Select Connected Slots", "Verbundene Slots auswählen", ActionKind::View))
        .command_args("pin-slots", vec![wfc2d_id_arg("tileId", "Tile (blank: armed tile)", "Kachel (leer: aktive Kachel)")])
        .command_args("restrict-slots", vec![wfc2d_id_arg("tileIds", "Tiles to keep (comma separated)", "Zu behaltende Kacheln (durch Komma getrennt)").required()])
        .command(semio_plugin::CommandDefinition::new(WFC_2D_SET_ACTIVE_EXAMPLE, LocalizedLabel::native("Set Active Example", "Aktives Beispiel festlegen"), "document", "panel-left", ActionKind::Mutation))
        .command_args(WFC_2D_SET_ACTIVE_EXAMPLE, wfc2d_example_arg())
        .command(wfc2d_command("exportMedia", "Export Board", "Brett exportieren", ActionKind::View))
        .command_args("exportMedia", wfc2d_format_arg())
        .command(wfc2d_command("loadMediaRequest", "Import Board…", "Brett importieren …", ActionKind::View))
        .command(semio_plugin::CommandDefinition { in_palette: false, ..wfc2d_command("importMediaFile", "Import Board File", "Brettdatei importieren", ActionKind::Mutation) })
        .action_destructive("importMediaFile")
        .action_destructive("delete-slot")
        .action_destructive(WFC_2D_SET_ACTIVE_EXAMPLE)
        .command(wfc2d_command("create-tile", "Create Tile", "Kachel erstellen", ActionKind::Mutation))
        .command(wfc2d_command("delete-tile", "Delete Tile", "Kachel löschen", ActionKind::Mutation))
        .action_destructive("delete-tile")
        .command(wfc2d_command("change-tile-weight", "Change Tile Weight", "Kachelgewicht ändern", ActionKind::Mutation))
        .command(wfc2d_command("change-tile-label", "Change Tile Label", "Kachelbezeichnung ändern", ActionKind::Mutation))
        .command(wfc2d_command("change-tile-media", "Change Tile Look", "Kachelaussehen ändern", ActionKind::Mutation))
        .command(wfc2d_command("create-rule", "Create Rule", "Regel erstellen", ActionKind::Mutation))
        .command(wfc2d_command("change-rule", "Change Rule", "Regel ändern", ActionKind::Mutation))
        .command(wfc2d_command("delete-rule", "Delete Rule", "Regel löschen", ActionKind::Mutation))
        .command(wfc2d_command("change-edge-relation", "Change Adjacency Relation", "Nachbarschaftsrelation ändern", ActionKind::Mutation))
        .action_destructive("delete-rule")
        .action_with(wfc2d_action("change-camera", "Change Camera", "Kamera ändern", ActionKind::View))
        .action_with(wfc2d_action("change-active-tile", "Arm Tile", "Kachel aktivieren", ActionKind::View))
        .action_with(ActionDefinition { in_palette: false, ..wfc2d_action(WFC_2D_NODE_GRAPH_EDIT, "Edit Graph", "Graph bearbeiten", ActionKind::Mutation) })
        .action_interactive_job(WFC_2D_NODE_GRAPH_EDIT, semio_framework::InteractiveJobClassification::Migrated)
        .action_with(ActionDefinition { in_palette: false, ..wfc2d_action(fill::COMMIT_FILL_ACTION_ID, "Commit Fill", "Füllen übernehmen", ActionKind::Mutation) })
        .command_args("create-tile", [vec![
            wfc2d_id_arg("id", "Tile (blank: next free id)", "Kachel (leer: nächste freie Id)"),
            ActionArgDef::text("label", LocalizedLabel::native("Label", "Bezeichnung")),
            ActionArgDef::number("weight", LocalizedLabel::native("Weight", "Gewicht")).default_value(&1.0),
        ], wfc2d_media_args()].concat())
        .command_args("delete-tile", vec![wfc2d_id_arg("id", "Tile (blank: selected row)", "Kachel (leer: gewählte Zeile)")])
        .command_args("change-tile-weight", vec![
            wfc2d_id_arg("tileId", "Tile (blank: selected row)", "Kachel (leer: gewählte Zeile)"),
            ActionArgDef::number("weight", LocalizedLabel::native("Weight", "Gewicht")).default_value(&1.0),
        ])
        .command_args("change-tile-label", vec![
            wfc2d_id_arg("tileId", "Tile (blank: selected row)", "Kachel (leer: gewählte Zeile)"),
            ActionArgDef::text("label", LocalizedLabel::native("Label (blank: none)", "Bezeichnung (leer: keine)")),
        ])
        .command_args("change-tile-media", [vec![wfc2d_id_arg("tileId", "Tile (blank: selected row)", "Kachel (leer: gewählte Zeile)")], wfc2d_media_args()].concat())
        .command_args("create-rule", vec![
            wfc2d_id_arg("id", "Rule (blank: next free id)", "Regel (leer: nächste freie Id)"),
            wfc2d_id_arg("tileAId", "Tile A (blank: first selected tile)", "Kachel A (leer: erste gewählte Kachel)"),
            wfc2d_id_arg("tileBId", "Tile B (blank: second selected tile)", "Kachel B (leer: zweite gewählte Kachel)"),
            ActionArgDef::text("relation", LocalizedLabel::native("Relation", "Relation")),
            ActionArgDef::toggle("allowed", LocalizedLabel::native("Allowed", "Erlaubt")).default_value(&true),
        ])
        .command_args("change-rule", vec![
            wfc2d_id_arg("id", "Rule (blank: selected row)", "Regel (leer: gewählte Zeile)"),
            wfc2d_id_arg("tileAId", "Tile A (blank: first selected tile)", "Kachel A (leer: erste gewählte Kachel)"),
            wfc2d_id_arg("tileBId", "Tile B (blank: second selected tile)", "Kachel B (leer: zweite gewählte Kachel)"),
            ActionArgDef::text("relation", LocalizedLabel::native("Relation", "Relation")),
            ActionArgDef::toggle("allowed", LocalizedLabel::native("Allowed", "Erlaubt")).default_value(&true),
        ])
        .command_args("delete-rule", vec![wfc2d_id_arg("id", "Rule (blank: selected row)", "Regel (leer: gewählte Zeile)")])
        .command_args("change-edge-relation", vec![
            wfc2d_id_arg("id", "Adjacency (blank: selected row)", "Kante (leer: gewählte Zeile)"),
            ActionArgDef::text("relation", LocalizedLabel::native("Relation", "Relation")).required(),
        ])
        .action_args("change-active-tile", vec![wfc2d_id_arg("tileId", "Tile (blank: selected row)", "Kachel (leer: gewählte Zeile)")])
        .interactive_jobs(InteractiveJobClassification::Migrated)
        .action_describe("change-seed", LocalizedLabel::native("Sets the random seed the solve starts from; the same seed, slots and rules always produce the same assignment.", "Legt den Zufallsstartwert des Lösers fest; derselbe Startwert mit denselben Slots und Regeln ergibt immer dieselbe Belegung."))
        .action_describe("pin-slots", LocalizedLabel::native("Pins every selected slot to one tile (the given or armed one) as one undo step; refused while a restriction excludes it.", "Heftet jeden gewählten Slot an eine Kachel an (die angegebene oder gewählte), in einem rückgängig machbaren Schritt; abgelehnt, solange eine Einschränkung sie ausschließt."))
        .action_describe("restrict-slots", LocalizedLabel::native("Leaves every selected slot only the listed tiles and drops its pin, as one undo step; naming every tile lifts the restriction.", "Schränkt jeden gewählten Slot auf die genannten Kacheln ein und gibt seine Anheftung frei, in einem rückgängig machbaren Schritt; alle Kacheln zu nennen hebt die Einschränkung auf."))
        .action_describe("release-slots", LocalizedLabel::native("Drops the pins and restrictions of every selected slot as one undo step.", "Entfernt Anheftungen und Einschränkungen aller gewählten Slots in einem rückgängig machbaren Schritt."))
        .action_describe("keep-preview", LocalizedLabel::native("Turns the shown assignment into pins, for the selected slots or for all when none is selected, as one undo step.", "Heftet die angezeigte Belegung an, für die gewählten Slots oder ohne Auswahl für alle, in einem rückgängig machbaren Schritt."))
        .action_describe("collapse-selected-slots", LocalizedLabel::native("Runs the solver for the selected slots only; the others stay open but consistent. The document does not change.", "Löst nur die gewählten Slots; die übrigen bleiben offen, aber widerspruchsfrei. Das Dokument ändert sich nicht."))
        .action_describe("select-neighbours", LocalizedLabel::native("Grows the selection by every slot one edge away.", "Erweitert die Auswahl um alle Slots im Abstand einer Kante."))
        .action_describe("select-connected", LocalizedLabel::native("Selects every slot reachable from the selection over edges.", "Wählt alle über Kanten erreichbaren Slots aus."))
        .action_describe("solve", LocalizedLabel::native("Starts the fill tool run that assigns a tile to every slot of the 2D slot graph along its adjacency edges; the result is a preview and does not change the document.", "Startet den Füll-Werkzeuglauf, der jedem Slot des 2D-Slotgraphen entlang seiner Nachbarschaftskanten eine Kachel zuweist; das Ergebnis ist eine Vorschau und ändert das Dokument nicht."))
        .action_describe("commit-fill", LocalizedLabel::native("A fill run delivers its result through this verb itself; do not call it. Run Fill, then keep the shown result with keep-preview. The document is not changed.", "Ein Füll-Lauf liefert sein Ergebnis selbst über dieses Verb; nicht aufrufen. Füllen ausführen und das angezeigte Ergebnis mit keep-preview übernehmen. Das Dokument ändert sich nicht."))
        .action_describe("create-slot", LocalizedLabel::native("Adds a new slot, a 2D box the solve assigns one tile to, with the given id, position and size; refused when the id is taken.", "Fügt einen neuen Slot hinzu, ein 2D-Feld, dem der Löser eine Kachel zuweist, mit der angegebenen Id, Position und Größe; eine vergebene Id wird abgelehnt."))
        .action_describe("delete-slot", LocalizedLabel::native("Removes a slot by id together with every adjacency edge connected to it.", "Entfernt einen Slot anhand seiner Id samt aller mit ihm verbundenen Nachbarschaftskanten."))
        .action_describe("move-slot", LocalizedLabel::native("Moves a slot so its lower corner sits at the given x, y; its size and connections stay the same.", "Verschiebt einen Slot so, dass seine untere Ecke bei x, y liegt; Größe und Verbindungen bleiben erhalten."))
        .action_describe("resize-slot", LocalizedLabel::native("Sets a slot's width and height; the preview scales the assigned tile into this box, and a zero or negative size is refused.", "Legt Breite und Höhe eines Slots fest; die Vorschau skaliert die zugewiesene Kachel in dieses Feld, eine Größe von null oder weniger wird abgelehnt."))
        .action_describe("connect-slots", LocalizedLabel::native("Adds an adjacency edge with the given id and relation between two slots, so the solve must pick tiles the rules allow side by side there.", "Fügt zwischen zwei Slots eine Nachbarschaftskante mit der angegebenen Id und Relation hinzu, sodass der Löser dort nur laut Regeln verträgliche Kacheln wählt."))
        .action_describe("disconnect-slots", LocalizedLabel::native("Removes one adjacency edge by id, so its two slots no longer constrain each other.", "Entfernt eine Nachbarschaftskante anhand ihrer Id, sodass sich ihre beiden Slots nicht mehr gegenseitig einschränken."))
        .action_describe("pin-slot", LocalizedLabel::native("Pins one slot to the given tile, or to the armed tile when none is given; the solve must keep it.", "Heftet einen Slot an die angegebene Kachel an, ohne Angabe an die gewählte Kachel; der Löser muss sie beibehalten."))
        .action_describe("unpin-slot", LocalizedLabel::native("Releases the tile pin of one slot so the solve may choose any tile for it again.", "Gibt die Kachelanheftung eines Slots frei, sodass der Löser wieder jede Kachel dafür wählen darf."))
        .action_describe("setActiveExample", LocalizedLabel::native("Replaces the whole document (slots, edges, tiles, rules and seed) with one of the plugin's bundled 2D slot-graph examples, by example id; with none given it restores the initial example. One undo step.", "Ersetzt das gesamte Dokument (Slots, Kanten, Kacheln, Regeln und Startwert) durch eines der mitgelieferten 2D-Slotgraph-Beispiele, anhand der Beispiel-Id; ohne Angabe wird das Ausgangsbeispiel wiederhergestellt. Ein rückgängig machbarer Schritt."))
        .action_describe("create-tile", LocalizedLabel::native("Adds a new placeable tile with the given id, label and weight to the tile catalogue; refused when the id is taken.", "Fügt dem Kachelkatalog eine neue setzbare Kachel mit der angegebenen Id, Bezeichnung und Gewichtung hinzu; eine vergebene Id wird abgelehnt."))
        .action_describe("delete-tile", LocalizedLabel::native("Removes a tile from the catalogue together with every rule that names it and every slot pinned to it.", "Entfernt eine Kachel aus dem Katalog samt aller Regeln, die sie nennen, und aller Slots, die auf sie angeheftet sind."))
        .action_describe("change-tile-weight", LocalizedLabel::native("Sets how strongly the solve favours one tile when several fit a slot; a higher weight makes it more frequent.", "Legt fest, wie stark der Löser eine Kachel bevorzugt, wenn mehrere in einen Slot passen; ein höheres Gewicht macht sie häufiger."))
        .action_describe("change-tile-label", LocalizedLabel::native("Renames one tile; a blank label removes it so the tile shows its id. Weight, look and rules stay unchanged.", "Benennt eine Kachel um; eine leere Bezeichnung entfernt sie, sodass die Kachel ihre Id zeigt. Gewicht, Aussehen und Regeln bleiben unverändert."))
        .action_describe("change-tile-media", LocalizedLabel::native("Sets the look of one tile to a shape in a colour, or clears it with the empty shape; its id, weight and rules stay unchanged.", "Setzt das Aussehen einer Kachel auf eine Form in einer Farbe oder leert es mit der leeren Form; Id, Gewicht und Regeln bleiben unverändert."))
        .action_describe("change-rule", LocalizedLabel::native("Rewrites one adjacency rule: its two tiles, its relation and whether the pair is allowed; the rule keeps its id.", "Schreibt eine Nachbarschaftsregel um: ihre zwei Kacheln, ihre Relation und ob das Paar erlaubt ist; die Regel behält ihre Id."))
        .action_describe("change-edge-relation", LocalizedLabel::native("Sets the relation name of one adjacency edge; the two slots it joins stay the same.", "Setzt den Relationsnamen einer Nachbarschaftskante; die beiden verbundenen Slots bleiben dieselben."))
        .action_describe("create-rule", LocalizedLabel::native("Allows or forbids tile B next to tile A under a named relation; along each edge the solve only places tile pairs the rules allow.", "Erlaubt oder verbietet Kachel B neben Kachel A unter einer benannten Relation; entlang jeder Kante setzt der Löser nur erlaubte Kachelpaare."))
        .action_describe("delete-rule", LocalizedLabel::native("Removes one adjacency rule by id, withdrawing the permission or ban it stated.", "Entfernt eine Nachbarschaftsregel anhand ihrer Id und nimmt die Erlaubnis oder das Verbot zurück, das sie ausdrückte."))
        .action_describe("change-active-tile", LocalizedLabel::native("Arms the tile that a pin gesture in this window assigns; only the editor's view state changes, not the document.", "Wählt die Kachel, die eine Anheften-Geste in diesem Fenster zuweist; nur der Ansichtszustand des Editors ändert sich, nicht das Dokument."))
        .action_describe("exportMedia", LocalizedLabel::native("Downloads the board as the preview shows it (svg, png, pdf, dxf, dwg; unsolved slots as outlines) or the whole problem (json, text); the document does not change.", "Lädt das Brett so herunter, wie die Vorschau es zeigt (svg, png, pdf, dxf, dwg; ungelöste Slots als Umriss), oder das ganze Problem (json, Text); das Dokument ändert sich nicht."))
        .action_describe("loadMediaRequest", LocalizedLabel::native("Opens a file picker for a json or wfc2d text board, which then replaces this document.", "Öffnet die Dateiauswahl für ein JSON- oder wfc2d-Textbrett, das dann dieses Dokument ersetzt."))
        .action_describe("importMediaFile", LocalizedLabel::native("Takes the opened board file and replaces the whole document with it as one undoable step; svg, pdf, dxf and dwg are pictures and are not read.", "Übernimmt die geöffnete Brettdatei und ersetzt damit das ganze Dokument in einem rückgängig machbaren Schritt; svg, pdf, dxf und dwg sind Bilder und werden nicht gelesen."))
        .action_audience("canvasPointerDown", semio_plugin::CapabilityAudience::Input)
        .action_audience("canvasPointerMove", semio_plugin::CapabilityAudience::Input)
        .action_audience("canvasPointerUp", semio_plugin::CapabilityAudience::Input)
        .action_audience("setCamera", semio_plugin::CapabilityAudience::Input)
        .action_audience("change-camera", semio_plugin::CapabilityAudience::Chrome)
        .action_audience("nodeGraphEdit", semio_plugin::CapabilityAudience::Input)
        .build_definition()
}
//#endregion 🔖️Manifest
