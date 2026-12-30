//! 🗣️ Forms play app — the single `app_labels!` block plus the locale resolver every taxonomy node
//! reaches for. Deliberately ONE block for the whole app (never split per window/panel): the macro's
//! value is that every locale combination is compile-checked in one place.

//#region 🔖️Labels
semio_ui_locale::app_labels! {
    /// 🗣️ Complete UI label set for the forms app; one field per label makes every locale combination compile-checked.
    pub struct FormsLabels {
        copy_link: native_en "Copy Link", native_de "Link kopieren", reuse_en "Copy Link", reuse_de "Link kopieren";
        empty_outline: native_en "No pages yet. Add a page, or drag a question from the catalogue here.", native_de "Noch keine Seiten. Seite hinzufügen oder eine Frage aus dem Katalog hierher ziehen.", reuse_en "No pages yet. Add a page, or drag a question from the catalogue here.", reuse_de "Noch keine Seiten. Seite hinzufügen oder eine Frage aus dem Katalog hierher ziehen.";
        empty_page: native_en "No questions yet. Pick one in the catalogue.", native_de "Noch keine Fragen. Im Katalog eine auswählen.", reuse_en "No questions yet. Pick one in the catalogue.", reuse_de "Noch keine Fragen. Im Katalog eine auswählen.";
        search_outline: native_en "Search pages and questions", native_de "Seiten und Fragen durchsuchen", reuse_en "Search pages and questions", reuse_de "Seiten und Fragen durchsuchen";
        search_no_match: native_en "Nothing matches. Clear the search to see the whole form.", native_de "Nichts gefunden. Suche leeren, um das ganze Formular zu sehen.", reuse_en "Nothing matches. Clear the search to see the whole form.", reuse_de "Nichts gefunden. Suche leeren, um das ganze Formular zu sehen.";
        export_backup: native_en "Export Form File", native_de "Formulardatei exportieren", reuse_en "Export Form File", reuse_de "Formulardatei exportieren";
        export_backup_json: native_en "Export Form as JSON", native_de "Formular als JSON exportieren", reuse_en "Export Form as JSON", reuse_de "Formular als JSON exportieren";
        export_backup_zip: native_en "Export Form as ZIP", native_de "Formular als ZIP exportieren", reuse_en "Export Form as ZIP", reuse_de "Formular als ZIP exportieren";
        export_design: native_en "Export Design without Responses", native_de "Entwurf ohne Antworten exportieren", reuse_en "Export Design without Responses", reuse_de "Entwurf ohne Antworten exportieren";
        import_file: native_en "Import File…", native_de "Datei importieren…", reuse_en "Import File…", reuse_de "Datei importieren…";
        import_preview: native_en "Import Preview", native_de "Importvorschau", reuse_en "Import Preview", reuse_de "Importvorschau";
        import_apply: native_en "Apply Import", native_de "Import übernehmen", reuse_en "Apply Import", reuse_de "Import übernehmen";
        import_apply_again: native_en "Choose the File Again to Apply", native_de "Datei zum Übernehmen erneut auswählen", reuse_en "Choose the File Again to Apply", reuse_de "Datei zum Übernehmen erneut auswählen";
        import_cancel: native_en "Cancel Import", native_de "Import abbrechen", reuse_en "Cancel Import", reuse_de "Import abbrechen";
        import_row: native_en "Row", native_de "Zeile", reuse_en "Row", reuse_de "Zeile";
        import_column: native_en "Column", native_de "Spalte", reuse_en "Column", reuse_de "Spalte";
        import_nothing: native_en "The form already holds everything in this file.", native_de "Das Formular enthält bereits alles aus dieser Datei.", reuse_en "The form already holds everything in this file.", reuse_de "Das Formular enthält bereits alles aus dieser Datei.";
        import_title_changes: native_en "The form title changes", native_de "Der Formulartitel ändert sich", reuse_en "The form title changes", reuse_de "Der Formulartitel ändert sich";
        import_settings_change: native_en "Form settings change", native_de "Formulareinstellungen ändern sich", reuse_en "Form settings change", reuse_de "Formulareinstellungen ändern sich";
        import_pages_added: native_en "Pages added", native_de "Neue Seiten", reuse_en "Pages added", reuse_de "Neue Seiten";
        import_pages_removed: native_en "Pages removed", native_de "Entfernte Seiten", reuse_en "Pages removed", reuse_de "Entfernte Seiten";
        import_questions_added: native_en "Questions added", native_de "Neue Fragen", reuse_en "Questions added", reuse_de "Neue Fragen";
        import_questions_removed: native_en "Questions removed", native_de "Entfernte Fragen", reuse_en "Questions removed", reuse_de "Entfernte Fragen";
        import_questions_changed: native_en "Questions changed", native_de "Geänderte Fragen", reuse_en "Questions changed", reuse_de "Geänderte Fragen";
        import_responses_added: native_en "Responses added", native_de "Neue Antworten", reuse_en "Responses added", reuse_de "Neue Antworten";
        import_responses_present: native_en "Responses already present and kept", native_de "Bereits vorhandene Antworten bleiben", reuse_en "Responses already present and kept", reuse_de "Bereits vorhandene Antworten bleiben";
        import_error_size: native_en "The file is larger than 8 MiB.", native_de "Die Datei ist größer als 8 MiB.", reuse_en "The file is larger than 8 MiB.", reuse_de "Die Datei ist größer als 8 MiB.";
        import_error_format: native_en "Only .forms, .json, .zip and .csv files can be imported.", native_de "Nur .forms-, .json-, .zip- und .csv-Dateien können importiert werden.", reuse_en "Only .forms, .json, .zip and .csv files can be imported.", reuse_de "Nur .forms-, .json-, .zip- und .csv-Dateien können importiert werden.";
        import_error_archive: native_en "The archive holds no readable Forms document.", native_de "Das Archiv enthält kein lesbares Forms-Dokument.", reuse_en "The archive holds no readable Forms document.", reuse_de "Das Archiv enthält kein lesbares Forms-Dokument.";
        import_error_field: native_en "A value in the document is invalid.", native_de "Ein Wert im Dokument ist ungültig.", reuse_en "A value in the document is invalid.", reuse_de "Ein Wert im Dokument ist ungültig.";
        import_error_syntax: native_en "The file cannot be read at this place.", native_de "Die Datei kann an dieser Stelle nicht gelesen werden.", reuse_en "The file cannot be read at this place.", reuse_de "Die Datei kann an dieser Stelle nicht gelesen werden.";
        import_error_encoding: native_en "The file is not UTF-8 text.", native_de "Die Datei ist kein UTF-8-Text.", reuse_en "The file is not UTF-8 text.", reuse_de "Die Datei ist kein UTF-8-Text.";
        import_error_envelope: native_en "This is not a Forms document.", native_de "Das ist kein Forms-Dokument.", reuse_en "This is not a Forms document.", reuse_de "Das ist kein Forms-Dokument.";
        import_error_table: native_en "The question table is incomplete or has an invalid cell.", native_de "Die Fragentabelle ist unvollständig oder hat eine ungültige Zelle.", reuse_en "The question table is incomplete or has an invalid cell.", reuse_de "Die Fragentabelle ist unvollständig oder hat eine ungültige Zelle.";
        theme_section: native_en "Appearance", native_de "Erscheinungsbild", reuse_en "Appearance", reuse_de "Erscheinungsbild";
        theme_default: native_en "App Default", native_de "Wie die App", reuse_en "App Default", reuse_de "Wie die App";
        theme_accent: native_en "Accent Colour", native_de "Akzentfarbe", reuse_en "Accent Colour", reuse_de "Akzentfarbe";
        theme_accent_adjusted: native_en "The colour is shown darker or lighter so it stays readable.", native_de "Die Farbe wird dunkler oder heller angezeigt, damit sie lesbar bleibt.", reuse_en "The colour is shown darker or lighter so it stays readable.", reuse_de "Die Farbe wird dunkler oder heller angezeigt, damit sie lesbar bleibt.";
        theme_scheme: native_en "Light or Dark", native_de "Hell oder dunkel", reuse_en "Light or Dark", reuse_de "Hell oder dunkel";
        theme_scheme_light: native_en "Light", native_de "Hell", reuse_en "Light", reuse_de "Hell";
        theme_scheme_dark: native_en "Dark", native_de "Dunkel", reuse_en "Dark", reuse_de "Dunkel";
        theme_scheme_auto: native_en "Automatic", native_de "Automatisch", reuse_en "Automatic", reuse_de "Automatisch";
        theme_font: native_en "Font", native_de "Schrift", reuse_en "Font", reuse_de "Schrift";
        theme_corners: native_en "Corners", native_de "Ecken", reuse_en "Corners", reuse_de "Ecken";
        theme_corners_square: native_en "Square", native_de "Eckig", reuse_en "Square", reuse_de "Eckig";
        theme_corners_rounded: native_en "Rounded", native_de "Abgerundet", reuse_en "Rounded", reuse_de "Abgerundet";
        theme_corners_round: native_en "Very Round", native_de "Stark gerundet", reuse_en "Very Round", reuse_de "Stark gerundet";
        theme_logo: native_en "Logo", native_de "Logo", reuse_en "Logo", reuse_de "Logo";
        theme_cover: native_en "Cover Picture", native_de "Titelbild", reuse_en "Cover Picture", reuse_de "Titelbild";
        theme_picture_alt: native_en "Picture Description", native_de "Bildbeschreibung", reuse_en "Picture Description", reuse_de "Bildbeschreibung";
        theme_picture_limit: native_en "PNG, JPEG, WebP or GIF up to 12 KB. A form with large pictures may be too long for a link.", native_de "PNG, JPEG, WebP oder GIF bis 12 KB. Ein Formular mit großen Bildern kann für einen Link zu lang sein.", reuse_en "PNG, JPEG, WebP or GIF up to 12 KB. A form with large pictures may be too long for a link.", reuse_de "PNG, JPEG, WebP oder GIF bis 12 KB. Ein Formular mit großen Bildern kann für einen Link zu lang sein.";
        extension_unavailable: native_en "Extension unavailable", native_de "Erweiterung nicht verfügbar", reuse_en "Extension unavailable", reuse_de "Erweiterung nicht verfügbar";
        title: native_en "Title", native_de "Titel", reuse_en "Title", reuse_de "Titel";
        steps: native_en "Steps", native_de "Schritte", reuse_en "Steps", reuse_de "Schritte";
        questions: native_en "Questions", native_de "Fragen", reuse_en "Questions", reuse_de "Fragen";
        options: native_en "Choices", native_de "Auswahlmöglichkeiten", reuse_en "Choices", reuse_de "Auswahlmöglichkeiten";
        parameters: native_en "Parameters", native_de "Parameter", reuse_en "Parameters", reuse_de "Parameter";
        unset: native_en "No default", native_de "Kein Standardwert", reuse_en "No default", reuse_de "Kein Standardwert";
        label: native_en "Label", native_de "Bezeichnung", reuse_en "Label", reuse_de "Bezeichnung";
        unsupported_kind: native_en "Unsupported kind", native_de "Nicht unterstützte Art", reuse_en "Unsupported kind", reuse_de "Nicht unterstützte Art";
        kind: native_en "Kind", native_de "Art", reuse_en "Kind", reuse_de "Art";
        visibility: native_en "Show When", native_de "Anzeigen wenn", reuse_en "Show When", reuse_de "Anzeigen wenn";
        rule: native_en "Rule", native_de "Regel", reuse_en "Rule", reuse_de "Regel";
        rule_constant: native_en "Fixed Value", native_de "Fester Wert", reuse_en "Fixed Value", reuse_de "Fester Wert";
        rule_answer: native_en "Answer", native_de "Antwort", reuse_en "Answer", reuse_de "Antwort";
        rule_equals: native_en "Equals", native_de "Ist gleich", reuse_en "Equals", reuse_de "Ist gleich";
        rule_answered: native_en "Has a Value", native_de "Hat einen Wert", reuse_en "Has a Value", reuse_de "Hat einen Wert";
        rule_all: native_en "All Rules Match", native_de "Alle Regeln treffen zu", reuse_en "All Rules Match", reuse_de "Alle Regeln treffen zu";
        rule_any: native_en "Any Rule Matches", native_de "Eine Regel trifft zu", reuse_en "Any Rule Matches", reuse_de "Eine Regel trifft zu";
        rule_always: native_en "Always", native_de "Immer", reuse_en "Always", reuse_de "Immer";
        rule_empty: native_en "Empty", native_de "Leer", reuse_en "Empty", reuse_de "Leer";
        choose_question: native_en "Choose a Question", native_de "Frage auswählen", reuse_en "Choose a Question", reuse_de "Frage auswählen";
        add_rule: native_en "Add Rule", native_de "Regel hinzufügen", reuse_en "Add Rule", reuse_de "Regel hinzufügen";
        value: native_en "Value", native_de "Wert", reuse_en "Value", reuse_de "Wert";
        id: native_en "Id", native_de "Id", reuse_en "Id", reuse_de "Id";
        required: native_en "Required", native_de "Erforderlich", reuse_en "Required", reuse_de "Erforderlich";
        description: native_en "Description", native_de "Beschreibung", reuse_en "Description", reuse_de "Beschreibung";
        placeholder: native_en "Placeholder", native_de "Platzhalter", reuse_en "Placeholder", reuse_de "Platzhalter";
        default: native_en "Default", native_de "Standard", reuse_en "Default", reuse_de "Standard";
        min: native_en "Min", native_de "Min", reuse_en "Min", reuse_de "Min";
        max: native_en "Max", native_de "Max", reuse_en "Max", reuse_de "Max";
        step_field: native_en "Step", native_de "Schrittweite", reuse_en "Step", reuse_de "Schrittweite";
        unit: native_en "Unit", native_de "Einheit", reuse_en "Unit", reuse_de "Einheit";
        schema: native_en "Schema", native_de "Schema", reuse_en "Schema", reuse_de "Schema";
        text: native_en "Text", native_de "Text", reuse_en "Text", reuse_de "Text";
        src: native_en "Src", native_de "Quelle", reuse_en "Src", reuse_de "Quelle";
        accept: native_en "Accept", native_de "Akzeptierte Dateien", reuse_en "Accept", reuse_de "Akzeptierte Dateien";
        yes: native_en "Yes", native_de "Ja", reuse_en "Yes", reuse_de "Ja";
        no: native_en "No", native_de "Nein", reuse_en "No", reuse_de "Nein";
        option: native_en "Option", native_de "Option", reuse_en "Option", reuse_de "Option";
        remove: native_en "Remove", native_de "Entfernen", reuse_en "Remove", reuse_de "Entfernen";
        add_option: native_en "Add Option", native_de "Option hinzufügen", reuse_en "Add Option", reuse_de "Option hinzufügen";
        remove_option: native_en "Remove Option", native_de "Option entfernen", reuse_en "Remove Option", reuse_de "Option entfernen";
        add_vector_field: native_en "Add Vector Field", native_de "Vektorfeld hinzufügen", reuse_en "Add Vector Field", reuse_de "Vektorfeld hinzufügen";
        vector_field_label_suffix: native_en "label", native_de "Bezeichnung", reuse_en "label", reuse_de "Bezeichnung";
        vector_field_value_suffix: native_en "value", native_de "Wert", reuse_en "value", reuse_de "Wert";
        add_step: native_en "Add Step", native_de "Schritt hinzufügen", reuse_en "Add Step", reuse_de "Schritt hinzufügen";
        add_text_question: native_en "Add Text Question", native_de "Textfrage hinzufügen", reuse_en "Add Text Question", reuse_de "Textfrage hinzufügen";
        question: native_en "Question", native_de "Frage", reuse_en "Question", reuse_de "Frage";
        selected: native_en "selected", native_de "ausgewählt", reuse_en "selected", reuse_de "ausgewählt";
        no_steps_in_form: native_en "No steps in this form.", native_de "Keine Schritte in diesem Formular.", reuse_en "No steps in this form.", reuse_de "Keine Schritte in diesem Formular.";
        form_fallback_title: native_en "Form", native_de "Formular", reuse_en "Form", reuse_de "Formular";
        step_progress: native_en "Step", native_de "Schritt", reuse_en "Step", reuse_de "Schritt";
        back: native_en "Back", native_de "Zurück", reuse_en "Back", reuse_de "Zurück";
        next: native_en "Next", native_de "Weiter", reuse_en "Next", reuse_de "Weiter";
        error_required: native_en "An answer is required.", native_de "Eine Antwort ist erforderlich.", reuse_en "An answer is required.", reuse_de "Eine Antwort ist erforderlich.";
        error_type: native_en "Enter a value of the expected type.", native_de "Geben Sie einen Wert des erwarteten Typs ein.", reuse_en "Enter a value of the expected type.", reuse_de "Geben Sie einen Wert des erwarteten Typs ein.";
        error_range: native_en "Enter a value within the allowed range.", native_de "Geben Sie einen Wert im erlaubten Bereich ein.", reuse_en "Enter a value within the allowed range.", reuse_de "Geben Sie einen Wert im erlaubten Bereich ein.";
        error_step: native_en "Use the configured increment.", native_de "Verwenden Sie die festgelegte Schrittweite.", reuse_en "Use the configured increment.", reuse_de "Verwenden Sie die festgelegte Schrittweite.";
        error_option: native_en "Choose from the available options.", native_de "Wählen Sie aus den verfügbaren Optionen.", reuse_en "Choose from the available options.", reuse_de "Wählen Sie aus den verfügbaren Optionen.";
        error_date: native_en "Enter a valid date.", native_de "Geben Sie ein gültiges Datum ein.", reuse_en "Enter a valid date.", reuse_de "Geben Sie ein gültiges Datum ein.";
        error_color: native_en "Enter a color as #RRGGBB.", native_de "Geben Sie eine Farbe als #RRGGBB ein.", reuse_en "Enter a color as #RRGGBB.", reuse_de "Geben Sie eine Farbe als #RRGGBB ein.";
        error_vector: native_en "Enter a number for every vector component.", native_de "Geben Sie für jede Vektorkomponente eine Zahl ein.", reuse_en "Enter a number for every vector component.", reuse_de "Geben Sie für jede Vektorkomponente eine Zahl ein.";
        submitted: native_en "Your response was saved.", native_de "Ihre Antwort wurde gespeichert.", reuse_en "Your response was saved.", reuse_de "Ihre Antwort wurde gespeichert.";
        responses: native_en "Responses", native_de "Antworten", reuse_en "Responses", reuse_de "Antworten";
        answers: native_en "Answers", native_de "Feldantworten", reuse_en "Answers", reuse_de "Feldantworten";
        no_responses: native_en "No responses yet. Fill out the form to save a response.", native_de "Noch keine Antworten. Füllen Sie das Formular aus, um eine Antwort zu speichern.", reuse_en "No responses yet. Fill out the form to save a response.", reuse_de "Noch keine Antworten. Füllen Sie das Formular aus, um eine Antwort zu speichern.";
        answer_date_order: native_en "ymd", native_de "dmy", reuse_en "ymd", reuse_de "dmy";
        summary_title: native_en "Summary", native_de "Zusammenfassung", reuse_en "Summary", reuse_de "Zusammenfassung";
        summary_answered: native_en "Answered", native_de "Beantwortet", reuse_en "Answered", reuse_de "Beantwortet";
        summary_average: native_en "Average", native_de "Durchschnitt", reuse_en "Average", reuse_de "Durchschnitt";
        summary_median: native_en "Median", native_de "Median", reuse_en "Median", reuse_de "Median";
        summary_range: native_en "Range", native_de "Spanne", reuse_en "Range", reuse_de "Spanne";
        summary_latest_only: native_en "Statistics cover the latest responses only", native_de "Die Statistik umfasst nur die neuesten Antworten", reuse_en "Statistics cover the latest responses only", reuse_de "Die Statistik umfasst nur die neuesten Antworten";
        unanswered: native_en "Not answered", native_de "Nicht beantwortet", reuse_en "Not answered", reuse_de "Nicht beantwortet";
        submitted_at: native_en "Submitted", native_de "Abgesendet", reuse_en "Submitted", reuse_de "Abgesendet";
        discard_response: native_en "Discard Response (can be undone)", native_de "Antwort verwerfen (rückgängig machbar)", reuse_en "Discard Response (can be undone)", reuse_de "Antwort verwerfen (rückgängig machbar)";
        search_responses: native_en "Search responses", native_de "Antworten durchsuchen", reuse_en "Search responses", reuse_de "Antworten durchsuchen";
        sort_responses: native_en "Sort", native_de "Sortierung", reuse_en "Sort", reuse_de "Sortierung";
        sort_submitted: native_en "Submission Time", native_de "Eingangszeit", reuse_en "Submission Time", reuse_de "Eingangszeit";
        newest_first: native_en "Newest or highest first", native_de "Neueste oder höchste zuerst", reuse_en "Newest or highest first", reuse_de "Neueste oder höchste zuerst";
        oldest_first: native_en "Oldest or lowest first", native_de "Älteste oder niedrigste zuerst", reuse_en "Oldest or lowest first", reuse_de "Älteste oder niedrigste zuerst";
        export_json: native_en "Export Responses as JSON", native_de "Antworten als JSON exportieren", reuse_en "Export Responses as JSON", reuse_de "Antworten als JSON exportieren";
        export_csv: native_en "Export Responses as CSV", native_de "Antworten als CSV exportieren", reuse_en "Export Responses as CSV", reuse_de "Antworten als CSV exportieren";
        export_questions_table: native_en "Export Questions as CSV", native_de "Fragen als CSV exportieren", reuse_en "Export Questions as CSV", reuse_de "Fragen als CSV exportieren";
        export_responses_table: native_en "Export Responses Table as CSV", native_de "Antworttabelle als CSV exportieren", reuse_en "Export Responses Table as CSV", reuse_de "Antworttabelle als CSV exportieren";
        export_spreadsheet: native_en "Export Spreadsheet (XLSX)", native_de "Tabellenkalkulation exportieren (XLSX)", reuse_en "Export Spreadsheet (XLSX)", reuse_de "Tabellenkalkulation exportieren (XLSX)";
        import_table: native_en "Import Table or Form…", native_de "Tabelle oder Formular importieren…", reuse_en "Import Table or Form…", reuse_de "Tabelle oder Formular importieren…";
        respond_again: native_en "Start a New Response", native_de "Neue Antwort beginnen", reuse_en "Start a New Response", reuse_de "Neue Antwort beginnen";
        submit: native_en "Submit", native_de "Absenden", reuse_en "Submit", reuse_de "Absenden";
        example_id: native_en "Fixture Slug", native_de "Fixture-Slug", reuse_en "Fixture Slug", reuse_de "Fixture-Slug";
        no_steps_tree_item: native_en "(no steps)", native_de "(keine Schritte)", reuse_en "(no steps)", reuse_de "(keine Schritte)";
        actions: native_en "Actions", native_de "Aktionen", reuse_en "Actions", reuse_de "Aktionen";
        kind_text: native_en "Text", native_de "Text", reuse_en "Text", reuse_de "Text";
        kind_long_text: native_en "Long Text", native_de "Langtext", reuse_en "Long Text", reuse_de "Langtext";
        kind_number: native_en "Number", native_de "Zahl", reuse_en "Number", reuse_de "Zahl";
        kind_slider: native_en "Slider", native_de "Schieberegler", reuse_en "Slider", reuse_de "Schieberegler";
        kind_boolean: native_en "Yes or No", native_de "Ja oder Nein", reuse_en "Yes or No", reuse_de "Ja oder Nein";
        kind_single: native_en "Single Select", native_de "Einzelauswahl", reuse_en "Single Select", reuse_de "Einzelauswahl";
        kind_multi: native_en "Multi Select", native_de "Mehrfachauswahl", reuse_en "Multi Select", reuse_de "Mehrfachauswahl";
        kind_date: native_en "Date", native_de "Datum", reuse_en "Date", reuse_de "Datum";
        kind_color: native_en "Color", native_de "Farbe", reuse_en "Color", reuse_de "Farbe";
        kind_image: native_en "Image", native_de "Bild", reuse_en "Image", reuse_de "Bild";
        kind_file: native_en "File", native_de "Datei", reuse_en "File", reuse_de "Datei";
        kind_vector: native_en "Vector", native_de "Vektor", reuse_en "Vector", reuse_de "Vektor";
        kind_note: native_en "Note", native_de "Notiz", reuse_en "Note", reuse_de "Notiz";
        kind_email: native_en "Email", native_de "E-Mail", reuse_en "Email", reuse_de "E-Mail";
        kind_url: native_en "Web Address", native_de "Webadresse", reuse_en "Web Address", reuse_de "Webadresse";
        kind_phone: native_en "Phone", native_de "Telefon", reuse_en "Phone", reuse_de "Telefon";
        kind_time: native_en "Time", native_de "Uhrzeit", reuse_en "Time", reuse_de "Uhrzeit";
        kind_date_time: native_en "Date and Time", native_de "Datum und Uhrzeit", reuse_en "Date and Time", reuse_de "Datum und Uhrzeit";
        kind_rating: native_en "Rating", native_de "Bewertung", reuse_en "Rating", reuse_de "Bewertung";
        kind_scale: native_en "Scale", native_de "Skala", reuse_en "Scale", reuse_de "Skala";
        kind_ranking: native_en "Ranking", native_de "Rangfolge", reuse_en "Ranking", reuse_de "Rangfolge";
        kind_matrix: native_en "Matrix", native_de "Matrix", reuse_en "Matrix", reuse_de "Matrix";
        kind_signature: native_en "Signature", native_de "Unterschrift", reuse_en "Signature", reuse_de "Unterschrift";
        templates: native_en "Templates", native_de "Vorlagen", reuse_en "Templates", reuse_de "Vorlagen";
        template_pages: native_en "pages", native_de "Seiten", reuse_en "pages", reuse_de "Seiten";
        use_template: native_en "Use Template", native_de "Vorlage verwenden", reuse_en "Use Template", reuse_de "Vorlage verwenden";
        replace_with_template: native_en "Replace with Template", native_de "Durch Vorlage ersetzen", reuse_en "Replace with Template", reuse_de "Durch Vorlage ersetzen";
        insert_answers: native_en "Insert Earlier Answers", native_de "Frühere Antworten einfügen", reuse_en "Insert Earlier Answers", reuse_de "Frühere Antworten einfügen";
        insert_answers_hint: native_en "Type one of these names in a title, description or text to show that answer there.", native_de "Schreiben Sie einen dieser Namen in einen Titel, eine Beschreibung oder einen Text, um die Antwort dort anzuzeigen.", reuse_en "Type one of these names in a title, description or text to show that answer there.", reuse_de "Schreiben Sie einen dieser Namen in einen Titel, eine Beschreibung oder einen Text, um die Antwort dort anzuzeigen.";
        kind_calculated: native_en "Calculated", native_de "Berechnet", reuse_en "Calculated", reuse_de "Berechnet";
        formula: native_en "Formula", native_de "Formel", reuse_en "Formula", reuse_de "Formel";
        points: native_en "Points", native_de "Punkte", reuse_en "Points", reuse_de "Punkte";
        correct_answer: native_en "Correct Answer", native_de "Richtige Antwort", reuse_en "Correct Answer", reuse_de "Richtige Antwort";
        no_correct_answer: native_en "No Correct Answer", native_de "Keine richtige Antwort", reuse_en "No Correct Answer", reuse_de "Keine richtige Antwort";
        result_ranges: native_en "Result Texts by Score (one per line, such as 0-3: Try again)", native_de "Ergebnistexte nach Punktzahl (je Zeile, z. B. 0-3: Noch einmal versuchen)", reuse_en "Result Texts by Score (one per line, such as 0-3: Try again)", reuse_de "Ergebnistexte nach Punktzahl (je Zeile, z. B. 0-3: Noch einmal versuchen)";
        score: native_en "Score", native_de "Punktzahl", reuse_en "Score", reuse_de "Punktzahl";
        show_answers: native_en "Show correct answers after submitting", native_de "Richtige Antworten nach dem Absenden zeigen", reuse_en "Show correct answers after submitting", reuse_de "Richtige Antworten nach dem Absenden zeigen";
        reference_issues: native_en "References to Check", native_de "Verweise prüfen", reuse_en "References to Check", reuse_de "Verweise prüfen";
        reference_missing: native_en "deleted or unknown question; it contributes nothing", native_de "gelöschte oder unbekannte Frage; sie trägt nichts bei", reuse_en "deleted or unknown question; it contributes nothing", reuse_de "gelöschte oder unbekannte Frage; sie trägt nichts bei";
        reference_later: native_en "question comes later; it contributes nothing", native_de "Frage kommt erst später; sie trägt nichts bei", reuse_en "question comes later; it contributes nothing", reuse_de "Frage kommt erst später; sie trägt nichts bei";
        reference_hidden: native_en "question can be hidden; then it contributes nothing", native_de "Frage kann ausgeblendet sein; dann trägt sie nichts bei", reuse_en "question can be hidden; then it contributes nothing", reuse_de "Frage kann ausgeblendet sein; dann trägt sie nichts bei";
        reference_formula: native_en "Formula", native_de "Formel", reuse_en "Formula", reuse_de "Formel";
        reference_text: native_en "Inserted answer", native_de "Eingefügte Antwort", reuse_en "Inserted answer", reuse_de "Eingefügte Antwort";
        reference_condition: native_en "Rule", native_de "Regel", reuse_en "Rule", reuse_de "Regel";
        window_blueprint: native_en "Design", native_de "Entwurf", reuse_en "Design", reuse_de "Entwurf";
        window_try: native_en "Fill Form", native_de "Formular ausfüllen", reuse_en "Fill Form", reuse_de "Formular ausfüllen";
        extension_problems: native_en "Extension Problems", native_de "Erweiterungsprobleme", reuse_en "Extension Problems", reuse_de "Erweiterungsprobleme";
        extension_invalid: native_en "Unreadable question kind, not offered", native_de "Nicht lesbare Fragenart, wird nicht angeboten", reuse_en "Unreadable question kind, not offered", reuse_de "Nicht lesbare Fragenart, wird nicht angeboten";
        extension_reserved: native_en "Ignored, the kind is built in", native_de "Ignoriert, die Art ist eingebaut", reuse_en "Ignored, the kind is built in", reuse_de "Ignoriert, die Art ist eingebaut";
        extension_duplicate: native_en "Ignored, already provided by", native_de "Ignoriert, bereits bereitgestellt von", reuse_en "Ignored, already provided by", reuse_de "Ignoriert, bereits bereitgestellt von";
        rule_group_all: native_en "All of these apply", native_de "Alle diese Regeln gelten", reuse_en "All of these apply", reuse_de "Alle diese Regeln gelten";
        rule_group_any: native_en "Any of these applies", native_de "Eine dieser Regeln gilt", reuse_en "Any of these applies", reuse_de "Eine dieser Regeln gilt";
        rule_match: native_en "Match", native_de "Verknüpfung", reuse_en "Match", reuse_de "Verknüpfung";
        rule_operator: native_en "Comparison", native_de "Vergleich", reuse_en "Comparison", reuse_de "Vergleich";
        add_condition: native_en "Add Condition", native_de "Bedingung hinzufügen", reuse_en "Add Condition", reuse_de "Bedingung hinzufügen";
        add_condition_group: native_en "Add Group", native_de "Gruppe hinzufügen", reuse_en "Add Group", reuse_de "Gruppe hinzufügen";
        remove_condition: native_en "Remove Rule", native_de "Regel entfernen", reuse_en "Remove Rule", reuse_de "Regel entfernen";
        remove_condition_group: native_en "Remove Group", native_de "Gruppe entfernen", reuse_en "Remove Group", reuse_de "Gruppe entfernen";
        always_show: native_en "Always Show", native_de "Immer anzeigen", reuse_en "Always Show", reuse_de "Immer anzeigen";
        repair_rule: native_en "Repair Rule", native_de "Regel reparieren", reuse_en "Repair Rule", reuse_de "Regel reparieren";
        rule_problem: native_en "Problem", native_de "Problem", reuse_en "Problem", reuse_de "Problem";
        rule_missing_question: native_en "The question this rule reads was deleted.", native_de "Die Frage dieser Regel wurde gelöscht.", reuse_en "The question this rule reads was deleted.", reuse_de "Die Frage dieser Regel wurde gelöscht.";
        rule_later_question: native_en "The question this rule reads does not come before this one.", native_de "Die Frage dieser Regel steht nicht davor.", reuse_en "The question this rule reads does not come before this one.", reuse_de "Die Frage dieser Regel steht nicht davor.";
        rule_operator_mismatch: native_en "The question changed, so this comparison no longer fits.", native_de "Die Frage wurde geändert, dieser Vergleich passt nicht mehr.", reuse_en "The question changed, so this comparison no longer fits.", reuse_de "Die Frage wurde geändert, dieser Vergleich passt nicht mehr.";
        rule_value_mismatch: native_en "The compared value does not fit the question.", native_de "Der Vergleichswert passt nicht zur Frage.", reuse_en "The compared value does not fit the question.", reuse_de "Der Vergleichswert passt nicht zur Frage.";
        rule_missing_option: native_en "The compared choice was removed.", native_de "Die verglichene Auswahlmöglichkeit wurde entfernt.", reuse_en "The compared choice was removed.", reuse_de "Die verglichene Auswahlmöglichkeit wurde entfernt.";
        rule_unsupported: native_en "This rule cannot be edited here.", native_de "Diese Regel kann hier nicht bearbeitet werden.", reuse_en "This rule cannot be edited here.", reuse_de "Diese Regel kann hier nicht bearbeitet werden.";
        no_earlier_question: native_en "A rule needs a question that comes earlier. There is none yet.", native_de "Eine Regel braucht eine frühere Frage. Noch gibt es keine.", reuse_en "A rule needs a question that comes earlier. There is none yet.", reuse_de "Eine Regel braucht eine frühere Frage. Noch gibt es keine.";
        removed_choice: native_en "Removed choice", native_de "Entfernte Auswahlmöglichkeit", reuse_en "Removed choice", reuse_de "Entfernte Auswahlmöglichkeit";
        unavailable_question: native_en "Unavailable question", native_de "Nicht verfügbare Frage", reuse_en "Unavailable question", reuse_de "Nicht verfügbare Frage";
        view_summary: native_en "Summary", native_de "Übersicht", reuse_en "Summary", reuse_de "Übersicht";
        view_table: native_en "Table", native_de "Tabelle", reuse_en "Table", reuse_de "Tabelle";
        view_single: native_en "Single Response", native_de "Einzelne Antwort", reuse_en "Single Response", reuse_de "Einzelne Antwort";
        sort_by: native_en "Sort by", native_de "Sortieren nach", reuse_en "Sort by", reuse_de "Sortieren nach";
        response: native_en "Response", native_de "Antwort", reuse_en "Response", reuse_de "Antwort";
        previous_response: native_en "Previous Response", native_de "Vorherige Antwort", reuse_en "Previous Response", reuse_de "Vorherige Antwort";
        next_response: native_en "Next Response", native_de "Nächste Antwort", reuse_en "Next Response", reuse_de "Nächste Antwort";
        previous_columns: native_en "Previous Questions", native_de "Vorherige Fragen", reuse_en "Previous Questions", reuse_de "Vorherige Fragen";
        next_columns: native_en "Next Questions", native_de "Nächste Fragen", reuse_en "Next Questions", reuse_de "Nächste Fragen";
        previous_sort_choices: native_en "Earlier Sort Questions", native_de "Frühere Sortierfragen", reuse_en "Earlier Sort Questions", reuse_de "Frühere Sortierfragen";
        next_sort_choices: native_en "Later Sort Questions", native_de "Weitere Sortierfragen", reuse_en "Later Sort Questions", reuse_de "Weitere Sortierfragen";
        answered: native_en "Answered", native_de "Beantwortet", reuse_en "Answered", reuse_de "Beantwortet";
        average: native_en "Average", native_de "Mittelwert", reuse_en "Average", reuse_de "Mittelwert";
        median: native_en "Median", native_de "Median", reuse_en "Median", reuse_de "Median";
        range: native_en "Range", native_de "Spannweite", reuse_en "Range", reuse_de "Spannweite";
        signature: native_en "Signed", native_de "Unterschrieben", reuse_en "Signed", reuse_de "Unterschrieben";
        export_xlsx: native_en "Export Responses as XLSX", native_de "Antworten als XLSX exportieren", reuse_en "Export Responses as XLSX", reuse_de "Antworten als XLSX exportieren";
        statistics_pending: native_en "Statistics are not computed yet", native_de "Die Auswertung ist noch nicht berechnet", reuse_en "Statistics are not computed yet", reuse_de "Die Auswertung ist noch nicht berechnet";
        calculate_statistics: native_en "Calculate Statistics", native_de "Auswertung berechnen", reuse_en "Calculate Statistics", reuse_de "Auswertung berechnen";
        no_matches: native_en "No response matches the search.", native_de "Keine Antwort passt zur Suche.", reuse_en "No response matches the search.", reuse_de "Keine Antwort passt zur Suche.";
        import_error_csv_header: native_en "The table needs a column named label.", native_de "Die Tabelle braucht eine Spalte mit dem Namen label.", reuse_en "The table needs a column named label.", reuse_de "Die Tabelle braucht eine Spalte mit dem Namen label.";
        import_error_csv_empty: native_en "The table holds no questions.", native_de "Die Tabelle enthält keine Fragen.", reuse_en "The table holds no questions.", reuse_de "Die Tabelle enthält keine Fragen.";
        import_error_csv_label: native_en "A question needs a label.", native_de "Eine Frage braucht eine Bezeichnung.", reuse_en "A question needs a label.", reuse_de "Eine Frage braucht eine Bezeichnung.";
        import_error_csv_kind: native_en "Unknown question kind.", native_de "Unbekannte Fragenart.", reuse_en "Unknown question kind.", reuse_de "Unbekannte Fragenart.";
        import_error_csv_required: native_en "Required must be yes or no.", native_de "Pflichtfeld muss ja oder nein sein.", reuse_en "Required must be yes or no.", reuse_de "Pflichtfeld muss ja oder nein sein.";
        import_error_csv_options: native_en "The choices are missing or repeated.", native_de "Die Auswahlmöglichkeiten fehlen oder wiederholen sich.", reuse_en "The choices are missing or repeated.", reuse_de "Die Auswahlmöglichkeiten fehlen oder wiederholen sich.";
        import_error_csv_rows: native_en "The matrix rows are missing or repeated.", native_de "Die Matrixzeilen fehlen oder wiederholen sich.", reuse_en "The matrix rows are missing or repeated.", reuse_de "Die Matrixzeilen fehlen oder wiederholen sich.";
        import_error_csv_id: native_en "The question id is repeated.", native_de "Die Fragen-Id wiederholt sich.", reuse_en "The question id is repeated.", reuse_de "Die Fragen-Id wiederholt sich.";
        form_description: native_en "Description of the form", native_de "Beschreibung des Formulars", reuse_en "Description of the form", reuse_de "Beschreibung des Formulars";
        welcome_screen: native_en "Welcome Screen", native_de "Begrüßungsseite", reuse_en "Welcome Screen", reuse_de "Begrüßungsseite";
        welcome_title: native_en "Welcome title", native_de "Titel der Begrüßung", reuse_en "Welcome title", reuse_de "Titel der Begrüßung";
        welcome_text: native_en "Welcome text", native_de "Text der Begrüßung", reuse_en "Welcome text", reuse_de "Text der Begrüßung";
        welcome_button: native_en "Start button", native_de "Startschaltfläche", reuse_en "Start button", reuse_de "Startschaltfläche";
        thanks_screen: native_en "Thank-you Screen", native_de "Dankesseite", reuse_en "Thank-you Screen", reuse_de "Dankesseite";
        thanks_title: native_en "Thank-you title", native_de "Titel des Danks", reuse_en "Thank-you title", reuse_de "Titel des Danks";
        thanks_text: native_en "Thank-you text", native_de "Text des Danks", reuse_en "Thank-you text", reuse_de "Text des Danks";
        form_settings: native_en "Settings", native_de "Einstellungen", reuse_en "Settings", reuse_de "Einstellungen";
        submit_label: native_en "Submit button", native_de "Schaltfläche zum Absenden", reuse_en "Submit button", reuse_de "Schaltfläche zum Absenden";
        show_progress: native_en "Show progress", native_de "Fortschritt anzeigen", reuse_en "Show progress", reuse_de "Fortschritt anzeigen";
        review_step: native_en "Review before submitting", native_de "Vor dem Absenden prüfen", reuse_en "Review before submitting", reuse_de "Vor dem Absenden prüfen";
        closed_form: native_en "Closed for responses", native_de "Für Antworten geschlossen", reuse_en "Closed for responses", reuse_de "Für Antworten geschlossen";
        response_limit: native_en "Response limit", native_de "Höchstzahl an Antworten", reuse_en "Response limit", reuse_de "Höchstzahl an Antworten";
        opens_at: native_en "Opens at (UTC)", native_de "Öffnet am (UTC)", reuse_en "Opens at (UTC)", reuse_de "Öffnet am (UTC)";
        closes_at: native_en "Closes at (UTC)", native_de "Schließt am (UTC)", reuse_en "Closes at (UTC)", reuse_de "Schließt am (UTC)";
        shuffle_questions: native_en "Shuffle questions", native_de "Fragen mischen", reuse_en "Shuffle questions", reuse_de "Fragen mischen";
        shuffle_options: native_en "Shuffle choices", native_de "Auswahlmöglichkeiten mischen", reuse_en "Shuffle choices", reuse_de "Auswahlmöglichkeiten mischen";
        thanks_link_label: native_en "Link label", native_de "Linktext", reuse_en "Link label", reuse_de "Linktext";
        thanks_link_url: native_en "Link address (https)", native_de "Linkadresse (https)", reuse_en "Link address (https)", reuse_de "Linkadresse (https)";
        rule_min_length: native_en "Minimum length", native_de "Mindestlänge", reuse_en "Minimum length", reuse_de "Mindestlänge";
        rule_max_length: native_en "Maximum length", native_de "Höchstlänge", reuse_en "Maximum length", reuse_de "Höchstlänge";
        rule_pattern: native_en "Pattern", native_de "Muster", reuse_en "Pattern", reuse_de "Muster";
        rule_min_selected: native_en "Minimum selected", native_de "Mindestens auswählen", reuse_en "Minimum selected", reuse_de "Mindestens auswählen";
        rule_max_selected: native_en "Maximum selected", native_de "Höchstens auswählen", reuse_en "Maximum selected", reuse_de "Höchstens auswählen";
        rule_earliest: native_en "Earliest", native_de "Frühestens", reuse_en "Earliest", reuse_de "Frühestens";
        rule_latest: native_en "Latest", native_de "Spätestens", reuse_en "Latest", reuse_de "Spätestens";
        rule_message: native_en "Error message", native_de "Fehlermeldung", reuse_en "Error message", reuse_de "Fehlermeldung";
        appearance: native_en "Appearance", native_de "Darstellung", reuse_en "Appearance", reuse_de "Darstellung";
        appearance_menu: native_en "Menu", native_de "Aufklappmenü", reuse_en "Menu", reuse_de "Aufklappmenü";
        appearance_list: native_en "List", native_de "Liste", reuse_en "List", reuse_de "Liste";
        appearance_buttons: native_en "Buttons", native_de "Schaltflächen", reuse_en "Buttons", reuse_de "Schaltflächen";
        appearance_images: native_en "Images", native_de "Bilder", reuse_en "Images", reuse_de "Bilder";
        appearance_star: native_en "Stars", native_de "Sterne", reuse_en "Stars", reuse_de "Sterne";
        appearance_heart: native_en "Hearts", native_de "Herzen", reuse_en "Hearts", reuse_de "Herzen";
        appearance_numbers: native_en "Numbers", native_de "Zahlen", reuse_en "Numbers", reuse_de "Zahlen";
        allow_other: native_en "Allow another answer", native_de "Eigene Antwort erlauben", reuse_en "Allow another answer", reuse_de "Eigene Antwort erlauben";
        row_list: native_en "Rows", native_de "Zeilen", reuse_en "Rows", reuse_de "Zeilen";
        matrix_rows: native_en "Rows, one per line", native_de "Zeilen, eine je Zeile", reuse_en "Rows, one per line", reuse_de "Zeilen, eine je Zeile";
        option_lines: native_en "All choices, one per line", native_de "Alle Auswahlmöglichkeiten, eine je Zeile", reuse_en "All choices, one per line", reuse_de "Alle Auswahlmöglichkeiten, eine je Zeile";
        alt_text: native_en "Alternative text", native_de "Alternativtext", reuse_en "Alternative text", reuse_de "Alternativtext";
        option_image: native_en "Image", native_de "Bild", reuse_en "Image", reuse_de "Bild";
        remove_image: native_en "Remove image", native_de "Bild entfernen", reuse_en "Remove image", reuse_de "Bild entfernen";
        remove_source: native_en "Remove source", native_de "Quelle entfernen", reuse_en "Remove source", reuse_de "Quelle entfernen";
        image_source_set: native_en "Image source is set", native_de "Bildquelle ist festgelegt", reuse_en "Image source is set", reuse_de "Bildquelle ist festgelegt";
        move_up: native_en "Move Up", native_de "Nach oben", reuse_en "Move Up", reuse_de "Nach oben";
        move_down: native_en "Move Down", native_de "Nach unten", reuse_en "Move Down", reuse_de "Nach unten";
        group_text: native_en "Text", native_de "Text", reuse_en "Text", reuse_de "Text";
        group_choice: native_en "Choice", native_de "Auswahl", reuse_en "Choice", reuse_de "Auswahl";
        group_number: native_en "Numbers", native_de "Zahlen", reuse_en "Numbers", reuse_de "Zahlen";
        group_date: native_en "Date and Time", native_de "Datum und Uhrzeit", reuse_en "Date and Time", reuse_de "Datum und Uhrzeit";
        group_media: native_en "Files and Media", native_de "Dateien und Medien", reuse_en "Files and Media", reuse_de "Dateien und Medien";
        group_content: native_en "Content", native_de "Inhalt", reuse_en "Content", reuse_de "Inhalt";
        group_extensions: native_en "Extensions", native_de "Erweiterungen", reuse_en "Extensions", reuse_de "Erweiterungen";
        badge_conditional: native_en "Conditional", native_de "Bedingt", reuse_en "Conditional", reuse_de "Bedingt";
        empty_options: native_en "No choices yet. Add one, or enter one per line.", native_de "Noch keine Auswahlmöglichkeiten. Eine hinzufügen oder je Zeile eine eingeben.", reuse_en "No choices yet. Add one, or enter one per line.", reuse_de "Noch keine Auswahlmöglichkeiten. Eine hinzufügen oder je Zeile eine eingeben.";
    }
}
//#endregion 🔖️Labels

//#region 🔖️Resolvers
pub fn forms_play_labels(view_state: &semio_plugin::ViewModel) -> &'static FormsLabels {
    semio_plugin::resolve_labels::<FormsLabels>(view_state)
}
//#endregion 🔖️Resolvers

//#region 🧪️Tests

//#endregion 🧪️Tests

impl FormsLabels {
    /// 📥️ Locale-specific text of a refused import.
    pub fn import_error(&self, code: &str) -> &str {
        match code {
            "size" => self.import_error_size.as_str(),
            "format" => self.import_error_format.as_str(),
            "encoding" => self.import_error_encoding.as_str(),
            "syntax" => self.import_error_syntax.as_str(),
            "envelope" => self.import_error_envelope.as_str(),
            "archive" => self.import_error_archive.as_str(),
            "csvHeader" => self.import_error_csv_header.as_str(),
            "csvEmpty" => self.import_error_csv_empty.as_str(),
            "csvLabel" => self.import_error_csv_label.as_str(),
            "csvKind" => self.import_error_csv_kind.as_str(),
            "csvRequired" => self.import_error_csv_required.as_str(),
            "csvOptions" => self.import_error_csv_options.as_str(),
            "csvRows" => self.import_error_csv_rows.as_str(),
            "csvId" => self.import_error_csv_id.as_str(),
            _ => self.import_error_field.as_str(),
        }
    }

    /// ✅️ Locale-specific validation messages for stable answer error codes.
    pub fn answer_error(&self, code: &str) -> &str {
        match code {
            "required" => self.error_required.as_str(),
            "type" => self.error_type.as_str(),
            "range" => self.error_range.as_str(),
            "step" => self.error_step.as_str(),
            "option" => self.error_option.as_str(),
            "date" => self.error_date.as_str(),
            "color" => self.error_color.as_str(),
            "vector" => self.error_vector.as_str(),
            _ => self.error_type.as_str(),
        }
    }
}
