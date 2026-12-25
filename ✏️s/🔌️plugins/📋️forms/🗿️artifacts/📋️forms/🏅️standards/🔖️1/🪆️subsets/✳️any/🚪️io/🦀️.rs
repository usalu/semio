//! 🚪️ IO s.forms (1/✳️any) — `io() -> IoDeclaration` (design.md §2/§3): the native codec plus every
//! foreign hop, aggregated from the typed `Serializer<FormsSnapshot>`/`Deserializer<FormsSnapshot>`
//! leaves under `📥️import/🧩️deserializers`/`📤️export/🧵️serializers`. Replaces the old hand-rolled
//! `ArtifactComposition`/`ComposerEntry` dispatch chain (`derived_composition`/`io_registry`)
//! outright — all io now goes exclusively through the `io_mechanism` registry (design.md rule 3).
//!
//! This root owns four native-codec facets, each relocated here verbatim from `🧬️schema/` (design.md
//! §1 CORRECTION): `📸️snapshot/📝️text` + `📸️snapshot/💾️binary` (the real `ArtifactDsl`/`ArtifactPack`
//! impls for `FormsSnapshot`), `🔺️diff/📝️text` + `🔺️diff/💾️binary`, `🧬️mutations/📝️text` +
//! `🧬️mutations/💾️binary` (the real `OpText`/`OpBinary` impls for `FormMutation`), and
//! `💡️inferences/📝️text` + `💡️inferences/💾️binary` (declaration-only — inference values are
//! computed, never authored). `NativeCodecs.{snapshot,diff,mutations,inferences}: LanguagePair
//! { text: None, binary: None }` below leaves their `dsl::LanguageSpec` registration deferred — a
//! real, supported shape per that type's own doc, matching the stdio pilot's identical documented
//! deviation (also carried over from this artifact's own pre-existing, now-orphaned
//! `pilot_languages()`, deleted alongside the old `declaration()` channel — see the artifact root).

//#region 🔖️IoDeclaration
pub fn io() -> semio_plugin::app::declarations::IoDeclaration {
    use crate::standards::v1::subsets::any::io::export::serializers::artifacts as export;
    use crate::{FormMutation, FormsSnapshot, FORMS_DIALECT, FORMS_DOCUMENT_SCHEMA};
    use semio_os_kernel::io::io_mechanism::{serializer_entry, IoEntry};
    use semio_plugin::app::declarations::{IoDeclaration, LanguagePair, NativeCodecs};
    use std::sync::OnceLock;

    fn entries() -> &'static [IoEntry] {
        static ENTRIES: OnceLock<Vec<IoEntry>> = OnceLock::new();
        ENTRIES
            .get_or_init(|| {
                let mut entries = vec![
                    serializer_entry::<FormsSnapshot, export::json::v_rfc8259::any::FormsIntoJson>(FORMS_DIALECT),
                    serializer_entry::<FormsSnapshot, export::csv::v_rfc4180::any::FormsIntoCsv>(FORMS_DIALECT),
                    serializer_entry::<FormsSnapshot, export::xlsx::v_ecma_376::any::FormsIntoXlsx>(FORMS_DIALECT),
                    serializer_entry::<FormsSnapshot, export::tsv::v_iana::any::FormsIntoTsv>(FORMS_DIALECT),
                    deserializer_entry::<FormsSnapshot, import::csv::v_rfc4180::any::CsvIntoForms>(FORMS_DIALECT),
                    deserializer_entry::<FormsSnapshot, import::txt::v_utf_8::any::TxtIntoForms>(FORMS_DIALECT),
                    deserializer_entry::<FormsSnapshot, import::tsv::v_iana::any::TsvIntoForms>(FORMS_DIALECT),
                    deserializer_entry::<FormsSnapshot, import::xlsx::v_ecma_376::any::XlsxIntoForms>(FORMS_DIALECT),
                    serializer_entry::<FormsSnapshot, export::zip::v2_0::any::FormsIntoZip>(FORMS_DIALECT),
                    serializer_entry::<FormsSnapshot, export::txt::v_utf_8::any::FormsIntoTxt>(FORMS_DIALECT),
                ];
                entries.extend(semio_s_artifact_forms_forms_archive_codecs::import_entry_list());
                entries
            })
            .as_slice()
    }

    IoDeclaration {
        native: NativeCodecs {
            snapshot: LanguagePair { text: None, binary: None },
            diff: LanguagePair { text: None, binary: None },
            mutations: LanguagePair { text: None, binary: None },
            inferences: None,
            codec: store::bare_artifact_codec::<FormsSnapshot, FormMutation>(FORMS_DOCUMENT_SCHEMA.to_string()),
        },
        entries: entries(),
    }
}
//#endregion 🔖️IoDeclaration

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod registry_tests;

pub mod binary {
    pub use semio_s_artifact_forms_forms_schema::standards::v1::subsets::any::io::binary::*;
    pub use semio_s_artifact_forms_forms_diff::standards::v1::subsets::any::io::binary::diff;
    pub use semio_s_artifact_forms_forms_definition::standards::v1::subsets::any::io::binary::inferences;
    pub use semio_s_artifact_forms_forms_mutations::standards::v1::subsets::any::io::binary::mutations;
}

pub mod text {
    pub use semio_s_artifact_forms_forms_tests_2::standards::v1::subsets::any::io::text::*;
    pub use semio_s_artifact_forms_forms_diff::standards::v1::subsets::any::io::text::diff;
    pub use semio_s_artifact_forms_forms_definition::standards::v1::subsets::any::io::text::inferences;
}

pub use semio_s_artifact_forms_forms_diff::standards::v1::subsets::any::io::sqlite;
