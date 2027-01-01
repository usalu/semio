//! 🚚️ Carrier edges of the stdio file formats: the one constructor that moves a format between a raw file and its snapshot pack.

use semio_framework_artifact_reference::Dialect;
use semio_os_kernel::io::io_mechanism::{IoEntry, IoEntryDirection, IoRunControl};
use semio_os_kernel::io::io_schema::{Confidence, IoError, IoFidelity, IoOutcome, IoPayload, IoResult, CARRIER_BINARY, CARRIER_TEXT};
use semio_framework_diagnostic::{Diagnostic, FaultCode, FaultScope, Severity, TextSpan};
use semio_framework_value::{ValueError, ValueRefusalKind};

#[path = "🔍️identify/🦀️.rs"]
pub mod identify;
#[path = "🪆️nesting/🦀️.rs"]
mod nesting;
pub use nesting::bounded_nesting;

/// 📏️ Largest file a carrier import accepts unless its codec declares another bound.
pub const DEFAULT_MAXIMUM_BYTES: usize = 256 * 1024 * 1024;

/// 📦️ One snapshot or file plus what was dropped or adjusted to give it.
pub struct Carried<T> {
    pub value: T,
    pub diagnostics: Vec<Diagnostic>,
}

impl<T> Carried<T> {
    /// ✅️ A conversion that dropped nothing.
    pub fn clean(value: T) -> Self {
        Self { value, diagnostics: Vec::new() }
    }
}

/// ⚠️ A warning naming one kind of information a carrier edge dropped or adjusted.
pub fn loss(code: &'static str, message: impl Into<String>) -> Diagnostic {
    Diagnostic { code: FaultCode::new(code), severity: Severity::Warning, span: TextSpan::at(1, 1), message: message.into(), expected: None, scope: FaultScope::default() }
}

/// 🧩️ What one file format states about itself; both carrier edges are built from it.
pub trait CarrierCodec: 'static {
    type Snapshot: pack::snapshot::ArtifactPack;
    const DIALECT: Dialect;
    const CARRIER: Dialect;
    const IMPORT_FIDELITY: IoFidelity;
    const EXPORT_FIDELITY: IoFidelity;
    const MAXIMUM_BYTES: usize = DEFAULT_MAXIMUM_BYTES;
    /// 📥️ Decodes one whole file; refuses truncated or malformed content.
    fn decode(bytes: &[u8]) -> Result<Carried<Self::Snapshot>, String>;
    /// ⏱️ Decodes under the registry's caller control when the format can report progress.
    fn decode_checked(bytes: &[u8], _: &mut IoRunControl<'_, '_>) -> IoResult<Self::Snapshot> {
        let carried = Self::decode(bytes).map_err(|detail| refused(Self::DIALECT, ValueRefusalKind::InvalidValue, detail))?;
        Ok(IoOutcome { value: carried.value, diagnostics: carried.diagnostics })
    }
    /// 📤️ Encodes one whole file.
    fn encode(snapshot: &Self::Snapshot) -> Result<Carried<Vec<u8>>, String>;
}

fn refused(dialect: Dialect, kind: ValueRefusalKind, detail: impl std::fmt::Display) -> IoError {
    IoError::from_value_error(ValueError::new(kind, format!("{}@{}/{}: {detail}", dialect.artifact_kind, dialect.standard.0, dialect.subset.0)))
}

fn sniff<C: CarrierCodec>(payload: &IoPayload) -> Confidence {
    let found = match payload {
        IoPayload::Binary(bytes) if C::CARRIER == CARRIER_BINARY => identify::binary(bytes),
        IoPayload::Text(text) if C::CARRIER == CARRIER_TEXT => identify::text(text),
        _ => None,
    };
    match found {
        Some((dialect, confidence)) if dialect == C::DIALECT => confidence,
        _ => Confidence::None,
    }
}

fn import<C: CarrierCodec>(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
    let bytes = match payload {
        IoPayload::Binary(bytes) => bytes.as_slice(),
        IoPayload::Text(text) if C::CARRIER == CARRIER_TEXT => text.as_bytes(),
        IoPayload::Text(_) => return Err(refused(C::DIALECT, ValueRefusalKind::InvalidValue, "a binary file is required")),
    };
    if bytes.len() > C::MAXIMUM_BYTES {
        return Err(refused(C::DIALECT, ValueRefusalKind::OwnershipLimit, format_args!("{} bytes exceed the limit of {}", bytes.len(), C::MAXIMUM_BYTES)));
    }
    control.checkpoint().map_err(IoError::from_value_error)?;
    let carried = C::decode_checked(bytes, control)?;
    control.checkpoint().map_err(IoError::from_value_error)?;
    let packed = pack::snapshot::ArtifactPack::encode_pack_with(&carried.value, &Default::default()).map_err(|error| refused(C::DIALECT, ValueRefusalKind::OwnershipLimit, format_args!("{error:?}")))?;
    Ok(IoOutcome { value: IoPayload::Binary(packed), diagnostics: carried.diagnostics })
}

fn export<C: CarrierCodec>(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
    let IoPayload::Binary(bytes) = payload else { return Err(refused(C::DIALECT, ValueRefusalKind::InvalidValue, "a binary snapshot pack is required")) };
    control.checkpoint().map_err(IoError::from_value_error)?;
    let snapshot = <C::Snapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| refused(C::DIALECT, ValueRefusalKind::InvalidValue, format_args!("{error:?}")))?;
    control.checkpoint().map_err(IoError::from_value_error)?;
    let carried = C::encode(&snapshot).map_err(|detail| refused(C::DIALECT, ValueRefusalKind::InvalidValue, detail))?;
    control.checkpoint().map_err(IoError::from_value_error)?;
    let value = if C::CARRIER == CARRIER_TEXT {
        IoPayload::Text(String::from_utf8(carried.value).map_err(|_| refused(C::DIALECT, ValueRefusalKind::InvalidValue, "the encoder wrote text that is not UTF-8"))?)
    } else {
        IoPayload::Binary(carried.value)
    };
    Ok(IoOutcome { value, diagnostics: carried.diagnostics })
}

/// 📥️ The edge from the carrier into the format.
pub fn import_entry<C: CarrierCodec>() -> IoEntry {
    IoEntry { owned_serializer: None, from: C::CARRIER, into: C::DIALECT, fidelity: C::IMPORT_FIDELITY, direction: IoEntryDirection::Import, sniff: Some(sniff::<C>), run: import::<C> }
}

/// 📤️ The edge from the format to its carrier.
pub fn export_entry<C: CarrierCodec>() -> IoEntry {
    IoEntry { owned_serializer: None, from: C::DIALECT, into: C::CARRIER, fidelity: C::EXPORT_FIDELITY, direction: IoEntryDirection::Export, sniff: None, run: export::<C> }
}

/// ↔️ Both carrier edges of one format.
pub fn entries<C: CarrierCodec>() -> [IoEntry; 2] {
    [import_entry::<C>(), export_entry::<C>()]
}

/// 🧪️ The behaviour every carrier codec proves on a real file.
#[cfg(any(test, feature = "testing"))]
pub mod laws {
    use super::*;
    use semio_framework_value::{NativeDecodeControl, NativeEncodeControl};

    /// ▶️ Runs one carrier row, optionally already cancelled.
    pub fn run(entry: &IoEntry, payload: &IoPayload, cancelled: bool) -> IoResult<IoPayload> {
        let mut receive = |_| !cancelled;
        let mut publish = |_| !cancelled;
        let mut decode = NativeDecodeControl::new(isize::MAX as usize, &mut receive);
        let mut encode = NativeEncodeControl::new(isize::MAX as usize, &mut publish);
        let mut control = IoRunControl::new(&mut decode, &mut encode, Default::default());
        (entry.run)(payload, &mut control)
    }

    fn file<C: CarrierCodec>(bytes: &[u8]) -> IoPayload {
        if C::CARRIER == CARRIER_TEXT { IoPayload::Text(String::from_utf8(bytes.to_vec()).expect("text carrier sample is UTF-8")) } else { IoPayload::Binary(bytes.to_vec()) }
    }

    fn octets(payload: &IoPayload) -> &[u8] {
        match payload {
            IoPayload::Binary(bytes) => bytes,
            IoPayload::Text(text) => text.as_bytes(),
        }
    }

    /// 🔁️ Proves identification, the declared fidelities of both rows, refusal of each `truncated` length, the size bound and
    /// cancellation; returns the written file for a third-party reader.
    pub fn round_trip<C: CarrierCodec>(bytes: &[u8], truncated: &[usize]) -> Vec<u8> {
        let [import, export] = entries::<C>();
        let input = file::<C>(bytes);
        assert_ne!(import.sniff.expect("import rows sniff")(&input), Confidence::None, "the sample is not identified");
        let snapshot = run(&import, &input, false).expect("the sample decodes").value;
        let written = run(&export, &snapshot, false).expect("the snapshot encodes").value;
        let again = run(&import, &written, false).expect("the written file decodes").value;
        if C::EXPORT_FIDELITY == IoFidelity::Exact {
            assert!(again == snapshot, "importing the export does not restore an equal snapshot");
        }
        if C::IMPORT_FIDELITY == IoFidelity::Exact {
            assert!(octets(&written) == bytes, "exporting the import does not restore the file");
        }
        if matches!(C::IMPORT_FIDELITY, IoFidelity::Exact | IoFidelity::Canonical) {
            let twice = run(&export, &again, false).expect("the normal form encodes").value;
            assert!(twice == written, "the normal form is not stable");
        }
        for &length in truncated {
            let cut = &bytes[..length];
            if C::CARRIER == CARRIER_TEXT && std::str::from_utf8(cut).is_err() {
                continue;
            }
            assert!(run(&import, &file::<C>(cut), false).is_err(), "a file cut to {length} of {} bytes is accepted", bytes.len());
        }
        assert!(run(&import, &input, true).is_err(), "cancellation is ignored");
        octets(&written).to_vec()
    }
}

/// 🧱️ The `&'static` carrier rows of one format artifact, one pair per codec, built once per call site.
#[macro_export]
macro_rules! carrier_io_entries {
    ($($codec:ty),+ $(,)?) => {{
        static ENTRIES: std::sync::OnceLock<Vec<$crate::kernel::io::io_mechanism::IoEntry>> = std::sync::OnceLock::new();
        ENTRIES.get_or_init(|| [$($crate::carrier::entries::<$codec>()),+].into_iter().flatten().collect()).as_slice()
    }};
}

#[cfg(test)]
#[path = "🧪️tests/🔬️identify/🦀️.rs"]
mod identify_tests;
