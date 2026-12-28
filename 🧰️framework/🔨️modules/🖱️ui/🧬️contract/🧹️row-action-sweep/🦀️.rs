//! 🧹️ One dispatch for a drag across several rows' toggle actions, the same rule React applies.
//! @see ./🧬️schema/🔣️.json

use semio_framework_value::DslValue;

/// 🧹️ Joins the argument objects of the swept row targets: lists are concatenated without repeats, every other member must
/// be equal in all of them. `None` when there is no row or the rows cannot be one dispatch.
pub fn merge_swept_args(rows: &[DslValue]) -> Option<DslValue> {
    let first = rows.first()?.as_object()?;
    if rows.iter().any(|row| row.as_object().is_none_or(|entries| entries.len() != first.len())) {
        return None;
    }
    let mut merged = Vec::with_capacity(first.len());
    for (key, value) in first {
        let values = rows.iter().map(|row| row.get(key)).collect::<Option<Vec<_>>>()?;
        let joined = if value.as_array().is_some() {
            let mut items: Vec<DslValue> = Vec::new();
            for list in values {
                for item in list.as_array()? {
                    if !items.contains(item) {
                        items.push(item.clone());
                    }
                }
            }
            DslValue::Array(items)
        } else if values.iter().all(|other| *other == value) {
            value.clone()
        } else {
            return None;
        };
        merged.push((key.clone(), joined));
    }
    Some(DslValue::object(merged))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
