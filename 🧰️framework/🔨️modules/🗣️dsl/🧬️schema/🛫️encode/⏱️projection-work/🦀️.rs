//! ⏱️ Checked work ceilings for borrowing fields at retained ordinal paths.

use super::{DslField, ValueError, projection_path_error};
use semio_framework_value::ValueRefusalKind;

fn overflow() -> ValueError {
    ValueError::literal(ValueRefusalKind::WorkLimit, "field projection work bound overflow")
}

/// 🍃️ Quotes one visit to a field with no child path.
pub fn leaf_projection_work_bound(path: &[usize]) -> Result<u64, ValueError> {
    if path.is_empty() { Ok(1) } else { Err(projection_path_error()) }
}

/// ➕️ Combines the cost of visiting an owner with its child projection.
pub fn add_projection_work_bound(local: u64, nested: Result<u64, ValueError>) -> Result<u64, ValueError> {
    local.checked_add(nested?).ok_or_else(overflow)
}

/// 🔢️ Quotes the visit count through an inclusive ordinal.
pub fn ordinal_projection_work_bound(index: usize, work_per_item: u64) -> Result<u64, ValueError> {
    let count = u64::try_from(index).map_err(|_| overflow())?.checked_add(1).ok_or_else(overflow)?;
    count.checked_mul(work_per_item).ok_or_else(overflow)
}

/// 🧵️ Quotes a sequence header or access through one indexed element.
pub fn sequence_projection_work_bound<T: DslField>(path: &[usize], access_work: u64) -> Result<u64, ValueError> {
    match path.split_first() {
        None => Ok(1),
        Some((_, rest)) => add_projection_work_bound(access_work, T::projection_work_bound(rest)),
    }
}

/// 🔤️ Quotes ranked key access through a sequence element.
pub fn sequence_key_work_bound<T: DslField>(path: &[usize], index: usize, access_work: u64) -> Result<u64, ValueError> {
    let (_, rest) = path.split_first().ok_or_else(projection_path_error)?;
    add_projection_work_bound(access_work, T::projection_key_work_bound(rest, index))
}

/// ⛰️ Selects the highest valid bound across variants, preserving any refusal besides an absent path.
pub fn maximum_projection_work_bound(bounds: impl IntoIterator<Item = Result<u64, ValueError>>) -> Result<u64, ValueError> {
    let missing = projection_path_error();
    let mut maximum = None;
    for bound in bounds {
        match bound {
            Ok(work) => maximum = Some(maximum.map_or(work, |previous: u64| previous.max(work))),
            Err(error) if error == missing => {}
            Err(error) => return Err(error),
        }
    }
    maximum.ok_or(missing)
}
