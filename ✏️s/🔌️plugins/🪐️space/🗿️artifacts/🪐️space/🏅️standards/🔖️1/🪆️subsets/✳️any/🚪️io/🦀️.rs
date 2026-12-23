//! 🚪️ S Space index artifact — IO facet. The index is exported as files (`🔀️exchange`) by the editor and by the registered
//! export composers; nothing is imported, because rows are created only by the host's creation saga.

//#region 🔖️StdioKinds
use semio_s_artifact_space_space_schema::standards::v1::subsets::any::schema::artifact_items::{SPACE_EXPORT_STDIO_KINDS, SPACE_IMPORT_STDIO_KINDS};

/// 📥️ The stdio kinds a space index is read from: none.
pub fn import_stdio_kinds() -> &'static [&'static str] {
    SPACE_IMPORT_STDIO_KINDS
}

/// 📤️ The stdio kinds a space index is written to.
pub fn export_stdio_kinds() -> &'static [&'static str] {
    SPACE_EXPORT_STDIO_KINDS
}
//#endregion 🔖️StdioKinds

//#region 🔖️IoRegistry
/// 🚪️ One export composer per export stdio kind, each reading the index's own text or binary form.
pub mod io_registry {
    use crate::standards::v1::subsets::any::io::exchange;
    use crate::standards::v1::subsets::any::schema::snapshot::SSpaceSnapshot;
    use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
    use semio_plugin::io::{ComposeError, ComposedArtifact, ComposerEntry, ErasedComposeSource, IoPayload};

    const SPACE_DIALECT: Dialect = Dialect { artifact_kind: "s.space.space", standard: StandardId("1"), subset: SubsetId("*") };

    fn refused(message: impl std::fmt::Display) -> ComposeError {
        ComposeError { message: message.to_string(), diagnostics: Vec::new() }
    }

    fn native_snapshot(sources: &[ErasedComposeSource]) -> Result<SSpaceSnapshot, ComposeError> {
        let source = sources.iter().find(|source| source.dialect == SPACE_DIALECT).ok_or_else(|| refused("no space index source"))?;
        match &source.payload {
            IoPayload::Text(text) => <SSpaceSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).map_err(refused),
            IoPayload::Binary(bytes) => <SSpaceSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(refused),
        }
    }

    fn composed(dialect: Dialect, bytes: Result<Vec<u8>, semio_framework_diagnostic::TextError>) -> Result<ComposedArtifact, ComposeError> {
        Ok(ComposedArtifact { dialect, payload: IoPayload::Binary(bytes.map_err(refused)?), diagnostics: Vec::new(), confidence: semio_plugin::io::Confidence::Medium })
    }

    const EXPORT_JSON_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };
    fn compose_export_json(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move { composed(EXPORT_JSON_DIALECT, exchange::export::serializers::artifacts::json::v_rfc8259::any::serialize_bytes(&native_snapshot(sources)?)) })
    }
    const EXPORT_TXT_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.txt", standard: StandardId("utf-8"), subset: SubsetId("*") };
    fn compose_export_txt(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move { composed(EXPORT_TXT_DIALECT, exchange::export::serializers::artifacts::txt::v_utf_8::any::serialize_bytes(&native_snapshot(sources)?)) })
    }
    const EXPORT_ZIP_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.zip", standard: StandardId("2.0"), subset: SubsetId("*") };
    fn compose_export_zip(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move { composed(EXPORT_ZIP_DIALECT, exchange::export::serializers::artifacts::zip::v2_0::any::serialize_bytes(&native_snapshot(sources)?)) })
    }

    /// 📇️ The registered rows.
    pub fn entries() -> &'static [ComposerEntry] {
        static ENTRIES: std::sync::LazyLock<[ComposerEntry; 3]> = std::sync::LazyLock::new(|| {
            [
                ComposerEntry { writes: EXPORT_JSON_DIALECT, reads: &[SPACE_DIALECT], compose: compose_export_json },
                ComposerEntry { writes: EXPORT_TXT_DIALECT, reads: &[SPACE_DIALECT], compose: compose_export_txt },
                ComposerEntry { writes: EXPORT_ZIP_DIALECT, reads: &[SPACE_DIALECT], compose: compose_export_zip },
            ]
        });
        ENTRIES.as_slice()
    }
}
//#endregion 🔖️IoRegistry

pub use semio_s_artifact_space_space_mutations::standards::v1::subsets::any::io::binary;

pub use semio_s_artifact_space_space_mutations::standards::v1::subsets::any::io::text;

pub use semio_s_artifact_space_space_diff::standards::v1::subsets::any::io::sqlite;
