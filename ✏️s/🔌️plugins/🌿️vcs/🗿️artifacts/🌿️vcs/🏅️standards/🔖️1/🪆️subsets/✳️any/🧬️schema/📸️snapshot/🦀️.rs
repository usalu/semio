//! 🧬️ VCS snapshot schema — artifact-lane fields only.

use crate::VCS_DOCUMENT_SCHEMA;
use framework_schema::ArtifactSchema;




//#region 🔖️Snapshot
/// 📸️ Persisted VCS demo document snapshot (persistent fields of the artifact).
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, ArtifactSchema, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[artifact_schema(id = "s.vcs.vcs")]
#[dsl(extension = "vcs")]
#[dsl(layout = "lines")]
pub struct VcsSnapshot {
    #[state(artifact)]
    pub schema: String,
    #[state(artifact)]
    pub title: String,
    #[state(artifact)]
    pub counter: i64,
    #[state(artifact)]
    pub notes: String,
    #[state(artifact)]
    pub status: String,
    #[state(artifact)]
    #[value(default)]
    pub tags: Vec<String>,
}

impl Default for VcsSnapshot {
    fn default() -> Self {
        Self { schema: VCS_DOCUMENT_SCHEMA.into(), title: "VCS Demo".into(), counter: 0, notes: String::new(), status: "new".into(), tags: Vec::new() }
    }
}
//#endregion 🔖️Snapshot

//#region 🔖️StdioKinds
/// 📥️ The stdio kinds a vcs document is read from.
pub const VCS_IMPORT_STDIO_KINDS: &[&str] = &["stdio.csv", "stdio.json", "stdio.tsv", "stdio.txt", "stdio.xlsx", "stdio.zip"];
/// 📤️ The stdio kinds a vcs document is written to.
pub const VCS_EXPORT_STDIO_KINDS: &[&str] = &["stdio.csv", "stdio.json", "stdio.tsv", "stdio.txt", "stdio.xlsx", "stdio.zip"];
//#endregion 🔖️StdioKinds

// 🚪️ `pack::snapshot::ArtifactDsl`/`pack::snapshot::ArtifactPack for VcsSnapshot` — the real codec impls — moved to
// `🚪️io/📸️snapshot/{📝️text,💾️binary}` (design.md §1 CORRECTION; `🧬️schema` keeps types + pure
// transforms only, no codecs, per design.md rule 3/`🔖️Exclusivity`).

//#region 🌉️ExternalCodecBridge







//#endregion 🌉️ExternalCodecBridge
