//! 📤️ Files in and out of every norm editor: the inputs as JSON, CSV, TSV and XLSX in both directions and the verification report as DOCX and PDF. The formats live in the norm exchange crate, driven by each norm's snapshot schema.

use super::*;
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_plugin::Effect;
use semio_s_plugin_norm_exchange::{plan_import, read_inputs, verification_report, write_inputs, write_report, Change, ExchangeFile, InputFormat, Locale, ReportFormat, Schema};

/// 🔤️ The string argument `key` of an action, empty when absent.
pub fn text_arg(args: Option<&DslValue>, key: &str) -> String {
    args.and_then(|value| value.get(key)).and_then(DslValue::as_str).unwrap_or_default().to_string()
}

/// 📏️ The largest import file: as a base64 data url it stays below [`NORM_RETAINED_RAW_BYTES`].
pub const NORM_IMPORT_FILE_BYTES: u32 = 262_144;

/// 🔖️ The file-open request id the shell echoes back on `importFile`.
pub const NORM_IMPORT_REQUEST: u64 = 2_301;

/// 📁️ What the file picker and a drop accept.
pub const NORM_IMPORT_EXTENSIONS: [&str; 4] = [".json", ".csv", ".tsv", ".xlsx"];

/// 🧾️ The native record file of a norm that has one (VDI 3805), beside the shared input formats.
#[derive(Debug)]
pub struct NormRecordCodec<S> {
    pub extension: &'static str,
    pub mime: &'static str,
    pub label: &'static str,
    /// 📤️ The record file of a document.
    pub write: fn(&S) -> Vec<u8>,
    /// 📥️ The document a record file leads to, starting from the current one.
    pub read: fn(&S, &[u8]) -> Result<S, String>,
}

/// 📁️ What the file picker and a drop of `A` accept.
pub fn import_extensions<A: NormRetainedEditor>() -> Vec<String> {
    NORM_IMPORT_EXTENSIONS.iter().map(|extension| extension.to_string()).chain(A::record_codec().map(|codec| format!(".{}", codec.extension))).collect()
}

/// 🔤️ The format choices of the input export of `A`, value and label.
pub fn export_choices<A: NormRetainedEditor>() -> Vec<(&'static str, &'static str)> {
    [("json", "JSON"), ("csv", "CSV"), ("tsv", "TSV"), ("xlsx", "XLSX")].into_iter().chain(A::record_codec().map(|codec| (codec.extension, codec.label))).collect()
}

/// 🔎️ The record codec of `A` that a file name or format choice names.
fn record_codec_of<A: NormRetainedEditor>(name: &str) -> Option<NormRecordCodec<A::Snapshot>> {
    let extension = name.rsplit('.').next().unwrap_or(name).to_ascii_lowercase();
    A::record_codec().filter(|codec| codec.extension == extension)
}

/// 🧾️ What an exchange command of one editor emits.
pub type NormExchangeResult<A> = NormRetainedCommandResult<<A as semio_plugin::ArtifactEditor>::Mutation>;

fn fault(code: &'static str, message: impl Into<String>) -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), message.into())
}

/// 🏷️ The norm code of a document schema, `en1990` of `semio.norm.en1990/v1`.
pub fn norm_code(document_schema: &str) -> &str {
    let name = document_schema.strip_prefix("semio.norm.").unwrap_or(document_schema);
    name.split('/').next().unwrap_or(name)
}

fn schema<A: NormRetainedEditor>() -> Result<Schema, Fault> {
    Schema::parse(A::INPUT_SCHEMA).map_err(|error| fault("norm.exchange.schema", error.to_string()))
}

fn download(file: ExchangeFile) -> Effect {
    let (data, encoding) = match String::from_utf8(file.bytes) {
        Ok(text) => (text, None),
        Err(error) => (semio_framework_io_base64::base64_standard_encode(error.as_bytes()), Some("base64".to_string())),
    };
    Effect::DownloadMediaExport { filename: file.name, mime_type: file.mime.to_string(), data, encoding }
}

fn emit<M>(effects: Vec<Effect>) -> Emit<M, NoConfigMutation, semio_plugin::NoDraftMutation> {
    Emit { effects, ..Default::default() }
}

/// 📤️ Downloads the inputs of `snapshot` in `format`.
pub fn export_inputs<A: NormRetainedEditor>(snapshot: &A::Snapshot, format: &str) -> NormExchangeResult<A>
where
    A::Snapshot: ToValue,
{
    if let Some(codec) = record_codec_of::<A>(format) {
        let file = ExchangeFile { name: format!("{}-records.{}", norm_code(A::DOCUMENT_SCHEMA), codec.extension), mime: codec.mime, bytes: (codec.write)(snapshot) };
        let complete = (codec.read)(snapshot, &file.bytes).is_ok_and(|back| back.to_value() == snapshot.to_value());
        let mut effects = vec![download(file)];
        if !complete {
            effects.push(Effect::Notify { message: format!("The {0} file does not hold every field of this document. / Die {0}-Datei enthält nicht jedes Feld dieses Dokuments.", codec.label) });
        }
        return Ok(emit(effects));
    }
    let format = InputFormat::of_name(format).ok_or_else(|| fault("norm.exchange.format", format!("'{format}' is not an input format")))?;
    let file = write_inputs(&snapshot.to_value(), &schema::<A>()?, format, &format!("{}-inputs", norm_code(A::DOCUMENT_SCHEMA))).map_err(|error| fault("norm.exchange.write", error.to_string()))?;
    Ok(emit(vec![download(file)]))
}

/// 📑️ Downloads the verification report of `snapshot` in `format`, written in `locale`.
pub fn export_report<A: NormRetainedEditor>(snapshot: &A::Snapshot, format: &str, locale: &str) -> NormExchangeResult<A>
where
    A::Snapshot: ToValue,
{
    let format = ReportFormat::of_name(format).ok_or_else(|| fault("norm.exchange.format", format!("'{format}' is not a report format")))?;
    let locale = match locale {
        "en" => Locale::En,
        "de" => Locale::De,
        other => return Err(fault("norm.exchange.locale", format!("'{other}' is not a report language"))),
    };
    let code = norm_code(A::DOCUMENT_SCHEMA);
    let checks = <A::Family as semio_s_plugin_norm_compliance::NormFamily>::live_report(snapshot, &semio_s_plugin_norm_compliance::LiveRequest::instance(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never()));
    let report = verification_report(&code.to_uppercase(), &checks, &snapshot.to_value(), &schema::<A>()?, locale, &|quantity| format_quantity(quantity));
    let (file, spelled) = write_report(&report, format, &format!("{code}-report")).map_err(|error| fault("norm.exchange.write", error.to_string()))?;
    let mut effects = vec![download(file)];
    if spelled > 0 {
        effects.push(Effect::Notify {
            message: match locale {
                Locale::De => format!("{spelled} Zeichen sind im PDF in ASCII ausgeschrieben; das DOCX behält sie."),
                _ => format!("{spelled} symbols are spelled out in ASCII in the PDF; the DOCX keeps them."),
            },
        });
    }
    Ok(emit(effects))
}

/// 📂️ Asks the shell for a file to import.
pub fn request_import<A: NormRetainedEditor>() -> NormExchangeResult<A> {
    Ok(emit(vec![Effect::RequestFileOpen {
        max_file_bytes: Some(NORM_IMPORT_FILE_BYTES),
        req: semio_plugin::RequestId(NORM_IMPORT_REQUEST),
        accept: import_extensions::<A>().join(","),
        read_as: Some("dataUrl".into()),
        import_action: "importFile".into(),
        multiple: false,
        args: None,
    }]))
}

fn opened_bytes(payload: &str) -> Result<Vec<u8>, Fault> {
    let Some(rest) = payload.strip_prefix("data:") else { return Ok(payload.as_bytes().to_vec()) };
    let (header, body) = rest.split_once(',').ok_or_else(|| fault("norm.exchange.read", "data url without a payload"))?;
    if header.ends_with(";base64") {
        semio_framework_io_base64::base64_standard_decode(body.trim().as_bytes()).map_err(|error| fault("norm.exchange.read", error.to_string()))
    } else {
        Ok(body.as_bytes().to_vec())
    }
}

/// 🧭️ The mutations that turn `current` into the inputs of the file `name`, or why they cannot.
pub fn import_mutations<A: NormRetainedEditor>(current: &A::Snapshot, name: &str, bytes: &[u8]) -> Result<Vec<A::Mutation>, Fault>
where
    A::Snapshot: Clone + PartialEq + ToValue + FromValue,
    A::Mutation: protocol::ColdMutation<A::Snapshot>,
{
    let imported = match record_codec_of::<A>(name) {
        Some(codec) => (codec.read)(current, bytes).map_err(|error| fault("norm.exchange.read", format!("{name}: {error}")))?,
        None => {
            let format = InputFormat::of_name(name).ok_or_else(|| fault("norm.exchange.format", format!("'{name}' is not a file this norm imports")))?;
            let value = read_inputs(bytes, &schema::<A>()?, format).map_err(|error| fault("norm.exchange.read", error.to_string()))?;
            A::Snapshot::from_value(&value).map_err(|error| fault("norm.exchange.read", format!("{name}: {error}")))?
        }
    };
    let plan = plan_import(current, &imported, |document: &A::Snapshot, change: &Change| {
        let edit = match change.clone() {
            Change::Set { path, value } => NormEdit::SetField { path, value },
            Change::Insert { path, index, value } => NormEdit::InsertItem { path, index, value: Some(value) },
            Change::Remove { path, index } => NormEdit::RemoveItem { path, index },
        };
        let mutations = A::inspector_resolve(document, &edit)?;
        let mut next = document.clone();
        for mutation in &mutations {
            let raised = <A::Mutation as protocol::ColdMutation<A::Snapshot>>::diff(mutation, &next);
            next = protocol::apply_diff_cold(raised.diff(), &next).map_err(|error| format!("{error:?}"))?;
        }
        Ok((mutations, next))
    });
    if !plan.unreached.is_empty() {
        return Err(fault("norm.exchange.unreached", format!("{name}: {}", plan.unreached.join("; "))));
    }
    Ok(plan.mutations)
}

/// 📥️ Imports the opened file as one undoable edit; nothing changes when any field of it cannot be reached.
pub fn import_file<A: NormRetainedEditor>(current: &A::Snapshot, name: &str, payload: &str) -> NormExchangeResult<A>
where
    A::Snapshot: Clone + PartialEq + ToValue + FromValue,
    A::Mutation: protocol::ColdMutation<A::Snapshot>,
{
    Ok(Emit { artifact_mutations: import_mutations::<A>(current, name, &opened_bytes(payload)?)?, ..Default::default() })
}

/// 🧱️ Declares the four exchange command modules of an editor in the invoking module (`export_inputs`, `export_report`, `request_import`, `import_file`).
#[macro_export]
macro_rules! norm_exchange_commands {
    ($app:ty) => {
        pub mod export_inputs {
            #[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
            #[dsl(keyword = "export-inputs")]
            pub struct ExportInputs {
                pub format: String,
            }
            pub fn handle(payload: &ExportInputs, doc: &semio_plugin::ArtifactView<'_, <$app as semio_plugin::ArtifactEditor>::Snapshot>, _cfg: &semio_plugin::ConfigView<'_, semio_plugin::NoConfig>) -> Result<semio_plugin::Emit<<$app as semio_plugin::ArtifactEditor>::Mutation, semio_plugin::NoConfigMutation>, semio_plugin::Fault> {
                $crate::export_inputs::<$app>(doc.snapshot, &payload.format)
            }
        }
        pub mod export_report {
            #[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
            #[dsl(keyword = "export-report")]
            pub struct ExportReport {
                pub format: String,
                pub locale: String,
            }
            pub fn handle(payload: &ExportReport, doc: &semio_plugin::ArtifactView<'_, <$app as semio_plugin::ArtifactEditor>::Snapshot>, _cfg: &semio_plugin::ConfigView<'_, semio_plugin::NoConfig>) -> Result<semio_plugin::Emit<<$app as semio_plugin::ArtifactEditor>::Mutation, semio_plugin::NoConfigMutation>, semio_plugin::Fault> {
                $crate::export_report::<$app>(doc.snapshot, &payload.format, &payload.locale)
            }
        }
        pub mod request_import {
            #[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
            #[dsl(keyword = "request-import")]
            pub struct RequestImport {}
            pub fn handle(_payload: &RequestImport, _doc: &semio_plugin::ArtifactView<'_, <$app as semio_plugin::ArtifactEditor>::Snapshot>, _cfg: &semio_plugin::ConfigView<'_, semio_plugin::NoConfig>) -> Result<semio_plugin::Emit<<$app as semio_plugin::ArtifactEditor>::Mutation, semio_plugin::NoConfigMutation>, semio_plugin::Fault> {
                $crate::request_import::<$app>()
            }
        }
        pub mod import_file {
            #[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
            #[dsl(keyword = "import-file")]
            pub struct ImportFile {
                pub name: String,
                pub payload: String,
            }
            pub fn handle(payload: &ImportFile, doc: &semio_plugin::ArtifactView<'_, <$app as semio_plugin::ArtifactEditor>::Snapshot>, _cfg: &semio_plugin::ConfigView<'_, semio_plugin::NoConfig>) -> Result<semio_plugin::Emit<<$app as semio_plugin::ArtifactEditor>::Mutation, semio_plugin::NoConfigMutation>, semio_plugin::Fault> {
                $crate::import_file::<$app>(doc.snapshot, &payload.name, &payload.payload)
            }
        }
    };
}

/// 🧱️ Adds the four exchange actions, with their argument forms and English and German texts, to an editor builder.
#[macro_export]
macro_rules! norm_exchange_actions {
    ($builder:expr, $app:ty) => {
        $builder
            .command(semio_plugin::CommandDefinition::new_catalog("exportInputs", semio_ui_locale::LocalizedLabel::native("Export Inputs", "Eingaben exportieren"), "transfer", semio_plugin::ActionKind::View).with_args(vec![semio_plugin::ActionArgDef::select(
                "format",
                semio_ui_locale::LocalizedLabel::native("Format", "Format"),
                $crate::export_choices::<$app>().into_iter().map(|(value, label)| semio_plugin::ActionArgOption::new(value, semio_ui_locale::LocalizedLabel::data(label))).collect(),
            )
            .required()]))
            .action_interactive_job("exportInputs", semio_plugin::InteractiveJobClassification::Migrated)
            .action_describe("exportInputs", semio_ui_locale::LocalizedLabel::native("Downloads the inputs of the document as a data file; the document is not changed.", "Lädt die Eingaben des Dokuments als Datendatei herunter; das Dokument ändert sich nicht."))
            .command(semio_plugin::CommandDefinition::new_catalog("exportReport", semio_ui_locale::LocalizedLabel::native("Export Verification Report", "Nachweisbericht exportieren"), "transfer", semio_plugin::ActionKind::View).with_args(vec![
                semio_plugin::ActionArgDef::select("format", semio_ui_locale::LocalizedLabel::native("Format", "Format"), [("docx", "DOCX"), ("pdf", "PDF")].into_iter().map(|(value, label)| semio_plugin::ActionArgOption::new(value, semio_ui_locale::LocalizedLabel::data(label))).collect()).required(),
                semio_plugin::ActionArgDef::select("locale", semio_ui_locale::LocalizedLabel::native("Language", "Sprache"), vec![semio_plugin::ActionArgOption::new("en", semio_ui_locale::LocalizedLabel::data("English")), semio_plugin::ActionArgOption::new("de", semio_ui_locale::LocalizedLabel::data("Deutsch"))]).required(),
            ]))
            .action_interactive_job("exportReport", semio_plugin::InteractiveJobClassification::Migrated)
            .action_describe("exportReport", semio_ui_locale::LocalizedLabel::native("Downloads inputs, results, governing check and clause references as a report; the document is not changed.", "Lädt Eingaben, Ergebnisse, maßgebenden Nachweis und Normabschnitte als Bericht herunter; das Dokument ändert sich nicht."))
            .command(semio_plugin::CommandDefinition::new_catalog("requestImport", semio_ui_locale::LocalizedLabel::native("Import Inputs", "Eingaben importieren"), "transfer", semio_plugin::ActionKind::View))
            .action_interactive_job("requestImport", semio_plugin::InteractiveJobClassification::Migrated)
            .action_describe("requestImport", semio_ui_locale::LocalizedLabel::native("Opens a JSON, CSV, TSV, XLSX or native record file of the norm and imports its inputs.", "Öffnet eine JSON-, CSV-, TSV-, XLSX- oder native Satzdatei der Norm und importiert ihre Eingaben."))
            .command(semio_plugin::CommandDefinition::bounded_catalog("importFile", semio_ui_locale::LocalizedLabel::native("Import Input File", "Eingabedatei importieren"), "transfer", semio_plugin::ActionKind::Mutation).with_in_palette(false))
            .command_args("importFile", semio_plugin::ActionArgDef::file_drop(&$crate::import_extensions::<$app>().iter().map(String::as_str).collect::<Vec<_>>(), $crate::NORM_IMPORT_FILE_BYTES))
            .action_interactive_job("importFile", semio_plugin::InteractiveJobClassification::Migrated)
            .action_describe("importFile", semio_ui_locale::LocalizedLabel::native("Replaces the inputs with those of an imported file as one undoable edit; nothing changes when a field cannot be set.", "Ersetzt die Eingaben durch die einer importierten Datei als eine rückgängig machbare Änderung; lässt sich ein Feld nicht setzen, ändert sich nichts."))
    };
}

#[cfg(any(test, feature = "compliance-testing"))]
#[path = "🧪️tests/🤝️acceptance/🦀️.rs"]
mod acceptance;
#[cfg(any(test, feature = "compliance-testing"))]
pub use acceptance::assert_exchange;

/// 🧪️ Declares the exchange law test of one norm editor: `decode` reads the DSL text of its examples.
#[macro_export]
macro_rules! norm_exchange_acceptance {
    ($app:ty, decode = $decode:path) => {
        #[test]
        fn exchange_law_holds_on_every_example() {
            $crate::assert_exchange::<$app>($decode);
        }
    };
}
