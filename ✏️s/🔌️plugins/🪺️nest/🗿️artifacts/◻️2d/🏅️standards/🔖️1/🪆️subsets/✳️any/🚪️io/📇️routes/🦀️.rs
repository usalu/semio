//! 📇️ The foreign-format routes of `s.nest.nest2d`: SVG, DXF and CSV in and out. The nesting report has no route: it
//! needs an explicit language, so callers use `interchange::report_json` and `interchange::report_text`.

use super::interchange::assembly::{ImportOptions, Imported};
use super::interchange::error::{InterchangeError, Language};
use super::interchange::{csv_export, csv_import, dxf_export, dxf_import, svg_export, svg_import};
use crate::Nest2dSnapshot as Snapshot;
use semio_framework::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_diagnostic::{Diagnostic, FaultCode, FaultScope, Severity, TextSpan};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, ArchiveChildren, Deserializer, IoEntry, IoRunControl, Serializer};
use std::sync::OnceLock;

/// 🏷️ The native dialect every route starts from or ends in.
pub const NATIVE: Dialect = Dialect { artifact_kind: "s.nest.nest2d", standard: StandardId("1"), subset: SubsetId::ANY };

fn refusal(error: InterchangeError) -> IoError {
    IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, error.to_string()))
}

fn read(payload: &IoPayload, control: &mut IoRunControl<'_, '_>, import: fn(&[u8], &ImportOptions, super::interchange::error::Watch<'_>) -> Result<Imported, InterchangeError>) -> IoResult<Snapshot> {
    let bytes = match payload {
        IoPayload::Binary(bytes) => bytes.as_slice(),
        IoPayload::Text(text) => text.as_bytes(),
    };
    let imported = import(bytes, &ImportOptions::default(), &mut |_, _| control.checkpoint().is_ok()).map_err(refusal)?;
    let diagnostics = imported
        .warnings
        .iter()
        .map(|warning| Diagnostic { code: FaultCode::new("interchange.warning"), severity: Severity::Warning, span: TextSpan::at(1, 1), message: format!("{} / {}", warning.localized(Language::En), warning.localized(Language::De)), expected: None, scope: FaultScope::default() })
        .collect();
    Ok(IoOutcome { value: imported.into_snapshot(), diagnostics })
}

fn write(snapshot: &Snapshot, control: &mut IoRunControl<'_, '_>, export: fn(&Snapshot) -> String) -> IoResult<IoPayload> {
    control.checkpoint().map_err(IoError::from_value_error)?;
    Ok(IoOutcome::clean(IoPayload::Text(export(snapshot))))
}

macro_rules! route {
    ($name:ident, $kind:literal, $standard:literal, $import:path, $export:path) => {
        /// 🔀️ One foreign format of the document.
        pub struct $name;

        impl Serializer<Snapshot> for $name {
            const INTO: Dialect = Dialect { artifact_kind: $kind, standard: StandardId($standard), subset: SubsetId::ANY };
            const FIDELITY: IoFidelity = IoFidelity::Lossy;
            async fn serialize(from: &Snapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
                write(from, control, $export)
            }
        }

        impl Deserializer<Snapshot> for $name {
            const FROM: Dialect = Dialect { artifact_kind: $kind, standard: StandardId($standard), subset: SubsetId::ANY };
            const FIDELITY: IoFidelity = IoFidelity::Lossy;
            async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<Snapshot> {
                read(payload, control, $import)
            }
        }
    };
}

route!(SvgFormat, "s.stdio.svg", "1.1", svg_import::deserialize_bytes, svg_export::serialize);
route!(DxfFormat, "s.stdio.dxf", "r12", dxf_import::deserialize_bytes, dxf_export::serialize);
route!(CsvFormat, "s.stdio.csv", "rfc4180", csv_import::deserialize_bytes, csv_export::serialize);

/// 🧾️ The routes this subset owns, built once.
pub fn entries() -> &'static [IoEntry] {
    static ENTRIES: OnceLock<Vec<IoEntry>> = OnceLock::new();
    ENTRIES
        .get_or_init(|| {
            vec![
                serializer_entry::<Snapshot, SvgFormat>(NATIVE),
                deserializer_entry::<Snapshot, SvgFormat>(NATIVE),
                serializer_entry::<Snapshot, DxfFormat>(NATIVE),
                deserializer_entry::<Snapshot, DxfFormat>(NATIVE),
                serializer_entry::<Snapshot, CsvFormat>(NATIVE),
                deserializer_entry::<Snapshot, CsvFormat>(NATIVE),
            ]
        })
        .as_slice()
}
