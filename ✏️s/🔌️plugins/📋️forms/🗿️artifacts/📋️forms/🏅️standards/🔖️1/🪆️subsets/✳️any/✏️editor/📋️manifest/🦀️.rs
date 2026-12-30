//! 📋️ Forms manifest: the app manifest stitch of `create_forms_app`.

use super::*;

//#region 🔖️Manifest
fn move_direction(direction: &str) -> semio_framework_value::DslValue {
    semio_framework_value::DslValue::Object(vec![("direction".into(), semio_framework_value::DslValue::String(direction.into()))])
}

/// 🏷️ The English and German name of a built-in question kind.
fn kind_name(kind: &str) -> LocalizedLabel {
    let (en, de) = match kind {
        "text" => ("Text", "Text"), "longText" => ("Long Text", "Langtext"), "number" => ("Number", "Zahl"), "slider" => ("Slider", "Schieberegler"),
        "boolean" => ("Yes or No", "Ja oder Nein"), "single" => ("Single Select", "Einzelauswahl"), "multi" => ("Multi Select", "Mehrfachauswahl"),
        "date" => ("Date", "Datum"), "color" => ("Color", "Farbe"), "image" => ("Image", "Bild"), "file" => ("File", "Datei"), "vector" => ("Vector", "Vektor"),
        "note" => ("Note", "Notiz"), "email" => ("Email", "E-Mail"), "url" => ("Web Address", "Webadresse"), "phone" => ("Phone", "Telefon"), "time" => ("Time", "Uhrzeit"),
        "dateTime" => ("Date and Time", "Datum und Uhrzeit"), "rating" => ("Rating", "Bewertung"), "scale" => ("Scale", "Skala"), "ranking" => ("Ranking", "Rangfolge"),
        "matrix" => ("Matrix", "Matrix"), "signature" => ("Signature", "Unterschrift"), other => return LocalizedLabel::data(other),
    };
    LocalizedLabel::native(en, de)
}

/// 🧱️ The manifest stitch: one call per taxonomy node, each sourced from that node's own `definition()`.
/// Only the leaf action/keybinding declarations (which have no dedicated `_def` passthrough) are written
/// out inline.
///
/// 🚧️ SDK GAP (contract §2.4, w0-f-report Gap 4): `EditorBuilder` has no `.example(...)`/`.workflow(...)`
/// methods — the `"forms"` workflow tag the pre-migration `App`-based manifest carried is dropped here, not ported.
/// The subset's own `📚️examples/🎬️demo` facet is the likely intended replacement mechanism; flagged
/// for the coordinator, not fixed locally.
pub fn create_forms_app() -> AppDefinition {
    Editor::builder(crate::FORMS_DIALECT)
        .command(CommandDefinition { in_palette: false, ..CommandDefinition::bounded_catalog("setContributions", LocalizedLabel::native("Set Contributions", "Beiträge festlegen"), "host", ActionKind::View).with_args([ActionArgDef::text("json", LocalizedLabel::native("Contributions", "Beiträge"))]) })
            .document(["semio", "forms"])
            .artifact_kind(crate::artifact_kind())
            .icon_id("forms")
            .mode_def(blueprint::definition())
            .mode_def(fill::definition())
            .mode_def(responses::definition())
            .named_layout(fill::layout())
            .named_layout(responses::layout())
            .default_mode_id(blueprint::FORMS_PLAY_MODE_BLUEPRINT)
            .window_kind_def(builder::definition())
            .window_kind_def(try_window::definition())
            .window_kind_def(responses::results::definition())
            .default_layout(blueprint::layout())
            .panel_tab_def(document_panel::definition())
            .panel_tab_def(catalogue_panel::definition())
            .panel_tab_def(inspection_panel::definition())
            .mutation_command("addStep", LocalizedLabel::native("Add Step", "Schritt hinzufügen"), "document")
            .mutation_command("addBlock", LocalizedLabel::native("Add Question", "Frage hinzufügen"), "document")
            .mutation_command("removeBlock", LocalizedLabel::native("Remove Question", "Frage entfernen"), "document")
            .mutation_command("patchQuestions", LocalizedLabel::native("Patch Questions", "Fragen aktualisieren"), "document")
            .mutation_command("patchQuestionOptions", LocalizedLabel::native("Patch Question Options", "Fragenoptionen aktualisieren"), "document")
            .mutation_command("addQuestionOption", LocalizedLabel::native("Add Question Option", "Fragenoption hinzufügen"), "document")
            .mutation_command("removeQuestionOption", LocalizedLabel::native("Remove Question Option", "Fragenoption entfernen"), "document")
            .mutation_command("patchVectorField", LocalizedLabel::native("Patch Vector Field", "Vektorfeld aktualisieren"), "document")
            .mutation_command("addVectorField", LocalizedLabel::native("Add Vector Field", "Vektorfeld hinzufügen"), "document")
            .mutation_command("removeVectorField", LocalizedLabel::native("Remove Vector Field", "Vektorfeld entfernen"), "document")
            .mutation_command("moveBlock", LocalizedLabel::native("Move Question", "Frage verschieben"), "document")
            .mutation_command("moveStep", LocalizedLabel::native("Move Step", "Schritt verschieben"), "document")
            .mutation_command("removeStep", LocalizedLabel::native("Remove Step", "Schritt entfernen"), "document")
            .mutation_command("patchStep", LocalizedLabel::native("Patch Step", "Schritt aktualisieren"), "document")
            .mutation_command("updateForm", LocalizedLabel::native("Update Form", "Formular aktualisieren"), "document")
            .mutation("dropQuestionKind", LocalizedLabel::native("Drop Question Kind", "Frageart ablegen"))
            .action_audience("dropQuestionKind", semio_plugin::CapabilityAudience::Agent)
            .mutation_command("setActiveExample", LocalizedLabel::native("Use Form Template", "Formularvorlage verwenden"), "document")
            .mutation_command("setSpecJson", LocalizedLabel::native("Import Form Design JSON", "Formularentwurf aus JSON importieren"), "document")
            .view_action("setTryValue", LocalizedLabel::native("Set Try Value", "Testwert festlegen"))
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog(set_try_value::SET_TRY_VALUE_STEP_ACTION_ID, LocalizedLabel::native("Set Try Value Step", "Testwert-Schritt festlegen"), ActionKind::View) })
            .action_interactive_job("setTryValue", InteractiveJobClassification::Migrated)
            .action_interactive_job(set_try_value::SET_TRY_VALUE_STEP_ACTION_ID, InteractiveJobClassification::Migrated)
            .view_action("setTryValues", LocalizedLabel::native("Set Try Values", "Testwerte festlegen"))
            .view_action("resetTry", LocalizedLabel::native("Reset Try", "Test zurücksetzen"))
            .view_action("previousStep", LocalizedLabel::native("Previous Step", "Vorheriger Schritt"))
            .view_action("nextStep", LocalizedLabel::native("Next Step", "Nächster Schritt"))
            .mutation("submit", LocalizedLabel::native("Submit", "Absenden"))
            .command(semio_plugin::CommandDefinition { in_palette: false, ..semio_plugin::CommandDefinition::bounded_catalog("openSharedLink", LocalizedLabel::native("Open Shared Form", "Geteiltes Formular öffnen"), "transfer", ActionKind::Mutation) })
            .command_args("openSharedLink", vec![ActionArgDef::text("payload", LocalizedLabel::native("Shared Form", "Geteiltes Formular")), ActionArgDef::text("parameters", LocalizedLabel::native("Prefill", "Vorausfüllung"))])
            .view_action("showResponses", LocalizedLabel::native("Show Responses", "Antworten anzeigen"))
            .action_audience("showResponses", semio_plugin::CapabilityAudience::Chrome)
            .action_interactive_job("showResponses", InteractiveJobClassification::Migrated)
            .shell_command("exportSnapshot", LocalizedLabel::native("Export Form", "Formular exportieren"), "transfer")
            .shell_command("exportResponses", LocalizedLabel::native("Export Responses", "Antworten exportieren"), "transfer")
            .shell_command("exportTable", LocalizedLabel::native("Export Table", "Tabelle exportieren"), "transfer")
            .app_command("openFill", LocalizedLabel::native("Fill Form", "Formular ausfüllen"), "transfer", ActionKind::Shell)
            .app_command("openThanksLink", LocalizedLabel::native("Open Thank-you Link", "Link der Dankesseite öffnen"), "transfer", ActionKind::Shell)
            .app_command("importTableRequest", LocalizedLabel::native("Import Table or Form…", "Tabelle oder Formular importieren…"), "transfer", ActionKind::Shell)
            .command(semio_plugin::CommandDefinition::bounded_catalog("importTableFile", LocalizedLabel::native("Import Table File", "Tabellendatei importieren"), "transfer", ActionKind::Mutation).with_in_palette(false))
            .command_args("exportTable", vec![
                ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), vec![ActionArgOption::new("xlsx", LocalizedLabel::data("XLSX")), ActionArgOption::new("csv", LocalizedLabel::data("CSV")), ActionArgOption::new("tsv", LocalizedLabel::data("TSV")), ActionArgOption::new("json", LocalizedLabel::data("JSON")), ActionArgOption::new("zip", LocalizedLabel::data("ZIP"))]).default_value(&"xlsx"),
                ActionArgDef::select("table", LocalizedLabel::native("Table (csv and tsv)", "Tabelle (csv und tsv)"), vec![ActionArgOption::new("definition", LocalizedLabel::native("Questions", "Fragen")), ActionArgOption::new("responses", LocalizedLabel::native("Responses", "Antworten"))]).default_value(&"definition"),
            ])
            .command_args("importTableFile", ActionArgDef::file_drop(&import_table_request::FORMS_TABLE_EXTENSIONS, import_table_request::FORMS_TABLE_FILE_RAW_BYTES))
            .action_describe("exportTable", LocalizedLabel::native("Downloads the questions or the responses as a table, both as a spreadsheet, or the whole form as JSON or ZIP.", "Lädt die Fragen oder die Antworten als Tabelle, beide als Tabellenkalkulation oder das ganze Formular als JSON oder ZIP herunter."))
            .action_describe("openFill", LocalizedLabel::native("Opens the live form in its own window.", "Öffnet das ausfüllbare Formular in einem eigenen Fenster."))
            .action_describe("openThanksLink", LocalizedLabel::native("Opens the address the thank-you page links to.", "Öffnet die Adresse, auf die die Dankesseite verweist."))
            .action_describe("importTableRequest", LocalizedLabel::native("Opens the host's file picker for a CSV, TSV, XLSX, JSON or ZIP file, which is then merged into the form.", "Öffnet die Dateiauswahl des Hosts für eine CSV-, TSV-, XLSX-, JSON- oder ZIP-Datei, die dann in das Formular eingefügt wird."))
            .action_describe("importTableFile", LocalizedLabel::native("Merges the questions and responses of a file into the form by id, as one undoable edit, and names every row it could not use.", "Fügt die Fragen und Antworten einer Datei anhand ihrer Id als eine rückgängig machbare Änderung in das Formular ein und nennt jede nicht verwendbare Zeile."))
            .action_destructive("exportTable")
            .action_destructive("importTableFile")
            .shell_command("importForm", LocalizedLabel::native("Import File…", "Datei importieren…"), "transfer")
            .mutation_command("applyImport", LocalizedLabel::native("Apply Import", "Import übernehmen"), "document")
            .view_action("cancelImport", LocalizedLabel::native("Cancel Import", "Import abbrechen"))
            .action_audience("cancelImport", semio_plugin::CapabilityAudience::Chrome)
            .command_args("exportSnapshot", vec![
                ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), vec![
                    ActionArgOption::new("forms", LocalizedLabel::native("Form File", "Formulardatei")),
                    ActionArgOption::new("json", LocalizedLabel::data("JSON")),
                    ActionArgOption::new("zip", LocalizedLabel::data("ZIP")),
                ]).default_value(&"forms"),
                ActionArgDef::toggle("responses", LocalizedLabel::native("Include Responses", "Antworten einschließen")).default_value(&true),
            ])
            .action_describe("importForm", LocalizedLabel::native("Picks a .forms, .json, .zip or question .csv file and previews what importing it changes.", "Wählt eine .forms-, .json-, .zip- oder Fragen-.csv-Datei und zeigt, was der Import ändert."))
            .action_describe("applyImport", LocalizedLabel::native("Applies the previewed import as one step that undo takes back.", "Übernimmt den angezeigten Import in einem Schritt, den Rückgängig zurücknimmt."))
            .action_describe("cancelImport", LocalizedLabel::native("Drops the previewed import without changing the form.", "Verwirft den angezeigten Import, ohne das Formular zu ändern."))
            .action_interactive_job("importForm", InteractiveJobClassification::Migrated)
            .action_interactive_job("applyImport", InteractiveJobClassification::Migrated)
            .action_interactive_job("cancelImport", InteractiveJobClassification::Migrated)
            .mutation_command("discardResponse", LocalizedLabel::native("Remove Response", "Antwort entfernen"), "document")
            .command_args("exportResponses", vec![ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), vec![ActionArgOption::new("json", LocalizedLabel::data("JSON")), ActionArgOption::new("csv", LocalizedLabel::data("CSV")), ActionArgOption::new("xlsx", LocalizedLabel::data("XLSX"))]).default_value(&"json")])
            .command_args("discardResponse", vec![ActionArgDef::text("id", LocalizedLabel::native("Response", "Antwort")).required().hidden()])
            .action_describe("exportResponses", LocalizedLabel::native("Downloads stored submissions with their original labels and typed answer values.", "Lädt gespeicherte Antworten mit ihren ursprünglichen Bezeichnungen und typisierten Werten herunter."))
            .action_describe("discardResponse", LocalizedLabel::native("Removes one saved response. Undo restores it.", "Entfernt eine gespeicherte Antwort. Rückgängig stellt sie wieder her."))
            .action_describe("addStep", LocalizedLabel::native("Appends a new step (a page of questions) to the form.", "Fügt dem Formular einen neuen Schritt (eine Seite mit Fragen) hinzu."))
            .action_use_when("addStep", vec!["add a page to the form".into(), "new step".into()])
            .action_describe("patchStep", LocalizedLabel::native("Changes a page title or description.", "Ändert den Titel oder die Beschreibung einer Seite."))
            .action_describe("removeStep", LocalizedLabel::native("Removes one step and every question on it from the form.", "Entfernt einen Schritt samt allen darauf liegenden Fragen aus dem Formular."))
            .action_describe("moveStep", LocalizedLabel::native("Reorders one step within the form.", "Ordnet einen Schritt im Formular um."))
            .action_describe("addBlock", LocalizedLabel::native("Adds a new question of the given kind to a step of the form.", "Fügt einem Schritt des Formulars eine neue Frage der angegebenen Art hinzu."))
            .action_use_when("addBlock", vec!["add a question".into(), "add a multiple choice field".into(), "add a text input to the form".into()])
            .action_describe("removeBlock", LocalizedLabel::native("Removes one question from the form by id.", "Entfernt eine Frage anhand ihrer Id aus dem Formular."))
            .action_describe("patchQuestions", LocalizedLabel::native("Sets one named property on one or more questions — label, help text, required flag, kind or validation.", "Setzt eine benannte Eigenschaft auf einer oder mehreren Fragen — Beschriftung, Hilfetext, Pflichtfeld, Art oder Validierung."))
            .action_use_when("patchQuestions", vec!["rename a question".into(), "make this question required".into()])
            .action_describe("moveBlock", LocalizedLabel::native("Reorders one question, within its step or onto another one.", "Ordnet eine Frage um — innerhalb ihres Schritts oder auf einen anderen."))
            .action_describe("dropQuestionKind", LocalizedLabel::native("Creates a question of the given kind at a drop target in the form outline.", "Erzeugt eine Frage der angegebenen Art an einer Ablagestelle in der Formularübersicht."))
            .action_describe("addQuestionOption", LocalizedLabel::native("Adds one selectable option to a choice question.", "Fügt einer Auswahlfrage eine auswählbare Option hinzu."))
            .action_describe("removeQuestionOption", LocalizedLabel::native("Removes one selectable option from a choice question.", "Entfernt eine auswählbare Option aus einer Auswahlfrage."))
            .action_describe("patchQuestionOptions", LocalizedLabel::native("Sets one named property on a choice question's options.", "Setzt eine benannte Eigenschaft auf den Optionen einer Auswahlfrage."))
            .action_describe("addVectorField", LocalizedLabel::native("Adds one component field to a vector-valued question.", "Fügt einer vektorwertigen Frage ein Komponentenfeld hinzu."))
            .action_describe("removeVectorField", LocalizedLabel::native("Removes one component field from a vector-valued question.", "Entfernt ein Komponentenfeld aus einer vektorwertigen Frage."))
            .action_describe("patchVectorField", LocalizedLabel::native("Sets one named property of a vector-valued question's component field.", "Setzt eine benannte Eigenschaft eines Komponentenfelds einer vektorwertigen Frage."))
            .action_describe("updateForm", LocalizedLabel::native("Changes the title of the form.", "Ändert den Titel des Formulars."))
            .action_describe("setActiveExample", LocalizedLabel::native("Replaces the form design with a template. Existing answers stay with this form.", "Ersetzt den Formularentwurf durch eine Vorlage. Vorhandene Antworten bleiben in diesem Formular."))
            .action_describe("setSpecJson", LocalizedLabel::native("Imports the title and questions from a saved Forms JSON document. Existing answers stay with this form.", "Importiert Titel und Fragen aus einem gespeicherten Forms-JSON-Dokument. Vorhandene Antworten bleiben in diesem Formular."))
            .action_describe("openSharedLink", LocalizedLabel::native("Replaces the form design with the one a shared link carries. Existing answers stay with this form.", "Ersetzt den Formularentwurf durch den eines geteilten Links. Vorhandene Antworten bleiben in diesem Formular."))
            .action_describe("exportSnapshot", LocalizedLabel::native("Downloads a Forms document containing its design and saved answers.", "Lädt ein Forms-Dokument mit Entwurf und gespeicherten Antworten herunter."))
            .action_describe("submit", LocalizedLabel::native("Submits the answers currently entered in the form preview.", "Sendet die aktuell in der Formularvorschau eingegebenen Antworten ab."))
            .action_destructive("removeBlock")
            .action_destructive("discardResponse")
            .action_destructive("removeQuestionOption")
            .action_destructive("removeStep")
            .action_destructive("removeVectorField")
            .action_destructive("setActiveExample")
            .action_destructive("setSpecJson")
            .action_destructive("applyImport")
            .action_destructive("exportSnapshot")
            .action_destructive("exportResponses")
            .action_audience("setTryValue", semio_plugin::CapabilityAudience::Input)
            .action_audience(set_try_value::SET_TRY_VALUE_STEP_ACTION_ID, semio_plugin::CapabilityAudience::Input)
            .action_audience("setTryValues", semio_plugin::CapabilityAudience::Input)
            .action_audience("resetTry", semio_plugin::CapabilityAudience::Chrome)
            .action_audience("previousStep", semio_plugin::CapabilityAudience::Chrome)
            .action_audience("nextStep", semio_plugin::CapabilityAudience::Chrome)
            .action_interactive_job("setTryValues", InteractiveJobClassification::Migrated)
            .action_interactive_job("resetTry", InteractiveJobClassification::Migrated)
            .action_interactive_job("previousStep", InteractiveJobClassification::Migrated)
            .action_interactive_job("nextStep", InteractiveJobClassification::Migrated)
            .action_interactive_job("submit", InteractiveJobClassification::Migrated)
            .action_interactive_job("setContributions", InteractiveJobClassification::Migrated)
            .action_interactive_job("addStep", InteractiveJobClassification::Migrated)
            .action_interactive_job("patchStep", InteractiveJobClassification::Migrated)
            .action_interactive_job("removeStep", InteractiveJobClassification::Migrated)
            .action_interactive_job("moveStep", InteractiveJobClassification::Migrated)
            .action_interactive_job("updateForm", InteractiveJobClassification::Migrated)
            .action_interactive_job("addBlock", InteractiveJobClassification::Migrated)
            .action_interactive_job("removeBlock", InteractiveJobClassification::Migrated)
            .action_interactive_job("patchQuestions", InteractiveJobClassification::Migrated)
            .action_interactive_job("patchQuestionOptions", InteractiveJobClassification::Migrated)
            .action_interactive_job("addQuestionOption", InteractiveJobClassification::Migrated)
            .action_interactive_job("removeQuestionOption", InteractiveJobClassification::Migrated)
            .action_interactive_job("patchVectorField", InteractiveJobClassification::Migrated)
            .action_interactive_job("addVectorField", InteractiveJobClassification::Migrated)
            .action_interactive_job("removeVectorField", InteractiveJobClassification::Migrated)
            .action_interactive_job("moveBlock", InteractiveJobClassification::Migrated)
            .action_interactive_job("dropQuestionKind", InteractiveJobClassification::Migrated)
            .action_interactive_job("setSpecJson", InteractiveJobClassification::Migrated)
            .action_interactive_job("setActiveExample", InteractiveJobClassification::Migrated)
            .action_interactive_job("exportSnapshot", InteractiveJobClassification::Migrated)
            .action_interactive_job("exportResponses", InteractiveJobClassification::Migrated)
            .action_interactive_job("discardResponse", InteractiveJobClassification::Migrated)
            .action_interactive_job("exportTable", InteractiveJobClassification::Migrated)
            .action_interactive_job("importTableRequest", InteractiveJobClassification::Migrated)
            .action_interactive_job("openFill", InteractiveJobClassification::Migrated)
            .action_interactive_job("openThanksLink", InteractiveJobClassification::Migrated)
            .action_interactive_job("importTableFile", InteractiveJobClassification::Migrated)
            .command_args("addBlock", vec![
                ActionArgDef::select(
                    "kind",
                    LocalizedLabel::native("Kind", "Art"),
                    FORM_BUILTIN_KINDS.iter().map(|kind| ActionArgOption::new(*kind, kind_name(kind))).collect(),
                )
                .default_value(&"text"),
            ])
            .command_args("setActiveExample", vec![
                ActionArgDef::select("exampleId", LocalizedLabel::native("Template", "Vorlage"), vec![
                    ActionArgOption::new("", LocalizedLabel::native("Blank Form", "Leeres Formular")),
                    ActionArgOption::new("contact", LocalizedLabel::native("Contact us", "Kontakt")),
                    ActionArgOption::new("event-registration", LocalizedLabel::native("Event registration", "Anmeldung zur Veranstaltung")),
                    ActionArgOption::new("customer-feedback", LocalizedLabel::native("Customer feedback", "Kundenfeedback")),
                    ActionArgOption::new("job-application", LocalizedLabel::native("Job application", "Bewerbung")),
                    ActionArgOption::new("quiz", LocalizedLabel::native("Science quiz", "Wissensquiz")),
                    ActionArgOption::new("consent", LocalizedLabel::native("Consent form", "Einwilligungserklärung")),
                    ActionArgOption::new("custom-box", LocalizedLabel::native("Made-to-measure box", "Kiste nach Maß")),
                    ActionArgOption::new("workshop", LocalizedLabel::native("Design workshop registration", "Anmeldung zum Design-Workshop")),
                    ActionArgOption::new("demo", LocalizedLabel::native("Workshop registration example", "Beispiel Workshop-Anmeldung")),
                    ActionArgOption::new("demo@de", LocalizedLabel::native("Workshop registration example (German)", "Beispiel Workshop-Anmeldung (Deutsch)")),
                    ActionArgOption::new("column", LocalizedLabel::native("Made-to-order column (needs the building component extension)", "Stütze nach Maß (benötigt die Bauteil-Erweiterung)")),
                ]).default_value(&"contact"),
                ActionArgDef::text("language", LocalizedLabel::native("Language", "Sprache")).hidden(),
                ActionArgDef::toggle("replace", LocalizedLabel::native("Replace existing questions", "Vorhandene Fragen ersetzen")).hidden(),
            ])
            .command_args("setSpecJson", vec![ActionArgDef::text("json", LocalizedLabel::native("Spec JSON", "Spezifikations-JSON"))])
            .mutation("patchForm", LocalizedLabel::native("Change Form Setting", "Formulareinstellung ändern"))
            .action_describe("patchForm", LocalizedLabel::native("Changes the description, welcome screen, thank-you screen or one setting of the form.", "Ändert die Beschreibung, die Begrüßungsseite, die Dankesseite oder eine Einstellung des Formulars."))
            .action_interactive_job("patchForm", InteractiveJobClassification::Migrated)
            .mutation("renameBlock", LocalizedLabel::native("Rename Question", "Frage umbenennen"))
            .action_describe("renameBlock", LocalizedLabel::native("Changes the label of one question.", "Ändert die Bezeichnung einer Frage."))
            .action_interactive_job("renameBlock", InteractiveJobClassification::Migrated)
            .mutation("renameStep", LocalizedLabel::native("Rename Page", "Seite umbenennen"))
            .action_describe("renameStep", LocalizedLabel::native("Changes the title of one page.", "Ändert den Titel einer Seite."))
            .action_interactive_job("renameStep", InteractiveJobClassification::Migrated)
            .action_interactive_job("openSharedLink", InteractiveJobClassification::Migrated)
            .mutation_command("removeBlocks", LocalizedLabel::native("Remove Selection", "Auswahl entfernen"), "document")
            .action_describe("removeBlocks", LocalizedLabel::native("Removes the selected questions, or the selected page with its questions, in one undo step.", "Entfernt die ausgewählten Fragen oder die ausgewählte Seite samt Fragen in einem Schritt, den Rückgängig zurücknimmt."))
            .action_interactive_job("removeBlocks", InteractiveJobClassification::Migrated)
            .mutation("moveBlocks", LocalizedLabel::native("Move Selection", "Auswahl verschieben"))
            .action_describe("moveBlocks", LocalizedLabel::native("Moves the selected questions or page by one position, to another page or to a place.", "Verschiebt die ausgewählten Fragen oder Seiten um eine Stelle, auf eine andere Seite oder an einen Ort."))
            .action_interactive_job("moveBlocks", InteractiveJobClassification::Migrated)
            .mutation_command("duplicateBlocks", LocalizedLabel::native("Duplicate Selection", "Auswahl duplizieren"), "document")
            .action_describe("duplicateBlocks", LocalizedLabel::native("Copies the selected questions or page behind the originals in one undo step.", "Kopiert die ausgewählten Fragen oder die Seite hinter die Originale in einem Schritt."))
            .action_interactive_job("duplicateBlocks", InteractiveJobClassification::Migrated)
            .mutation_command("duplicateStep", LocalizedLabel::native("Duplicate Page", "Seite duplizieren"), "document")
            .action_describe("duplicateStep", LocalizedLabel::native("Copies one page with its questions behind it.", "Kopiert eine Seite samt Fragen dahinter."))
            .action_interactive_job("duplicateStep", InteractiveJobClassification::Migrated)
            .view_action("showRows", LocalizedLabel::native("Show Rows", "Zeilen anzeigen"))
            .action_audience("showRows", semio_plugin::CapabilityAudience::Chrome)
            .action_describe("showRows", LocalizedLabel::native("Loads the rows the Design window shows.", "Lädt die Zeilen, die das Entwurfsfenster zeigt."))
            .action_interactive_job("showRows", InteractiveJobClassification::Migrated)
            .view_action("selectRange", LocalizedLabel::native("Select Range", "Bereich auswählen"))
            .action_audience("selectRange", semio_plugin::CapabilityAudience::Chrome)
            .action_describe("selectRange", LocalizedLabel::native("Selects every question between two.", "Wählt alle Fragen zwischen zweien aus."))
            .action_interactive_job("selectRange", InteractiveJobClassification::Migrated)
            .view_action("selectAllBlocks", LocalizedLabel::native("Select All Questions", "Alle Fragen auswählen"))
            .action_audience("selectAllBlocks", semio_plugin::CapabilityAudience::Chrome)
            .action_describe("selectAllBlocks", LocalizedLabel::native("Selects every question of the form.", "Wählt alle Fragen des Formulars aus."))
            .action_interactive_job("selectAllBlocks", InteractiveJobClassification::Migrated)
            .view_action("searchOutline", LocalizedLabel::native("Search Pages and Questions", "Seiten und Fragen durchsuchen"))
            .action_audience("searchOutline", semio_plugin::CapabilityAudience::Chrome)
            .action_describe("searchOutline", LocalizedLabel::native("Filters the document tree.", "Filtert die Dokumentstruktur."))
            .action_interactive_job("searchOutline", InteractiveJobClassification::Migrated)
            .action_destructive("removeBlocks")
            .keybinding("delete,backspace", "removeBlocks")
            .keybinding("mod+d", "duplicateBlocks")
            .keybinding_with_args("alt+arrowup", "moveBlocks", move_direction("up"))
            .keybinding_with_args("alt+arrowdown", "moveBlocks", move_direction("down"))
            .keybinding("mod+z", "undo")
            .keybinding("mod+shift+z", "redo")
            .interaction(InteractionDefinition {
                id: FORMS_INTERACTION_FIELDS.into(),
                label: LocalizedLabel::native("Fields", "Felder"),
                granularities: vec![
                    GranularityDefinition { id: FORMS_INTERACTION_GRANULARITY_FIELD.into(), label: LocalizedLabel::native("Field", "Feld"), icon_id: "help-circle".into() },
                    GranularityDefinition { id: FORMS_INTERACTION_GRANULARITY_SECTION.into(), label: LocalizedLabel::native("Section", "Abschnitt"), icon_id: "list-tree".into() },
                ],
                hierarchy: HierarchyProvider::Topology,
                hover: HoverSpec { transitive: true, ..HoverSpec::default() },
                selection: SelectionSpec {
                    modes: vec![SelectionMode::Multiple, SelectionMode::Single],
                    methods: vec![SelectionMethod::Pick],
                    merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive, MergeMode::Range],
                    transitive: true,
                    broadcast: true,
                },
            })
            .window_kind_interactions(builder::FORMS_PLAY_WINDOW_BLUEPRINT, vec![InteractionRef::new(FORMS_INTERACTION_FIELDS)])
            .config(FormsPlayApp::config_spec())
            .io(forms_io())
            .build_definition()
}
//#endregion 🔖️Manifest
