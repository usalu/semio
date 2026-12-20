//! 🚰️ Published Part 4 wastewater lifting and pump-shaft records.
//! @see https://www.vdi3805.eu/fileadmin/user_upload/vdi3805/vdi_3805_04_pumpen_072022b.pdf
use super::CorrectedFields;

pub(super) fn corrected_fields(family: &str, fields: &[String], date: u32) -> Option<CorrectedFields> {
    if (family == "710.01" && date < 202108) || (family != "710.01" && date < 202207) { return None; }
    let field = |position: usize| fields.get(position - 1).map(|value| value.trim()).filter(|value| !value.is_empty());
    let maximum = if family == "710.01" { 99_999 } else { i32::MAX };
    let mut assessed = vec![(1, field(1) == Some(family)), (2, field(2).and_then(|value| value.parse::<i32>().ok()).is_some_and(|value| (1..=maximum).contains(&value)))];
    let mut codes: Vec<(usize, &[u8])> = Vec::new();
    let mut numeric: Vec<usize> = Vec::new();
    let (check_id, correction) = match family {
        "710.11" => {
            codes.extend([(3, &[1, 2, 3][..]), (4, &[0, 1, 2, 3, 4, 5, 6, 7]), (5, &[0, 1, 2]), (6, &[0, 1])]);
            ("vdi3805.4.record.710.11", "04-0006 / 04-0007")
        }
        "710.04" => {
            codes.extend([(3, &[1, 2][..]), (4, &[0, 1]), (5, &[1, 2, 99]), (8, &[1, 2]), (9, &[0, 1]), (10, &[0, 1]), (12, &[0, 1, 2]), (15, &[0, 1]), (20, &[0, 1])]);
            numeric.extend([11, 13, 14, 16, 17, 18, 19, 21]);
            match field(5).and_then(|value| value.parse::<u8>().ok()) {
                Some(99) => assessed.push((6, field(6).is_some())),
                _ => {}
            }
            if let Some(value) = field(7) { assessed.push((7, value.parse::<i32>().is_ok())); }
            ("vdi3805.4.record.710.04", "04-0008")
        }
        "710.41" => {
            codes.extend([(3, &[0, 1, 2, 3, 4, 5, 6, 7][..]), (4, &[0, 1, 2, 3, 4, 5, 6, 7]), (6, &[0, 1, 2, 3, 4, 5, 99]), (8, &[1, 2]), (9, &[1, 2, 3])]);
            numeric.push(10);
            if field(6).and_then(|value| value.parse::<u8>().ok()) == Some(99) { assessed.push((7, field(7).is_some())); }
            ("vdi3805.4.record.710.41", "04-0009")
        }
        "710.01" => {
            numeric.extend([3, 4, 29, 30]);
            if date >= 202207 {
                numeric.extend([6, 13, 14, 15, 16, 17, 32, 33, 34, 35, 36]);
                codes.extend([(5, &[0, 1][..]), (9, &[1, 2, 3, 4]), (10, &[1, 2]), (11, &[1, 2, 3]), (12, &[1, 2]), (18, &[0, 1, 2]), (19, &[1, 2, 3, 4, 5, 6, 7, 99]), (21, &[0, 1]), (22, &[0, 1, 2, 3, 4]), (23, &[0, 1, 2]), (24, &[0, 1, 2]), (25, &[0, 1, 2, 3, 99]), (27, &[0, 1, 2]), (28, &[0, 1]), (31, &[0, 1, 2])]);
                for (index, description) in [(19, 20), (25, 26)] {
                    if field(index).and_then(|value| value.parse::<u8>().ok()) == Some(99) { assessed.push((description, field(description).is_some())); }
                }
                if let Some(value) = field(7) { assessed.push((7, matches!(value, "S1" | "S2" | "S3" | "S6" | "S9"))); }
            }
            ("vdi3805.4.record.710.01", if date >= 202207 { "04-0001 / 04-0002 / 04-0005" } else { "04-0001 / 04-0002" })
        }
        _ => return None,
    };
    for (position, allowed) in codes { if let Some(value) = field(position) { assessed.push((position, value.parse::<u8>().is_ok_and(|value| allowed.contains(&value)))); } }
    for position in numeric { if let Some(value) = field(position) { assessed.push((position, value.parse::<f64>().is_ok_and(f64::is_finite))); } }
    assessed.sort_by_key(|(position, _)| *position);
    Some(CorrectedFields { check_id, correction, positions: assessed.iter().map(|(position, _)| *position).collect(), invalid: assessed.into_iter().filter_map(|(position, valid)| (!valid).then_some(position)).collect() })
}
