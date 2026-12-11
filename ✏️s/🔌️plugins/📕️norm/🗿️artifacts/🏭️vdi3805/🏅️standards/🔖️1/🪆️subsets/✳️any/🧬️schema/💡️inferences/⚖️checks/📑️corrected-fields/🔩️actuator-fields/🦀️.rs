//! 🔩️ Published description fields for VDI 3805 Blatt 24 actuator records.

use super::CorrectedFields;

/// 📋️ Check the description of each manufacturer-specific index declared by the record.
pub(super) fn corrected_fields(family: &str, fields: &[String], date: u32) -> Option<CorrectedFields> {
    if date < 202010 {
        return None;
    }
    let (check_id, correction, rules): (_, _, &[(usize, usize)]) = match family {
        "710.12" => ("vdi3805.24.record.710.12", "24-0001", &[(4, 11), (5, 12)]),
        "710.02" => ("vdi3805.24.record.710.02", "24-0002", &[(11, 21), (12, 22)]),
        "710.03" => ("vdi3805.24.record.710.03", "24-0003", &[(4, 26), (8, 27), (9, 28), (10, 29), (11, 30), (12, 31)]),
        "710.04" => ("vdi3805.24.record.710.04", "24-0004", &[(4, 10), (5, 11), (9, 12)]),
        _ => return None,
    };
    let field = |position: usize| fields.get(position - 1).map(|value| value.trim());
    let mut result = CorrectedFields { check_id, correction, positions: Vec::new(), invalid: Vec::new() };
    for &(trigger, description) in rules {
        let index = field(trigger).and_then(|value| value.parse::<i64>().ok());
        if index.is_some_and(|value| value > 99) {
            result.positions.push(description);
            if field(description).is_none_or(str::is_empty) {
                result.invalid.push(description);
            }
        }
    }
    (!result.positions.is_empty()).then_some(result)
}
