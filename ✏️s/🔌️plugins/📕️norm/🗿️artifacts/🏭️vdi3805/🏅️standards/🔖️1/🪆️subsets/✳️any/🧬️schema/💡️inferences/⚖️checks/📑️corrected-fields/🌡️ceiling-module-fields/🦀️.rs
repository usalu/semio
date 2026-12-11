//! 🌡️ Published Part 27 module connection record correction.
//! @see https://www.vdi3805.eu/fileadmin/user_upload/vdi3805/vdi_3805_27_hydr-deckenstrahlheizung_072025b.pdf
use super::CorrectedFields;

pub(super) fn corrected_fields(family: &str, fields: &[String], date: u32) -> Option<CorrectedFields> {
    if date < 202507 { return None; }
    let field = |position: usize| fields.get(position - 1).map(|value| value.trim());
    let index = field(2).and_then(|value| value.parse::<i32>().ok());
    let numeric = |position| field(position).is_none_or(|value| value.is_empty() || value.parse::<f64>().is_ok_and(f64::is_finite));
    let (check_id, correction, assessed) = match family {
        "700" => ("vdi3805.27.record.700", "27-0004", vec![(1, field(1) == Some("700")), (2, index.is_some_and(|value| (1..=99_999).contains(&value))), (18, numeric(18))]),
        "710.03" => {
            let connection = field(4).and_then(|value| value.parse::<u8>().ok());
            let parallel = field(5).and_then(|value| value.parse::<i32>().ok());
            let serial = field(6).and_then(|value| value.parse::<i32>().ok());
            let mut assessed = vec![(1, field(1) == Some("710.03")), (2, index.is_some_and(|value| (1..=99_999).contains(&value)))];
            if connection != Some(5) { assessed.push((4, connection.is_some_and(|value| (1..=4).contains(&value) || value == 99))); }
            assessed.extend([(5, parallel.is_some_and(|value| value > 0)), (6, serial.is_some_and(|value| value >= 0)), (7, numeric(7))]);
            ("vdi3805.27.record.710.03", "27-0005", assessed)
        }
        "710.04" => {
            let connection = field(3).and_then(|value| value.parse::<u8>().ok());
            ("vdi3805.27.record.710.04", "27-0008", vec![(1, field(1) == Some("710.04")), (2, index.is_some_and(|value| value > 0)), (3, connection.is_some_and(|value| (1..=4).contains(&value))), (4, numeric(4)), (5, numeric(5))])
        }
        _ => return None,
    };
    Some(CorrectedFields { check_id, correction, positions: assessed.iter().map(|(position, _)| *position).collect(), invalid: assessed.into_iter().filter_map(|(position, valid)| (!valid).then_some(position)).collect() })
}
