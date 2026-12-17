//! 🚨️ The localized notice of every refusal the Details window's snapshot edits raise, shared by every stdio editor that declares it in its `fault_notices`.

use semio_ui_locale::LocalizedLabel;

/// 📢️ One user-facing notice per reachable `stdio.snapshot-edit.*` code; the English developer detail of the fault never reaches the user.
pub fn snapshot_edit_fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: std::sync::LazyLock<Vec<(&'static str, LocalizedLabel)>> = std::sync::LazyLock::new(|| {
        [
            ("stdio.snapshot-edit.unsupported-path", "This part of the document cannot be edited here.", "Dieser Teil des Dokuments kann hier nicht bearbeitet werden."),
            ("stdio.snapshot-edit.path-missing", "There is nothing at that path.", "An diesem Pfad ist nichts vorhanden."),
            ("stdio.snapshot-edit.not-container", "That path leads into a single value, not a group.", "Dieser Pfad führt in einen einzelnen Wert, nicht in eine Gruppe."),
            ("stdio.snapshot-edit.not-object", "That value is not a group of named entries.", "Dieser Wert ist keine Gruppe benannter Einträge."),
            ("stdio.snapshot-edit.key-exists", "An entry with that name already exists.", "Ein Eintrag mit diesem Namen existiert bereits."),
            ("stdio.snapshot-edit.empty-key", "The entry name must not be empty.", "Der Eintragsname darf nicht leer sein."),
            ("stdio.snapshot-edit.index-out-of-bounds", "That position is outside the list.", "Diese Position liegt außerhalb der Liste."),
            ("stdio.snapshot-edit.invalid-index", "That is not a valid list position.", "Das ist keine gültige Listenposition."),
            ("stdio.snapshot-edit.invalid-pointer", "That path is not valid.", "Dieser Pfad ist ungültig."),
            ("stdio.snapshot-edit.invalid-move", "That entry cannot be moved there.", "Dieser Eintrag kann nicht dorthin verschoben werden."),
            ("stdio.snapshot-edit.descendant-move", "An entry cannot be moved into itself.", "Ein Eintrag kann nicht in sich selbst verschoben werden."),
            ("stdio.snapshot-edit.ambiguous-object", "That path names more than one entry.", "Dieser Pfad benennt mehr als einen Eintrag."),
            ("stdio.snapshot-edit.argument-type", "The value does not have the type this entry needs.", "Der Wert hat nicht den Typ, den dieser Eintrag braucht."),
            ("stdio.snapshot-edit.argument-missing", "A required value is missing.", "Ein erforderlicher Wert fehlt."),
            ("stdio.snapshot-edit.argument-duplicate", "A value was given twice.", "Ein Wert wurde doppelt angegeben."),
            ("stdio.snapshot-edit.arguments-required", "This edit needs a value.", "Diese Bearbeitung braucht einen Wert."),
            ("stdio.snapshot-edit.constraint-invalid", "The value breaks a rule of the document.", "Der Wert verstößt gegen eine Regel des Dokuments."),
            ("stdio.snapshot-edit.schema-invalid", "The edit would make the document invalid.", "Die Bearbeitung würde das Dokument ungültig machen."),
            ("stdio.snapshot-edit.invalid-name", "A name must not be empty or contain spaces or markup characters.", "Ein Name darf nicht leer sein und keine Leerzeichen oder Markup-Zeichen enthalten."),
            ("stdio.snapshot-edit.invalid-source", "The source text is not a valid document.", "Der Quelltext ist kein gültiges Dokument."),
            ("stdio.snapshot-edit.lossy-conversion", "The value cannot be stored without losing information.", "Der Wert kann nicht ohne Informationsverlust gespeichert werden."),
            ("stdio.snapshot-edit.non-finite-number", "Numbers must be finite.", "Zahlen müssen endlich sein."),
            ("stdio.snapshot-edit.integer-range", "The number is outside the allowed range.", "Die Zahl liegt außerhalb des erlaubten Bereichs."),
            ("stdio.snapshot-edit.char-boundary", "The text position is inside a character.", "Die Textposition liegt innerhalb eines Zeichens."),
            ("stdio.snapshot-edit.depth-exceeded", "The document is nested too deeply for this edit.", "Das Dokument ist für diese Bearbeitung zu tief verschachtelt."),
            ("stdio.snapshot-edit.root-operation", "The whole document cannot be changed this way.", "Das ganze Dokument kann so nicht geändert werden."),
            ("stdio.snapshot-edit.patch-limit", "The edit is too large.", "Die Bearbeitung ist zu groß."),
        ]
        .into_iter()
        .map(|(code, en, de)| (code, LocalizedLabel::native(en, de)))
        .collect()
    });
    NOTICES.as_slice()
}
