//! 🚪️ IO s.sourcing.curation (1/✳️any) — `io() -> IoDeclaration` (design.md §2/§3): the native codec
//! plus every foreign hop, aggregated from the typed `Serializer<CurationSnapshot>`/
//! `Deserializer<CurationSnapshot>` leaves under `📥️import/🧩️deserializers`/`📤️export/🧵️serializers`.
//! Replaces the old hand-rolled `ArtifactComposition`/`ComposerEntry` dispatch chain
//! (`derived_composition`/`io_registry`) outright — all io now goes exclusively through the
//! `io_mechanism` registry (design.md rule 3).
//!
//! This root owns four native-codec facets, each relocated here verbatim from `🧬️schema/` (design.md
//! §1 CORRECTION): `📸️snapshot/📝️text` + `📸️snapshot/💾️binary` (the real `ArtifactDsl`/`ArtifactPack`
//! impls for `CurationSnapshot`), `🔺️diff/📝️text` + `🔺️diff/💾️binary`, `🧬️mutations/📝️text` +
//! `🧬️mutations/💾️binary` (the real `OpText`/`OpBinary` impls for `SourcingMutation`), and
//! `💡️inferences/📝️text` + `💡️inferences/💾️binary` (declaration-only — inference values are
//! computed, never authored). Unlike most W4 subsets, this artifact already carries real
//! hand-authored `dsl::LanguageSpec`s (`pilot_languages()`, artifact root) from the OLD
//! `declaration().languages(...)` channel — `NativeCodecs` below wires them in via
//! `crate::language_spec` rather than leaving every `LanguagePair` `None`.
//!
//! Fidelity: `zip` (document archive: DSL member plus rfc8259 rendition), `json` (rfc8259) and `txt` (utf-8 DSL
//! carrier) are lossless `IoFidelity::Exact` hops; `csv`, `tsv` and `xlsx` are the `📊️tables` projections and
//! `IoFidelity::Lossy`. The language-agnostic expectations live in
//! `🧪️tests/🧫️fixtures/🚪️io-curation-1/🔣️.json` and are reproduced by `🧪️tests/🚪️io-curation-1/🐍️.py`.

/// 📥️ The stdio formats this subset imports.
pub fn import_stdio_kinds() -> &'static [&'static str] {
    crate::standards::v1::subsets::any::io::tables::CURATION_IMPORT_STDIO_KINDS
}

/// 📤️ The stdio formats this subset exports.
pub fn export_stdio_kinds() -> &'static [&'static str] {
    crate::standards::v1::subsets::any::io::tables::CURATION_EXPORT_STDIO_KINDS
}

//#region 🔖️IoDeclaration
pub fn io() -> semio_plugin::app::declarations::IoDeclaration {
    use crate::standards::v1::subsets::any::io::export::serializers::artifacts as export;
    use crate::standards::v1::subsets::any::io::import::deserializers::artifacts as import;
    use crate::{language_spec, CurationSnapshot, SourcingMutation, SOURCING_CURATION_SCHEMA, SOURCING_DIALECT};
    use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, IoEntry};
    use semio_plugin::app::declarations::{IoDeclaration, LanguagePair, NativeCodecs};
    use std::sync::OnceLock;

    fn entries() -> &'static [IoEntry] {
        static ENTRIES: OnceLock<Vec<IoEntry>> = OnceLock::new();
        ENTRIES
            .get_or_init(|| {
                vec![
                    serializer_entry::<CurationSnapshot, export::csv::v_rfc4180::any::CurationIntoCsv>(SOURCING_DIALECT),
                    deserializer_entry::<CurationSnapshot, import::csv::v_rfc4180::any::CsvIntoCuration>(SOURCING_DIALECT),
                    serializer_entry::<CurationSnapshot, export::tsv::iana::any::CurationIntoTsv>(SOURCING_DIALECT),
                    deserializer_entry::<CurationSnapshot, import::tsv::iana::any::TsvIntoCuration>(SOURCING_DIALECT),
                    serializer_entry::<CurationSnapshot, export::xlsx::v_ecma_376::any::CurationIntoXlsx>(SOURCING_DIALECT),
                    deserializer_entry::<CurationSnapshot, import::xlsx::v_ecma_376::any::XlsxIntoCuration>(SOURCING_DIALECT),
                    serializer_entry::<CurationSnapshot, export::zip::v2_0::any::CurationIntoZip>(SOURCING_DIALECT),
                    deserializer_entry::<CurationSnapshot, import::zip::v2_0::any::ZipIntoCuration>(SOURCING_DIALECT),
                    serializer_entry::<CurationSnapshot, export::json::v_rfc8259::any::CurationIntoJson>(SOURCING_DIALECT),
                    deserializer_entry::<CurationSnapshot, import::json::v_rfc8259::any::JsonIntoCuration>(SOURCING_DIALECT),
                    serializer_entry::<CurationSnapshot, export::txt::v_utf_8::any::CurationIntoTxt>(SOURCING_DIALECT),
                    deserializer_entry::<CurationSnapshot, import::txt::v_utf_8::any::TxtIntoCuration>(SOURCING_DIALECT),
                ]
            })
            .as_slice()
    }

    IoDeclaration {
        native: NativeCodecs {
            snapshot: LanguagePair { text: language_spec(semio_framework_dsl::LanguageRole::Document), binary: language_spec(semio_framework_dsl::LanguageRole::Pack) },
            diff: LanguagePair { text: language_spec(semio_framework_dsl::LanguageRole::Diff), binary: None },
            mutations: LanguagePair { text: language_spec(semio_framework_dsl::LanguageRole::Ops), binary: language_spec(semio_framework_dsl::LanguageRole::Spr) },
            inferences: None,
            codec: store::bare_artifact_codec::<CurationSnapshot, SourcingMutation>(SOURCING_CURATION_SCHEMA.to_string()),
        },
        entries: entries(),
    }
}
//#endregion 🔖️IoDeclaration

pub mod binary {
    pub use semio_s_artifact_sourcing_curation_schema::standards::v1::subsets::any::io::binary::*;
    pub use semio_s_artifact_sourcing_curation_domain::standards::v1::subsets::any::io::binary::diff;
    pub use semio_s_artifact_sourcing_curation_examples::standards::v1::subsets::any::io::binary::inferences;
}

pub mod text {
    pub use semio_s_artifact_sourcing_curation_schema::standards::v1::subsets::any::io::text::*;
    pub use semio_s_artifact_sourcing_curation_examples::standards::v1::subsets::any::io::text::inferences;
}


