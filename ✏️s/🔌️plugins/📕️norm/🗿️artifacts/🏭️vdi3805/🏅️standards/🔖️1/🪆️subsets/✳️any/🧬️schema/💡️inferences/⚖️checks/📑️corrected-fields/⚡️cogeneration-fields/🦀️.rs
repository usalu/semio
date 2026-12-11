//! ⚡️ Published basic-data field rules for the cogeneration product sheet.

use super::CorrectedFields;

pub(super) fn corrected_fields(family: &str, fields: &[String], date: u32) -> Option<CorrectedFields> {
    if family != "700" || date < 201810 {
        return None;
    }
    let field = |position: usize| fields.get(position - 1).map(|value| value.trim()).filter(|value| !value.is_empty());
    let index = field(2).and_then(|value| value.parse::<u32>().ok());
    let (correction, maximum) = if date < 201911 { ("VDI 3805 Blatt 26:2018-10", 9) } else { ("26-0001", 10) };
    let mut assessed = vec![(1, field(1) == Some("700")), (2, index.is_some_and(|index| (1..=99_999).contains(&index)))];
    if let Some(class) = field(26) {
        assessed.push((26, class.parse::<u8>().is_ok_and(|code| (1..=maximum).contains(&code))));
    }
    Some(CorrectedFields {
        check_id: "vdi3805.26.record.700",
        correction,
        positions: assessed.iter().map(|(position, _)| *position).collect(),
        invalid: assessed.into_iter().filter_map(|(position, valid)| (!valid).then_some(position)).collect(),
    })
}
