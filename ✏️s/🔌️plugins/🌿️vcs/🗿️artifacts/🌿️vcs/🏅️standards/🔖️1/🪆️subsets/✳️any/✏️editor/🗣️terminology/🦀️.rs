//! 🗣️ VCS play app — the single `app_labels!` block plus the locale resolver every taxonomy node reaches
//! for. Deliberately ONE block for the whole app (never split per window/panel): the macro's value is
//! that every locale×terminology combination is compile-checked in one place.

//#region 🔖️Labels
semio_ui_locale::app_labels! {
    /// 🗣️ Complete UI label set for the VCS app; one field per label makes every locale combination compile-checked.
    pub struct VcsPlayLabels {
        artifact: native_en "Artifact", native_de "Artefakt", reuse_en "Artifact", reuse_de "Artefakt";
        actions: native_en "Actions", native_de "Aktionen", reuse_en "Actions", reuse_de "Aktionen";
        counter: native_en "Counter", native_de "Zähler", reuse_en "Counter", reuse_de "Zähler";
        commit: native_en "Commit", native_de "Commit", reuse_en "Commit", reuse_de "Commit";
        branch: native_en "Branch", native_de "Branch", reuse_en "Branch", reuse_de "Branch";
        undo: native_en "Undo", native_de "Rückgängig", reuse_en "Undo", reuse_de "Rückgängig";
        redo: native_en "Redo", native_de "Wiederholen", reuse_en "Redo", reuse_de "Wiederholen";
        title: native_en "Title", native_de "Titel", reuse_en "Title", reuse_de "Titel";
        status: native_en "Status", native_de "Status", reuse_en "Status", reuse_de "Status";
        notes: native_en "Notes", native_de "Notizen", reuse_en "Notes", reuse_de "Notizen";
        tags: native_en "Tags", native_de "Schlagwörter", reuse_en "Tags", reuse_de "Schlagwörter";
        alternatives: native_en "Alternatives", native_de "Alternativen", reuse_en "Alternatives", reuse_de "Alternativen";
        no_checkpoints: native_en "(no checkpoints)", native_de "(keine Checkpoints)", reuse_en "(no checkpoints)", reuse_de "(keine Checkpoints)";
        checkout: native_en "Check Out", native_de "Auschecken", reuse_en "Check Out", reuse_de "Auschecken";
        switch_alternative: native_en "Switch To", native_de "Wechseln zu", reuse_en "Switch To", reuse_de "Wechseln zu";
        checkpoints: native_en "checkpoints", native_de "Checkpoints", reuse_en "checkpoints", reuse_de "Checkpoints";
        issue_unknown_column: native_en "Unknown column “{value}” was ignored.", native_de "Unbekannte Spalte „{value}“ wurde ignoriert.", reuse_en "Unknown column “{value}” was ignored.", reuse_de "Unbekannte Spalte „{value}“ wurde ignoriert.";
        issue_duplicate_column: native_en "Column “{value}” appears twice; the first one counts.", native_de "Spalte „{value}“ kommt doppelt vor; die erste zählt.", reuse_en "Column “{value}” appears twice; the first one counts.", reuse_de "Spalte „{value}“ kommt doppelt vor; die erste zählt.";
        issue_no_value_row: native_en "The table has no value row.", native_de "Die Tabelle hat keine Wertezeile.", reuse_en "The table has no value row.", reuse_de "Die Tabelle hat keine Wertezeile.";
        issue_ignored_row: native_en "Row {row} was ignored: a VCS document is one row.", native_de "Zeile {row} wurde ignoriert: Ein VCS-Dokument ist eine Zeile.", reuse_en "Row {row} was ignored: a VCS document is one row.", reuse_de "Zeile {row} wurde ignoriert: Ein VCS-Dokument ist eine Zeile.";
        issue_invalid_counter: native_en "Row {row}: counter “{value}” is not a whole number and was kept.", native_de "Zeile {row}: Zähler „{value}“ ist keine Ganzzahl und wurde beibehalten.", reuse_en "Row {row}: counter “{value}” is not a whole number and was kept.", reuse_de "Zeile {row}: Zähler „{value}“ ist keine Ganzzahl und wurde beibehalten.";
        issue_fixed_schema: native_en "The schema “{value}” cannot be changed and was kept.", native_de "Das Schema „{value}“ kann nicht geändert werden und wurde beibehalten.", reuse_en "The schema “{value}” cannot be changed and was kept.", reuse_de "Das Schema „{value}“ kann nicht geändert werden und wurde beibehalten.";
        issue_duplicate_tag: native_en "Tag “{value}” appears twice and was taken once.", native_de "Schlagwort „{value}“ kommt doppelt vor und wurde einmal übernommen.", reuse_en "Tag “{value}” appears twice and was taken once.", reuse_de "Schlagwort „{value}“ kommt doppelt vor und wurde einmal übernommen.";
        issue_semicolon_in_tag: native_en "Tag “{value}” contains “;” and reads back as several tags.", native_de "Schlagwort „{value}“ enthält „;“ und wird als mehrere Schlagwörter gelesen.", reuse_en "Tag “{value}” contains “;” and reads back as several tags.", reuse_de "Schlagwort „{value}“ enthält „;“ und wird als mehrere Schlagwörter gelesen.";
        issue_control_character: native_en "Column “{value}” held tabs or line breaks, written as spaces.", native_de "Spalte „{value}“ enthielt Tabulatoren oder Zeilenumbrüche, die als Leerzeichen geschrieben wurden.", reuse_en "Column “{value}” held tabs or line breaks, written as spaces.", reuse_de "Spalte „{value}“ enthielt Tabulatoren oder Zeilenumbrüche, die als Leerzeichen geschrieben wurden.";
    }
}
//#endregion 🔖️Labels

//#region 🔖️Resolvers
pub fn vcs_play_labels(view_state: &semio_plugin::ViewModel) -> &'static VcsPlayLabels {
    semio_plugin::resolve_labels::<VcsPlayLabels>(view_state)
}
//#endregion 🔖️Resolvers

//#region 🧪️Tests

//#endregion 🧪️Tests
