"""Writes the sequence tsv and xlsx leaves (run once from the repo root)."""
import pathlib
base = pathlib.Path("✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io")
specs = [
    ("tsv", "📑️tsv/🔖️iana", "Tsv", "TsvSnapshot", "s.stdio.tsv", "iana", "semio_s_artifact_stdio_tsv::TsvSnapshot", "tsv_of(&fixture)"),
    ("xlsx", "📕️xlsx/🔖️ecma-376", "Xlsx", "XlsxSnapshot", "s.stdio.xlsx", "ecma-376", "semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot", 'xlsx_of(&fixture).map_err(|error| IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, format!("SequenceIntoXlsx: {error}"))))?'),
]
head = "use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};\nuse {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};\nuse semio_framework_value::{ValueError, ValueRefusalKind};\n"
for ext, folder, name, snap, kind, standard, path, call in specs:
    dialect = f'pub const {ext.upper()}_DIALECT: Dialect = Dialect {{ artifact_kind: "{kind}", standard: StandardId("{standard}"), subset: SubsetId::ANY }};\n'
    imp = f'''//! 🚪️ sequence <- {ext}. Reads the step table through the stdio {ext} snapshot; anything it cannot hold is a warning.

use crate::standards::v1::subsets::any::io::exchange::{{diagnostics, host_of_{ext}}};
use crate::SequenceSnapshot;
use semio_os_kernel::io::io_mechanism::Deserializer;
{head}use {path};

{dialect}
pub struct {name}IntoSequence;

impl Deserializer<SequenceSnapshot> for {name}IntoSequence {{
    const FROM: Dialect = {ext.upper()}_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<SequenceSnapshot> {{
        let IoPayload::Binary(bytes) = payload else {{
            return Err(IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, "{name}IntoSequence: expected a binary {ext} payload".to_string())));
        }};
        let table = <{snap} as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| IoError::from_value_error(match error.into_value_error() {{ Ok(error) => error.under("{name}IntoSequence"), Err(error) => ValueError::new(ValueRefusalKind::InvariantViolated, format!("{name}IntoSequence: in-memory decode reported a transport failure: {{error}}")) }}))?;
        let (host, losses) = host_of_{ext}(&table).map_err(|error| IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, format!("{name}IntoSequence: {{error}}"))))?;
        let mut outcome = IoOutcome::clean(SequenceSnapshot::from_host_snapshot(host));
        outcome.diagnostics = diagnostics(&losses);
        Ok(outcome)
    }}
}}
'''
    exp = f'''//! 🚪️ sequence -> {ext}. One step table row per step through the stdio {ext} snapshot; anything it cannot hold is a warning.

use crate::standards::v1::subsets::any::io::exchange::{{diagnostics, {ext}_of}};
use crate::SequenceSnapshot;
use semio_os_kernel::io::io_mechanism::{{ArchiveChildren, Serializer}};
{head}use {path};

{dialect}
pub struct SequenceInto{name};

impl Serializer<SequenceSnapshot> for SequenceInto{name} {{
    const INTO: Dialect = {ext.upper()}_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &SequenceSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {{
        let fixture = from.try_to_host_snapshot().map_err(|error| IoError::from_value_error(ValueError::new(ValueRefusalKind::UnsupportedOwner, format!("SequenceInto{name}: {{error}}"))))?;
        let (table, losses) = {call};
        let mut outcome = IoOutcome::clean(IoPayload::Binary(<{snap} as pack::snapshot::ArtifactPack>::encode_pack(&table)));
        outcome.diagnostics = diagnostics(&losses);
        Ok(outcome)
    }}
}}
'''
    for side, source in (("📥️import/🧩️deserializers", imp), ("📤️export/🧵️serializers", exp)):
        directory = base / side / "🗿️artifacts" / folder / "✳️any"
        directory.mkdir(parents=True, exist_ok=True)
        (directory / "🦀️.rs").write_text(source)
        (directory / "🟦️.ts").write_text("export {};\n")

# existing csv leaves move onto the shared step table
for side, direction in (("📥️import/🧩️deserializers", "import"), ("📤️export/🧵️serializers", "export")):
    path = base / side / "🗿️artifacts/📊️csv/🔖️rfc4180/✳️any/🦀️.rs"
    source = path.read_text()
    start = source.index("        let csv = <CsvSnapshot") if direction == "import" else source.index("        let records = fixture")
    end = source.index("\n    }\n}", start)
    if direction == "import":
        body = source[start:source.index("\n        let steps = csv", start)]
        body += '''
        let (host, losses) = host_of_csv(&csv).map_err(|error| IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, format!("CsvIntoSequence: {error}"))))?;
        let mut outcome = IoOutcome::clean(SequenceSnapshot::from_host_snapshot(host));
        outcome.diagnostics = diagnostics(&losses);
        Ok(outcome)'''
        source = source[:start] + body + source[end:]
        source = source.replace("        let _ = STDIO_CSV_DOCUMENT_SCHEMA;\n", "")
        source = source.replace("use crate::{SequenceHostSnapshot, SequenceSnapshot, SequenceStep, StepParams, SEQUENCE_DOCUMENT_SCHEMA};", "use crate::standards::v1::subsets::any::io::exchange::{diagnostics, host_of_csv};\nuse crate::SequenceSnapshot;")
        source = source.replace("{CsvSnapshot, STDIO_CSV_DOCUMENT_SCHEMA}", "CsvSnapshot")
        doc = "//! 🚪️ sequence <- csv. Reads the step table through the stdio csv snapshot; anything it cannot hold is a warning.\n\n"
    else:
        source = source[:start] + '''        let (csv, losses) = csv_of(&fixture);
        let mut outcome = IoOutcome::clean(IoPayload::Binary(<CsvSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&csv)));
        outcome.diagnostics = diagnostics(&losses);
        Ok(outcome)''' + source[end:]
        source = source.replace("use semio_s_artifact_stdio_csv::schema::snapshot::{CsvField, CsvRecord};\n", "use crate::standards::v1::subsets::any::io::exchange::{csv_of, diagnostics};\n")
        source = source.replace("{CsvSnapshot, STDIO_CSV_DOCUMENT_SCHEMA}", "CsvSnapshot")
        doc = "//! 🚪️ sequence -> csv. One step table row per step through the stdio csv snapshot; anything it cannot hold is a warning.\n\n"
    path.write_text(doc + source[source.index("use "):])
