//! 🌡️ Published panel heating and cooling record corrections.
//! @see https://www.vdi3805.eu/fileadmin/user_upload/vdi3805/vdi_3805_18_flaechenheizungkuehlung_042019.pdf
use super::CorrectedFields;

pub(super) fn corrected_fields(family: &str, fields: &[String], date: u32) -> Option<CorrectedFields> {
    let field = |position: usize| fields.get(position - 1).map(|value| value.trim()).filter(|value| !value.is_empty());
    let mut assessed = Vec::new();
    let (check_id, correction) = match family {
        "400" if date >= 201904 => {
            if let Some(value) = field(2) { assessed.push((2, value.parse::<u8>().is_ok_and(|value| (1..=2).contains(&value)))); }
            ("vdi3805.18.record.400", "18-0014 / 18-0015")
        }
        "710.07" if date >= 201309 => {
            for position in [14, 15, 16] { if let Some(value) = field(position) { assessed.push((position, value.parse::<f64>().is_ok_and(f64::is_finite))); } }
            if let Some(value) = field(17) { assessed.push((17, value.parse::<i32>().is_ok())); }
            if let Some(value) = field(18) { assessed.push((18, value.parse::<i32>().is_ok_and(|value| value > 0))); }
            ("vdi3805.18.record.710.07", "18-0004")
        }
        "700" if date >= 201408 => {
            if let Some(value) = field(16) { assessed.push((16, value.parse::<u8>().is_ok_and(|value| value <= 2))); }
            for position in [17, 18, 19] { if let Some(value) = field(position) { assessed.push((position, value.parse::<u8>().is_ok_and(|value| value <= 1))); } }
            ("vdi3805.18.record.700", "18-0006")
        }
        "710.21" if date >= 201610 => {
            for position in [22, 23] {
                if let Some(value) = field(position) { assessed.push((position, value.parse::<u32>().is_ok_and(|value| (1..=99_999).contains(&value)))); }
            }
            ("vdi3805.18.record.710.21", "18-0010 / 18-0011")
        }
        "710.82" if date >= 201408 => {
            if let Some(value) = field(4) { assessed.push((4, value.parse::<u16>().is_ok_and(|value| (1..=4).contains(&value) || value == 999))); }
            if let Some(value) = field(5) { assessed.push((5, value.parse::<f64>().is_ok_and(f64::is_finite))); }
            if let Some(value) = field(6) { assessed.push((6, value.parse::<i32>().is_ok())); }
            if field(4).and_then(|value| value.parse::<u16>().ok()) == Some(999) { assessed.push((7, field(7).is_some())); }
            ("vdi3805.18.record.710.82", "18-0007")
        }
        "710.51" if date >= 201309 => {
            assessed.push((1, field(1) == Some("710.51")));
            assessed.push((2, field(2).and_then(|value| value.parse::<i32>().ok()).is_some_and(|value| value > 0)));
            for position in [3, 4, 7, 9] { if let Some(value) = field(position) { assessed.push((position, value.parse::<i32>().is_ok())); } }
            for position in [5, 8] { if let Some(value) = field(position) { assessed.push((position, value.parse::<f64>().is_ok_and(f64::is_finite))); } }
            if let Some(value) = field(6) { assessed.push((6, value.parse::<i32>().is_ok_and(|value| value > 0))); }
            if let Some(value) = field(10) { assessed.push((10, value.parse::<u8>().is_ok_and(|value| value <= 1))); }
            assessed.sort_by_key(|(position, _)| *position);
            ("vdi3805.18.record.710.51", "18-0003")
        }
        "710.12" if date >= 201904 => {
            assessed.push((1, field(1) == Some("710.12")));
            assessed.push((2, field(2).and_then(|value| value.parse::<i32>().ok()).is_some_and(|value| value > 0)));
            if let Some(value) = field(3) { assessed.push((3, value.parse::<i32>().is_ok())); }
            ("vdi3805.18.record.710.12", "18-0017")
        }
        "710.02" if date >= 201309 => {
            if let Some(value) = field(6) { assessed.push((6, value.parse::<f64>().is_ok_and(f64::is_finite))); }
            if let Some(value) = field(7) { assessed.push((7, value.parse::<i32>().is_ok())); }
            for position in [8, 9] { if let Some(value) = field(position) { assessed.push((position, value.parse::<u8>().is_ok_and(|value| value <= 1))); } }
            ("vdi3805.18.record.710.02", "18-0001 / 18-0002")
        }
        "710.52" if date >= 201904 => {
            assessed.push((1, field(1) == Some("710.52")));
            assessed.push((2, field(2).and_then(|value| value.parse::<i32>().ok()).is_some_and(|value| value > 0)));
            assessed.push((3, field(3).and_then(|value| value.parse::<u8>().ok()).is_some_and(|value| value <= 3)));
            if let Some(value) = field(4) { assessed.push((4, value.parse::<i32>().is_ok())); }
            ("vdi3805.18.record.710.52", "18-0019")
        }
        "710.05" if date >= 201904 => {
            for position in [16, 17] { if let Some(value) = field(position) { assessed.push((position, value.parse::<f64>().is_ok_and(f64::is_finite))); } }
            ("vdi3805.18.record.710.05", "18-0018")
        }
        "710.09" if date >= 201408 => {
            assessed.push((2, field(2).and_then(|value| value.parse::<u32>().ok()).is_some_and(|value| (1..=99_999).contains(&value))));
            if date >= 201611 {
                if let Some(value) = field(11) { assessed.push((11, value.parse::<f64>().is_ok_and(f64::is_finite))); }
                for position in [12, 13] { if let Some(value) = field(position) { assessed.push((position, value.parse::<u8>().is_ok_and(|value| value <= 1))); } }
            }
            ("vdi3805.18.record.710.09", if date >= 201611 { "18-0008 / 18-0013" } else { "18-0008" })
        }
        _ => return None,
    };
    if assessed.is_empty() { return None; }
    Some(CorrectedFields { check_id, correction, positions: assessed.iter().map(|(position, _)| *position).collect(), invalid: assessed.into_iter().filter_map(|(position, valid)| (!valid).then_some(position)).collect() })
}
