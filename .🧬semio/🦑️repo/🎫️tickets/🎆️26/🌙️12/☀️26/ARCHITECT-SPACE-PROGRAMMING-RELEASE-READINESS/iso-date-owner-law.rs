#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/📅️iso-date/🦀️.rs"]
mod iso;
use iso::{parse_xlsx_iso_date, XlsxIsoDateError, XlsxIsoEpoch, XlsxIsoValue};
fn main() {
    { let value = parse_xlsx_iso_date("2025-03-04").unwrap(); assert!(matches!(value, XlsxIsoValue::Date(_))); assert!((value.serial(XlsxIsoEpoch::Calendar1900) - 45720f64).abs() < 1e-10); assert!((value.serial(XlsxIsoEpoch::Calendar1904) - 44258f64).abs() < 1e-10); }
    { let value = parse_xlsx_iso_date("2025-03-04T15:06:07.123").unwrap(); assert!(matches!(value, XlsxIsoValue::DateTime { .. })); assert!((value.serial(XlsxIsoEpoch::Calendar1900) - 45720.629249108795f64).abs() < 1e-10); assert!((value.serial(XlsxIsoEpoch::Calendar1904) - 44258.629249108795f64).abs() < 1e-10); }
    { let value = parse_xlsx_iso_date("15:06:07.123").unwrap(); assert!(matches!(value, XlsxIsoValue::Time(_))); assert!((value.serial(XlsxIsoEpoch::Calendar1900) - 0.6292491087962963f64).abs() < 1e-10); assert!((value.serial(XlsxIsoEpoch::Calendar1904) - 0.6292491087962963f64).abs() < 1e-10); }
    { let value = parse_xlsx_iso_date("1900-02-28").unwrap(); assert!(matches!(value, XlsxIsoValue::Date(_))); assert!((value.serial(XlsxIsoEpoch::Calendar1900) - 59f64).abs() < 1e-10); assert!((value.serial(XlsxIsoEpoch::Calendar1904) - -1402f64).abs() < 1e-10); }
    { let value = parse_xlsx_iso_date("1900-03-01").unwrap(); assert!(matches!(value, XlsxIsoValue::Date(_))); assert!((value.serial(XlsxIsoEpoch::Calendar1900) - 61f64).abs() < 1e-10); assert!((value.serial(XlsxIsoEpoch::Calendar1904) - -1401f64).abs() < 1e-10); }
    { let value = parse_xlsx_iso_date("1904-01-01").unwrap(); assert!(matches!(value, XlsxIsoValue::Date(_))); assert!((value.serial(XlsxIsoEpoch::Calendar1900) - 1462f64).abs() < 1e-10); assert!((value.serial(XlsxIsoEpoch::Calendar1904) - 0f64).abs() < 1e-10); }
    { let value = parse_xlsx_iso_date("1899-12-29").unwrap(); assert!(matches!(value, XlsxIsoValue::Date(_))); assert!((value.serial(XlsxIsoEpoch::Calendar1900) - -1f64).abs() < 1e-10); assert!((value.serial(XlsxIsoEpoch::Calendar1904) - -1463f64).abs() < 1e-10); }
    { let value = parse_xlsx_iso_date("2024-02-29").unwrap(); assert!(matches!(value, XlsxIsoValue::Date(_))); assert!((value.serial(XlsxIsoEpoch::Calendar1900) - 45351f64).abs() < 1e-10); assert!((value.serial(XlsxIsoEpoch::Calendar1904) - 43889f64).abs() < 1e-10); }
    assert_eq!(parse_xlsx_iso_date("1900-02-29").unwrap_err(), XlsxIsoDateError::Invalid);
    assert_eq!(parse_xlsx_iso_date("2025-13-01").unwrap_err(), XlsxIsoDateError::Invalid);
    assert_eq!(parse_xlsx_iso_date("0000-01-01").unwrap_err(), XlsxIsoDateError::Invalid);
    assert_eq!(parse_xlsx_iso_date("24:00:00").unwrap_err(), XlsxIsoDateError::Invalid);
    assert_eq!(parse_xlsx_iso_date("2025-03-04T15:06:07Z").unwrap_err(), XlsxIsoDateError::Unsupported);
    assert_eq!(parse_xlsx_iso_date("2025-03-04T15:06:07+02:00").unwrap_err(), XlsxIsoDateError::Unsupported);
    assert_eq!(parse_xlsx_iso_date("15:06:07-01:00").unwrap_err(), XlsxIsoDateError::Unsupported);
    assert_eq!(parse_xlsx_iso_date("2025-03-04T15:06:07.1234567890").unwrap_err(), XlsxIsoDateError::Unsupported);
    assert_eq!(parse_xlsx_iso_date("2025-03-04 15:06:07").unwrap_err(), XlsxIsoDateError::Invalid);
    assert_eq!(parse_xlsx_iso_date("2025-03-04T15:06").unwrap_err(), XlsxIsoDateError::Invalid);
    { let value = parse_xlsx_iso_date("12:34:56.1").unwrap(); assert!(matches!(value, XlsxIsoValue::Time(_))); assert!((value.serial(XlsxIsoEpoch::Calendar1900) - 0.5242604166666667f64).abs() < 1e-10); assert!((value.serial(XlsxIsoEpoch::Calendar1904) - 0.5242604166666667f64).abs() < 1e-10); }
    println!("Checked 19 cases against the live ISO date owner");
}
