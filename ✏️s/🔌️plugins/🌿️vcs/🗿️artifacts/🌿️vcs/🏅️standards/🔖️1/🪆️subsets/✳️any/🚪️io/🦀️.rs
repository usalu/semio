//! 🚪️ IO s.vcs (1/✳️any) — `io() -> IoDeclaration` (design.md §2/§3): the native codec plus every
//! foreign hop, aggregated from the typed `Serializer<VcsSnapshot>`/`Deserializer<VcsSnapshot>`
//! leaves under `📥️import/🧩️deserializers`/`📤️export/🧵️serializers`. Replaces the old hand-rolled
//! `ArtifactComposition`/`ComposerEntry` dispatch chain (`derived_composition`/`io_registry`)
//! outright — all io now goes exclusively through the `io_mechanism` registry (design.md rule 3).
//!
//! This root owns four native-codec facets, each relocated here verbatim from `🧬️schema/` (design.md
//! §1 CORRECTION): `📸️snapshot/📝️text` + `📸️snapshot/💾️binary` (the real `ArtifactDsl`/`ArtifactPack`
//! impls for `VcsSnapshot`), `🔺️diff/📝️text` + `🔺️diff/💾️binary`, `🧬️mutations/📝️text` +
//! `🧬️mutations/💾️binary` (the real `OpText`/`OpBinary` impls for `VcsDemoMutation`), and
//! `💡️inferences/📝️text` + `💡️inferences/💾️binary` (declaration-only — inference values are computed,
//! never authored). `NativeCodecs.{snapshot,diff,mutations,inferences}: LanguagePair { text: None,
//! binary: None }` below leaves their `dsl::LanguageSpec` registration deferred — a real, supported
//! shape per that type's own doc, matching the stdio pilot's identical documented deviation; the
//! underlying codec impls these would point at are unchanged and independently tested either way.

/// 📥️ The formats `s.vcs.vcs` imports.
pub fn import_stdio_kinds() -> &'static [&'static str] {
    crate::standards::v1::subsets::any::schema::snapshot::VCS_IMPORT_STDIO_KINDS
}

/// 📤️ The formats `s.vcs.vcs` exports.
pub fn export_stdio_kinds() -> &'static [&'static str] {
    crate::standards::v1::subsets::any::schema::snapshot::VCS_EXPORT_STDIO_KINDS
}

//#region 🔖️IoDeclaration
pub fn io() -> semio_plugin::app::declarations::IoDeclaration {
    use crate::{VcsDemoMutation, VcsSnapshot, VCS_DIALECT, VCS_DOCUMENT_SCHEMA};
    use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, IoEntry};
    use semio_plugin::app::declarations::{IoDeclaration, LanguagePair, NativeCodecs};
    use std::sync::OnceLock;

    fn entries() -> &'static [IoEntry] {
        static ENTRIES: OnceLock<Vec<IoEntry>> = OnceLock::new();
        ENTRIES
            .get_or_init(|| {
                vec![
                    serializer_entry::<VcsSnapshot, crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::any::VcsIntoJson>(VCS_DIALECT),
                    deserializer_entry::<VcsSnapshot, crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::JsonIntoVcs>(VCS_DIALECT),
                    serializer_entry::<VcsSnapshot, crate::standards::v1::subsets::any::io::export::serializers::artifacts::csv::v_rfc4180::any::VcsIntoCsv>(VCS_DIALECT),
                    deserializer_entry::<VcsSnapshot, crate::standards::v1::subsets::any::io::import::deserializers::artifacts::csv::v_rfc4180::any::CsvIntoVcs>(VCS_DIALECT),
                    serializer_entry::<VcsSnapshot, crate::standards::v1::subsets::any::io::export::serializers::artifacts::xlsx::v_ecma_376::any::VcsIntoXlsx>(VCS_DIALECT),
                    deserializer_entry::<VcsSnapshot, crate::standards::v1::subsets::any::io::import::deserializers::artifacts::xlsx::v_ecma_376::any::XlsxIntoVcs>(VCS_DIALECT),
                    serializer_entry::<VcsSnapshot, crate::standards::v1::subsets::any::io::export::serializers::artifacts::zip::v2_0::any::VcsIntoZip>(VCS_DIALECT),
                    deserializer_entry::<VcsSnapshot, crate::standards::v1::subsets::any::io::import::deserializers::artifacts::zip::v2_0::any::ZipIntoVcs>(VCS_DIALECT),
                    serializer_entry::<VcsSnapshot, crate::standards::v1::subsets::any::io::export::serializers::artifacts::txt::v_utf_8::any::VcsIntoTxt>(VCS_DIALECT),
                    deserializer_entry::<VcsSnapshot, crate::standards::v1::subsets::any::io::import::deserializers::artifacts::txt::v_utf_8::any::TxtIntoVcs>(VCS_DIALECT),
                    serializer_entry::<VcsSnapshot, crate::standards::v1::subsets::any::io::export::serializers::artifacts::semio::v1::table::VcsIntoTable>(VCS_DIALECT),
                    deserializer_entry::<VcsSnapshot, crate::standards::v1::subsets::any::io::import::deserializers::artifacts::semio::v1::table::TableIntoVcs>(VCS_DIALECT),
                    serializer_entry::<VcsSnapshot, crate::standards::v1::subsets::any::io::export::serializers::artifacts::semio::v1::graph::VcsIntoGraph>(VCS_DIALECT),
                    deserializer_entry::<VcsSnapshot, crate::standards::v1::subsets::any::io::import::deserializers::artifacts::semio::v1::graph::GraphIntoVcs>(VCS_DIALECT),
                ]
            })
            .as_slice()
    }

    IoDeclaration {
        native: NativeCodecs {
            snapshot: LanguagePair { text: None, binary: None },
            diff: LanguagePair { text: None, binary: None },
            mutations: LanguagePair { text: None, binary: None },
            inferences: None,
            codec: store::bare_artifact_codec::<VcsSnapshot, VcsDemoMutation>(VCS_DOCUMENT_SCHEMA.to_string()),
        },
        entries: entries(),
    }
}
//#endregion 🔖️IoDeclaration

//#region 🧾️Record
/// 🧾️ The column names of the one-record table csv and xlsx carry — every field of the snapshot,
/// `tags` joined with `;`.
pub const VCS_RECORD_COLUMNS: [&str; 6] = ["schema", "title", "counter", "notes", "status", "tags"];

/// 🧾️ The snapshot as the values of [`VCS_RECORD_COLUMNS`], in order.
pub fn vcs_record(from: &crate::VcsSnapshot) -> [String; 6] {
    [from.schema.clone(), from.title.clone(), from.counter.to_string(), from.notes.clone(), from.status.clone(), from.tags.join(";")]
}

/// 🧾️ A snapshot from a header row and a value row, matched by column name; a missing column or an
/// unparsable counter is refused.
pub fn vcs_from_record(header: &[String], values: &[String]) -> Result<crate::VcsSnapshot, String> {
    let get = |name: &str| header.iter().position(|column| column == name).and_then(|at| values.get(at)).cloned().ok_or_else(|| format!("the table has no `{name}` column"));
    let tags = get("tags")?;
    Ok(crate::VcsSnapshot {
        schema: get("schema")?,
        title: get("title")?,
        counter: get("counter")?.parse().map_err(|error| format!("counter: {error}"))?,
        notes: get("notes")?,
        status: get("status")?,
        tags: if tags.is_empty() { Vec::new() } else { tags.split(';').map(String::from).collect() },
    })
}
/// 🚫️ An `InvalidValue` io refusal of a semio hub import.
pub(crate) fn vcs_refused(message: impl std::fmt::Display) -> semio_framework::io_schema::IoError {
    semio_framework::io_schema::IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("vcs hub: {message}")))
}

/// ⚠️ A warning for one kind of information a conversion dropped.
pub(crate) fn vcs_warning(code: &'static str, message: &str) -> semio_framework_diagnostic::Diagnostic {
    let diagnostic = semio_framework_diagnostic::Diagnostic::error(code, semio_framework_diagnostic::TextSpan::at(1, 1), message);
    semio_framework_diagnostic::Diagnostic { severity: semio_framework_diagnostic::Severity::Warning, ..diagnostic }
}
//#endregion 🧾️Record

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests






