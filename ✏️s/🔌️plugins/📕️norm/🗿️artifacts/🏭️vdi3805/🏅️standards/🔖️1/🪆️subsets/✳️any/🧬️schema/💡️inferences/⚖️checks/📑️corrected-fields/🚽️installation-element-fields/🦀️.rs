//! 🚽️ Published Part 21 installation-element corrections.
//! @see https://www.vdi3805.eu/fileadmin/user_upload/vdi3805/vdi_3805_21_sanitaerinstallationselemente_072021.pdf
use super::CorrectedFields;

pub(super) fn corrected_fields(family: &str, fields: &[String], date: u32) -> Option<CorrectedFields> {
    if date < 202009 { return None; }
    let field = |position: usize| fields.get(position - 1).map(|value| value.trim()).filter(|value| !value.is_empty());
    let mut assessed = Vec::new();
    let (check_id, correction) = match family {
        "200" if fields.len() == 2 || field(2).is_some_and(|value| value.parse::<u32>().is_ok()) => {
            let index = field(2).and_then(|value| value.parse::<u32>().ok());
            assessed.push((2, index.is_some_and(|value| (1..=5).contains(&value) || (100..=999).contains(&value))));
            ("vdi3805.21.record.200", "21-0001")
        }
        "700" => {
            assessed.push((1, field(1) == Some("700")));
            assessed.push((2, field(2).and_then(|value| value.parse::<u32>().ok()).is_some_and(|value| (1..=99_999).contains(&value))));
            if let Some(value) = field(49) { assessed.push((49, value.parse::<f64>().is_ok_and(|value| value.is_finite() && value > 0.0))); }
            if date >= 202107 {
                for (position, min, max) in [(11, 0, 2), (18, 0, 2), (28, 1, 5), (50, 0, 1)] {
                    if let Some(value) = field(position) { assessed.push((position, value.parse::<u8>().is_ok_and(|value| (min..=max).contains(&value)))); }
                }
            }
            assessed.sort_by_key(|(position, _)| *position);
            ("vdi3805.21.record.700", if date >= 202107 { "21-0002–0006" } else { "21-0002" })
        }
        _ => return None,
    };
    Some(CorrectedFields { check_id, correction, positions: assessed.iter().map(|(position, _)| *position).collect(), invalid: assessed.into_iter().filter_map(|(position, valid)| (!valid).then_some(position)).collect() })
}
