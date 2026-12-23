//! 📤️ Architect play app commands — the program in and out of files: csv, tsv, xlsx, json, txt (the `.architect` DSL) and zip.

/// 📏️ The largest file the picker or a drop hands over.
pub const ARCHITECT_TABLE_FILE_RAW_BYTES: u32 = 2 * 1024 * 1024;
/// 🧮️ The largest invocation body: that file as a base64 data url with its name.
pub const ARCHITECT_TABLE_FILE_BYTES: usize = (ARCHITECT_TABLE_FILE_RAW_BYTES as usize).div_ceil(3) * 4 + 4_096;
/// 📎️ The file extensions an import accepts.
pub const ARCHITECT_IMPORT_EXTENSIONS: [&str; 7] = [".csv", ".tsv", ".xlsx", ".json", ".zip", ".txt", ".dsl"];
/// 🗂️ The formats an export offers.
pub const ARCHITECT_EXPORT_FORMATS: [&str; 6] = ["csv", "tsv", "xlsx", "json", "txt", "zip"];

pub mod export_program {
    use crate::editor::architect::config::{ArchitectConfig, ArchitectConfigMutation};
    use crate::standards::v1::subsets::any::schema::mutations::ProgramMutation;
    use crate::standards::v1::subsets::any::schema::snapshot::ProgramSnapshot;
    use crate::standards::v1::subsets::any::io::export::serializers::artifacts::{csv, tsv, xlsx, zip};
    use crate::standards::v1::subsets::any::io::tables::{oversized_cells, program_export_tables, TableDiagnostic};
    use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, FaultCode, FaultOrigin, ViewModel};
    use semio_s_artifact_architect_program_inferences::standards::v1::subsets::any::io::export::serializers::artifacts::json;
    use semio_s_artifact_architect_program_snapshot::standards::v1::subsets::any::io::export::serializers::artifacts::txt;

    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "export-program")]
    pub struct ExportProgram {
        pub format: String,
    }

    /// 📦️ One exported file and what its format could not hold.
    pub struct ExportedProgram {
        pub extension: &'static str,
        pub mime_type: &'static str,
        pub bytes: Vec<u8>,
        pub diagnostics: Vec<TableDiagnostic>,
    }

    fn fault(message: impl std::fmt::Display) -> Fault {
        Fault::new(FaultOrigin::App, FaultCode::new("architect.export-failed"), message.to_string())
    }

    /// 📤️ `program` written in `format`.
    pub fn export(program: &ProgramSnapshot, format: &str) -> Result<ExportedProgram, Fault> {
        let file = |extension, mime_type, bytes, diagnostics| Ok(ExportedProgram { extension, mime_type, bytes, diagnostics });
        match format {
            "csv" => {
                let (text, diagnostics) = csv::v_rfc4180::any::export(program).map_err(fault)?;
                file("registers.csv", "text/csv", text.into_bytes(), diagnostics)
            }
            "tsv" => {
                let (text, diagnostics) = tsv::v_iana::any::export(program).map_err(fault)?;
                file("registers.tsv", "text/tab-separated-values", text.into_bytes(), diagnostics)
            }
            "xlsx" => file("xlsx", "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", xlsx::v_ecma_376::any::serialize_raw_bytes(program).map_err(fault)?, oversized_cells(&program_export_tables(program).map_err(fault)?)),
            "json" => file("json", "application/json", json::v_rfc8259::any::serialize_bytes(program).map_err(fault)?, Vec::new()),
            "txt" => file("architect.dsl", "text/plain", txt::v_utf_8::any::serialize_bytes(program).map_err(fault)?, Vec::new()),
            "zip" => file("zip", "application/zip", zip::v2_0::any::serialize_raw_bytes(program).map_err(fault)?, Vec::new()),
            other => Err(fault(format!("exportProgram has no format \"{other}\""))),
        }
    }

    pub fn handle(payload: &ExportProgram, doc: &ArtifactView<'_, ProgramSnapshot>, _cfg: &ConfigView<'_, ArchitectConfig>) -> Result<Emit<ProgramMutation, ArchitectConfigMutation>, Fault> {
        handle_with_view(payload, doc, None)
    }

    /// 🗣️ The download, plus a notice in the view's language for what the format could not hold.
    pub fn handle_with_view(payload: &ExportProgram, doc: &ArtifactView<'_, ProgramSnapshot>, view: Option<&ViewModel>) -> Result<Emit<ProgramMutation, ArchitectConfigMutation>, Fault> {
        let exported = export(doc.snapshot, &payload.format)?;
        let (data, encoding) = match String::from_utf8(exported.bytes) {
            Ok(text) => (text, None),
            Err(error) => (base64_codec::base64_standard_encode(error.as_bytes()), Some("base64".to_string())),
        };
        let download = Effect::DownloadMediaExport { filename: format!("{}.{}", doc.snapshot.meta.document_id, exported.extension), mime_type: exported.mime_type.into(), data, encoding };
        let notice = view.filter(|_| !exported.diagnostics.is_empty()).map(|view| Effect::Notify { message: super::notice_lines(None, &exported.diagnostics, view) });
        Ok(Emit { effects: std::iter::once(download).chain(notice).collect(), ..Default::default() })
    }
}

/// 🗣️ A headline and the first reported problems, one per line, in the view's language.
fn notice_lines(headline: Option<String>, diagnostics: &[crate::standards::v1::subsets::any::io::tables::TableDiagnostic], view: &semio_plugin::ViewModel) -> String {
    const SHOWN: usize = 20;
    let more = diagnostics.len().saturating_sub(SHOWN);
    let tail = (more > 0).then(|| match view.locale {
        semio_plugin::Locale::En => format!("{more} more"),
        semio_plugin::Locale::De => format!("{more} weitere"),
    });
    headline.into_iter().chain(diagnostics.iter().take(SHOWN).map(|diagnostic| diagnostic.message(view.locale))).chain(tail).collect::<Vec<_>>().join("\n")
}

pub mod import_program_request {
    use crate::editor::architect::config::{ArchitectConfig, ArchitectConfigMutation};
    use crate::standards::v1::subsets::any::schema::mutations::ProgramMutation;
    use crate::standards::v1::subsets::any::schema::snapshot::ProgramSnapshot;
    use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault};

    /// 🪪️ This app's file-open request id.
    pub const ARCHITECT_IMPORT_REQUEST_ID: u64 = 132;

    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-program-request")]
    pub struct ImportProgramRequest {}

    pub fn handle(_payload: &ImportProgramRequest, _doc: &ArtifactView<'_, ProgramSnapshot>, _cfg: &ConfigView<'_, ArchitectConfig>) -> Result<Emit<ProgramMutation, ArchitectConfigMutation>, Fault> {
        Ok(Emit::effect(Effect::RequestFileOpen {
            max_file_bytes: Some(super::ARCHITECT_TABLE_FILE_RAW_BYTES),
            req: semio_plugin::RequestId(ARCHITECT_IMPORT_REQUEST_ID),
            accept: super::ARCHITECT_IMPORT_EXTENSIONS.join(","),
            read_as: Some("dataUrl".into()),
            import_action: "importProgram".into(),
            multiple: false,
            args: None,
        }))
    }
}

pub mod import_program {
    use crate::editor::architect::config::{ArchitectConfig, ArchitectConfigMutation};
    use crate::standards::v1::subsets::any::schema::mutations::ProgramMutation;
    use crate::standards::v1::subsets::any::schema::snapshot::ProgramSnapshot;
    use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::{csv, tsv, xlsx, zip};
    use crate::standards::v1::subsets::any::io::tables::{import_json_value, import_snapshot, TableImport};
    use semio_framework_value::DslValue;
    use semio_s_artifact_architect_program_snapshot::standards::v1::subsets::any::io::import::deserializers::artifacts::txt;
    use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, FaultCode, FaultOrigin, ViewModel};

    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-program")]
    pub struct ImportProgram {
        pub name: String,
        pub payload: String,
    }

    fn fault(name: &str, message: impl std::fmt::Display) -> Fault {
        Fault::new(FaultOrigin::App, FaultCode::new("architect.import-invalid"), format!("importProgram cannot read \"{name}\": {message}"))
    }

    /// 📥️ The file the shell opened — raw text, or a `data:…;base64,…` url — as bytes.
    pub fn opened_file_bytes(name: &str, payload: &str) -> Result<Vec<u8>, Fault> {
        let Some(rest) = payload.strip_prefix("data:") else { return Ok(payload.as_bytes().to_vec()) };
        let (header, body) = rest.split_once(',').ok_or_else(|| fault(name, "data url without a payload"))?;
        if header.ends_with(";base64") {
            base64_codec::base64_standard_decode(body.trim().as_bytes()).map_err(|error| fault(name, error))
        } else {
            Ok(body.as_bytes().to_vec())
        }
    }

    /// 🧬️ The import the file's extension names, merged into `program` by id.
    pub fn import(program: &ProgramSnapshot, name: &str, bytes: &[u8]) -> Result<TableImport, Fault> {
        let extension = name.rsplit('.').next().unwrap_or_default().to_ascii_lowercase();
        let text = || std::str::from_utf8(bytes).map(|text| text.trim_start_matches('\u{feff}')).map_err(|error| fault(name, error));
        match extension.as_str() {
            "csv" => csv::v_rfc4180::any::import(program, bytes).map_err(|error| fault(name, error)),
            "tsv" => tsv::v_iana::any::import(program, bytes).map_err(|error| fault(name, error)),
            "xlsx" => xlsx::v_ecma_376::any::import(program, bytes).map_err(|error| fault(name, error)),
            "zip" => zip::v2_0::any::import(program, bytes).map_err(|error| fault(name, error)),
            "json" => {
                let document = semio_framework_pack_json::from_json_str::<DslValue>(text()?, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| fault(name, error))?;
                import_json_value(program, document).map_err(|error| fault(name, error))
            }
            "txt" | "dsl" => {
                let source = txt::v_utf_8::any::deserialize_bytes(text()?.as_bytes()).map_err(|error| fault(name, error))?;
                import_snapshot(program, &source).map_err(|error| fault(name, error))
            }
            _ => Err(fault(name, "unknown file type")),
        }
    }

    pub fn handle(payload: &ImportProgram, doc: &ArtifactView<'_, ProgramSnapshot>, _cfg: &ConfigView<'_, ArchitectConfig>) -> Result<Emit<ProgramMutation, ArchitectConfigMutation>, Fault> {
        handle_with_view(payload, doc, None)
    }

    /// 🗣️ One undoable edit, plus a notice in the view's language for every skipped row.
    pub fn handle_with_view(payload: &ImportProgram, doc: &ArtifactView<'_, ProgramSnapshot>, view: Option<&ViewModel>) -> Result<Emit<ProgramMutation, ArchitectConfigMutation>, Fault> {
        let bytes = opened_file_bytes(&payload.name, &payload.payload)?;
        let imported = import(doc.snapshot, &payload.name, &bytes)?;
        let notice = view.map(|view| {
            let count = imported.mutations.len();
            let headline = match view.locale {
                semio_plugin::Locale::En => format!("Changes imported: {count}"),
                semio_plugin::Locale::De => format!("Importierte Änderungen: {count}"),
            };
            Effect::Notify { message: super::notice_lines(Some(headline), &imported.diagnostics, view) }
        });
        Ok(Emit { artifact_mutations: imported.mutations, effects: notice.into_iter().collect(), ..Default::default() })
    }
}
