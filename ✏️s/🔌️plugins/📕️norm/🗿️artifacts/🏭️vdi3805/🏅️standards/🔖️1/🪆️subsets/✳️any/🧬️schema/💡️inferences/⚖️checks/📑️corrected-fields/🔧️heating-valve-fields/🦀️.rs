//! 🔧️ Published Part 2 heating valve base record rules.

use super::CorrectedFields;

pub(super) fn corrected_fields(family: &str, fields: &[String], date: u32) -> Option<CorrectedFields> {
    if family != "700" || date < 202211 {
        return None;
    }
    let field = |position: usize| fields.get(position - 1).map(|value| value.trim()).filter(|value| !value.is_empty());
    let index = field(2).and_then(|value| value.parse::<u32>().ok());
    let mut assessed = vec![(2, index.is_some_and(|index| (1..=99_999).contains(&index)))];
    if let Some(characteristic) = field(36) {
        assessed.push((36, characteristic.parse::<u8>().is_ok_and(|code| (1..=3).contains(&code))));
    }
    assessed.extend([40, 41].map(|position| (position, field(position).is_none())));
    if let Some(glycol) = field(42) {
        assessed.push((42, glycol.parse::<f64>().is_ok_and(|value| (0.0..=100.0).contains(&value))));
    }
    Some(CorrectedFields {
        check_id: "vdi3805.2.record.700",
        correction: "02-0001",
        positions: assessed.iter().map(|(position, _)| *position).collect(),
        invalid: assessed.into_iter().filter_map(|(position, valid)| (!valid).then_some(position)).collect(),
    })
}
