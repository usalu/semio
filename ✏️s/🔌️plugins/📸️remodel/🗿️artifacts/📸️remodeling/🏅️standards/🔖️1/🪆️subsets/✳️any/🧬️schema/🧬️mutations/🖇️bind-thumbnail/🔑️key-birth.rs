//! 🔑️ Bounded canonical binding-key birth into original source-admission custody.

use super::THUMBNAIL_RECIPE;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::RetainedCloneSourceAdmission;

/// 🧳️ The original source admission owns the key until publication or paid input return.
pub type ThumbnailKeyAdmission = RetainedCloneSourceAdmission<String, String>;

/// 📏️ Quotes the bounded allocation and original admission slot for a source identity.
pub fn thumbnail_key_birth_demand(source: &str) -> Option<(RetirementDemand, u64)> {
    if source.is_empty() || source.len() > 160 { return None; }
    let digits = if source.len() >= 100 { 3 } else if source.len() >= 10 { 2 } else { 1 };
    let length = digits + 1 + source.len() + THUMBNAIL_RECIPE.len();
    Some((RetirementDemand { copy_bytes: std::mem::size_of::<Option<ThumbnailKeyAdmission>>() + std::mem::size_of::<String>() + length, capacity_bytes: length, depth: 1, ..Default::default() }, 1))
}

/// 🌱️ Births one key into vacant original admission custody; cancellation returns and retires its String through that owner.
/// Keep the current asset source loan alive; the later classifier checks source identity again before commit.
pub fn birth_thumbnail_key_into(source: &str, output: &mut Option<ThumbnailKeyAdmission>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
    if output.is_some() { return Err(ValueError::invariant("thumbnail key admission slot is occupied")); }
    let (demand, work) = thumbnail_key_birth_demand(source).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "thumbnail source identity exceeds its key bound"))?;
    if !effect.funds(demand, work)? { return Ok(None); }
    if effect.actual().is_some() { return Err(ValueError::invariant("thumbnail key allocation marker is occupied")); }
    if !effect.performed(work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "thumbnail key birth lost original Work")); }
    if !source.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b':')) { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "thumbnail source identity contains an invalid byte")); }
    let mut digits = [0u8; 3];
    let mut number = source.len();
    let mut start = digits.len();
    loop { start -= 1; digits[start] = b'0' + (number % 10) as u8; number /= 10; if number == 0 { break; } }
    let mut key = String::new();
    *effect.actual() = Some(0);
    key.try_reserve_exact(demand.capacity_bytes).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "thumbnail key allocation refused"))?;
    let actual = key.capacity();
    *effect.actual() = Some(actual);
    key.push_str(std::str::from_utf8(&digits[start..]).expect("decimal digits are UTF-8"));
    key.push(':');
    key.push_str(source);
    key.push_str(THUMBNAIL_RECIPE);
    *output = Some(ThumbnailKeyAdmission::new(key, ()));
    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: actual, ..Default::default() };
    if actual > effect.grant().maximum_capacity_bytes { return Err(ValueError::invariant("thumbnail key allocation exceeded its grant").with_retained_progress(progress)); }
    Ok(Some(progress))
}
