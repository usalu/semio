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
