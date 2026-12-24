//! 🚪️ The conversion-graph edges between the text carrier and `s.stdio.idf`, and the snapshot's native packs.
//!
//! Import is canonical (values and comments are kept, whitespace and line layout are normalized); export is exact.
//! No unit or axis is converted: every field is carried as its authored text.
use crate::schema::snapshot::{IdfSnapshot, DOCUMENT_SCHEMA};
use pack::{
    snapshot::{ArtifactNativeSnapshot, ArtifactPack, NativeSnapshotEncoding, NativeSnapshotInput},
    PackError,
};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_diagnostic::{Diagnostic, FaultCode, FaultScope, Severity, TextSpan};
use semio_framework_value::{DslValue, FromValue, NativeEncodeControl, ToValue, ValueError, ValueRefusalKind};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, ArchiveChildren, Deserializer, IoEntry, IoRunControl, Serializer};
use semio_os_kernel::io::io_schema::{Confidence, IoError, IoFidelity, IoOutcome, IoPayload, IoResult, CARRIER_TEXT};
use semio_os_kernel::semio_format::{unwrap_binary, wrap_binary, Component, SemioEnvelope};
use std::sync::OnceLock;

#[path = "📝️text/🦀️.rs"]
pub mod text;

/// 🎯️ The IDF dialect the energy model composes.
pub const IDF_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.idf", standard: StandardId("25.2"), subset: SubsetId("*") };

const SNIFF_BYTES: usize = 64 << 10;
const CLASSES: [&str; 15] = ["Version", "SimulationControl", "Building", "Timestep", "Zone", "GlobalGeometryRules", "Material", "Construction", "BuildingSurface:Detailed", "FenestrationSurface:Detailed", "ScheduleTypeLimits", "Schedule:Compact", "RunPeriod", "Site:Location", "Output:Variable"];

fn invalid(message: impl Into<String>) -> ValueError {
    ValueError::new(ValueRefusalKind::InvalidValue, message.into())
}

fn refused(error: text::IdfError) -> IoError {
    let kind = if error.code == "stdio.idf.cancelled" { ValueRefusalKind::Canceled } else { ValueRefusalKind::InvalidValue };
    IoError::from_value_error(ValueError::new(kind, error.to_string()))
}

fn envelope() -> SemioEnvelope {
    SemioEnvelope::from_envelope_id(DOCUMENT_SCHEMA, Component::Pack, 1).expect("valid authored IDF envelope identity")
}

fn inner(bytes: &[u8]) -> Result<Vec<u8>, ValueError> {
    let (identity, inner) = unwrap_binary(bytes).map_err(|error| error.into_value_error())?;
    if !identity.matches_identity(DOCUMENT_SCHEMA, Component::Pack, 1) {
        return Err(invalid("stdio.idf.pack-identity"));
    }
    Ok(inner.to_vec())
}

//#region 🔖️Native
impl ArtifactPack for IdfSnapshot {
    fn encode_pack_with(&self, options: &pack::record::EncodeOptions) -> Result<Vec<u8>, PackError> {
        Ok(wrap_binary(&envelope(), &self.to_value().encode_pack_with(options)?))
    }
    fn decode_pack_with(bytes: &[u8], options: &pack::record::DecodeOptions) -> Result<Self, PackError> {
        Self::from_value(DslValue::decode_pack_with(&inner(bytes).map_err(PackError::from)?, options)?).map_err(PackError::from)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &pack::record::DecodeOptions) -> Result<Self, PackError> {
        Self::decode_pack_from_source_owned(source, options)
    }
}

impl ArtifactNativeSnapshot for IdfSnapshot {
    fn decode_native_snapshot(payload: NativeSnapshotInput<'_>, control: &mut NativeDecodeControl<'_>) -> Result<Self, ValueError> {
        match payload {
            NativeSnapshotInput::Text(source) => semio_framework_pack_json::from_json_str_controlled(source, semio_framework_pack_json::JsonMemberPolicy::Reject, control),
            NativeSnapshotInput::Binary(bytes) => Self::from_value_controlled(&DslValue::decode_native_snapshot(NativeSnapshotInput::Binary(&inner(bytes)?), control)?, control),
        }
    }
    fn encode_native_snapshot(&self, encoding: NativeSnapshotEncoding, control: &mut NativeEncodeControl<'_>) -> Result<IoPayload, ValueError> {
        match encoding {
            NativeSnapshotEncoding::Text => semio_framework_pack_json::to_json_string_controlled(self, control).map(IoPayload::Text),
            NativeSnapshotEncoding::Binary => match self.to_value_controlled(control)?.encode_native_snapshot(encoding, control)? {
                IoPayload::Binary(body) => Ok(IoPayload::Binary(wrap_binary(&envelope(), &body))),
                IoPayload::Text(_) => Err(invalid("stdio.idf.pack-carrier")),
            },
        }
    }
}
//#endregion 🔖️Native

//#region 🔖️Edges
/// 🔍️ Recognizes IDF text by its object classes within the first 64 KiB.
pub fn sniff_text(source: &str) -> Confidence {
    let mut end = source.len().min(SNIFF_BYTES);
    while !source.is_char_boundary(end) {
        end -= 1;
    }
    let mut head = &source[..end];
    if end < source.len() {
        head = &head[..head.rfind('\n').unwrap_or(0)];
        let mut code_end = 0;
        let mut offset = 0;
        for line in head.split_inclusive('\n') {
            if let Some(at) = line.split('!').next().unwrap_or_default().rfind(';') {
                code_end = offset + at + 1;
            }
            offset += line.len();
        }
        head = &head[..code_end];
    }
    let Ok(snapshot) = text::parse(head, &mut || true) else { return Confidence::None };
    let has = |name: &str| snapshot.objects.iter().any(|object| object.class.value.eq_ignore_ascii_case(name));
    if has(CLASSES[0]) {
        Confidence::High
    } else if CLASSES.iter().any(|name| has(name)) {
        Confidence::Medium
    } else {
        Confidence::None
    }
}

fn version_diagnostics(snapshot: &IdfSnapshot) -> Vec<Diagnostic> {
    snapshot
        .objects
        .iter()
        .filter(|object| object.class.value.eq_ignore_ascii_case("Version"))
        .filter_map(|object| object.fields.first())
        .filter(|field| field.value != "25.2" && !field.value.starts_with("25.2."))
        .map(|field| Diagnostic {
            code: FaultCode::new("stdio.idf.version-mismatch"),
            severity: Severity::Warning,
            span: TextSpan::at(1, 1),
            message: format!("the file declares EnergyPlus {}, fields are read as authored without upgrade to 25.2 | die Datei nennt EnergyPlus {}, die Felder werden unverändert ohne Umstellung auf 25.2 gelesen", field.value, field.value),
            expected: None,
            scope: FaultScope::default(),
        })
        .collect()
}

/// 📥️ Text carrier → `s.stdio.idf`.
pub struct TextIntoIdf;

impl Deserializer<IdfSnapshot> for TextIntoIdf {
    const FROM: Dialect = CARRIER_TEXT;
    const FIDELITY: IoFidelity = IoFidelity::Canonical;
    async fn sniff(payload: &IoPayload) -> Confidence {
        match payload {
            IoPayload::Text(source) => sniff_text(source),
            IoPayload::Binary(_) => Confidence::None,
        }
    }
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<IdfSnapshot> {
        let IoPayload::Text(source) = payload else { return Err(IoError::from_value_error(invalid("stdio.idf.text-carrier-required"))) };
        let snapshot = text::parse(source, &mut || control.checkpoint().is_ok()).map_err(refused)?;
        let diagnostics = version_diagnostics(&snapshot);
        Ok(IoOutcome { value: snapshot, diagnostics })
    }
}

/// 📤️ `s.stdio.idf` → text carrier.
pub struct IdfIntoText;

impl Serializer<IdfSnapshot> for IdfIntoText {
    const INTO: Dialect = CARRIER_TEXT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn serialize(from: &IdfSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let output = text::write(from, &mut || control.checkpoint().is_ok()).map_err(refused)?;
        Ok(IoOutcome::clean(IoPayload::Text(output)))
    }
}

/// 🚪️ The IDF carrier edges.
pub fn io_entries() -> &'static [IoEntry] {
    static ENTRIES: OnceLock<Vec<IoEntry>> = OnceLock::new();
    ENTRIES.get_or_init(|| vec![deserializer_entry::<IdfSnapshot, TextIntoIdf>(IDF_DIALECT), serializer_entry::<IdfSnapshot, IdfIntoText>(IDF_DIALECT)]).as_slice()
}
//#endregion 🔖️Edges

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
