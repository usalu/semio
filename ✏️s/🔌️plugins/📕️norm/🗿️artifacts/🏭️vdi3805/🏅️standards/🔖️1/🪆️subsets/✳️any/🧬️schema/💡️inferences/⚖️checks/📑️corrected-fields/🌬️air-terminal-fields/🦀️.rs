//! 🌬️ Published field checks for VDI 3805 Blatt 5 air-terminal records.

use super::CorrectedFields;

/// 📏️ Apply the published field formats and values for the selected correction month.
pub(super) fn corrected_fields(family: &str, fields: &[String], date: u32) -> Option<CorrectedFields> {
    let field = |position: usize| fields.get(position - 1).map(|value| value.trim());
    let integer = |position| field(position).and_then(|value| value.parse::<i32>().ok());
    let number = |position| field(position).and_then(|value| value.parse::<f64>().ok()).filter(|value| value.is_finite());
    let optional_number = |position| field(position) == Some("") || number(position).is_some();
    let description = |position| field(position).is_some_and(|text| integer(3) != Some(99) || !text.is_empty());
    let (check_id, correction, positions) = match family {
        "710.04" if date >= 202103 => ("vdi3805.5.record.710.04", "05-0003", vec![(3, field(3).is_some_and(|text| text.chars().count() <= 128))]),
        "710.05" if date >= 202103 => ("vdi3805.5.record.710.05", "05-0004", vec![
            (3, matches!(integer(3), Some(1..=4 | 99))), (4, description(4)), (5, optional_number(5)),
            (6, optional_number(6)), (7, optional_number(7)), (8, field(8).is_some()),
        ]),
        "710.06" if date >= 202103 => ("vdi3805.5.record.710.06", "05-0005", vec![
            (3, matches!(integer(3), Some(1..=3))), (4, number(4).is_some_and(|value| value > 0.0)),
            (5, number(5).is_some_and(|value| value > 0.0)),
        ]),
        "710.07" if date >= 202103 => ("vdi3805.5.record.710.07", "05-0006", vec![
            (3, matches!(integer(3), Some(1 | 2 | 99))), (4, description(4)), (5, optional_number(5)),
            (6, optional_number(6)), (7, optional_number(7)),
        ]),
        "710.08" if date >= 202108 => ("vdi3805.5.record.710.08", "05-0015", vec![
            (3, optional_number(3)), (4, optional_number(4)), (5, optional_number(5)), (6, optional_number(6)),
            (8, field(8).is_some_and(|text| matches!(text.split_whitespace().collect::<String>().as_str(), "" | "1/N/PE230V" | "2/N/PE400V" | "3/N/PE400V"))),
            (9, matches!(integer(9), Some(1 | 2))),
        ]),
        "710.81" if date >= 202108 => ("vdi3805.5.record.710.81", "05-0016", vec![
            (3, integer(3).is_some()), (4, field(4).is_some()), (5, optional_number(5)),
            (6, optional_number(6)), (7, optional_number(7)),
        ]),
        _ => return None,
    };
    let checks = [(1, field(1) == Some(family)), (2, integer(2).is_some_and(|index| index > 0))]
        .into_iter().chain(positions);
    Some(CorrectedFields {
        check_id,
        correction,
        positions: checks.clone().map(|(position, _)| position).collect(),
        invalid: checks.filter_map(|(position, valid)| (!valid).then_some(position)).collect(),
    })
}
