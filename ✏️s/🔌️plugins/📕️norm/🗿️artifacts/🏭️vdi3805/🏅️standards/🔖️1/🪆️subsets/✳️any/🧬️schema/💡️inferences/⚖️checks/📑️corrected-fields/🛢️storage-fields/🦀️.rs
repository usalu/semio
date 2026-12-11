//! 🛢️ VDI 3805 Blatt 20 published correction fields for storage and water heaters.

use super::CorrectedFields;

/// 📏 Checks present fields against the published corrections effective at the given month.
pub(super) fn corrected_fields(family: &str, fields: &[String], date: u32) -> Option<CorrectedFields> {
    if family == "710.04" && date >= 201901 {
        let field = |position: usize| fields.get(position - 1).map(|value| value.trim()).filter(|value| !value.is_empty());
        let mut assessed = vec![(1, field(1) == Some(family)), (2, field(2).and_then(|value| value.parse::<u32>().ok()).is_some_and(|value| (1..=999).contains(&value)))];
        for (position, allowed) in [(4, &[1, 2][..]), (12, &[1, 2]), (13, &[1, 2, 3])] {
            if let Some(value) = field(position) { assessed.push((position, value.parse::<u8>().is_ok_and(|value| allowed.contains(&value)))); }
        }
        for position in [3, 5, 7, 8] {
            if let Some(value) = field(position) {
                let applicable = position != 5 || field(4).and_then(|value| value.parse::<u8>().ok()) != Some(1);
                assessed.push((position, applicable && value.parse::<f64>().is_ok_and(f64::is_finite)));
            }
        }
        for position in [9, 10] { if let Some(value) = field(position) { assessed.push((position, value.parse::<i32>().is_ok())); } }
        assessed.sort_by_key(|(position, _)| *position);
        return Some(CorrectedFields { check_id: "vdi3805.20.record.710.04", correction: "20-0005", positions: assessed.iter().map(|(position, _)| *position).collect(), invalid: assessed.into_iter().filter_map(|(position, valid)| (!valid).then_some(position)).collect() });
    }
    if date >= 201901 && matches!(family, "710.15" | "710.41") {
        let field = |position: usize| fields.get(position - 1).map(|value| value.trim()).filter(|value| !value.is_empty());
        let mut assessed = vec![(1, field(1) == Some(family)), (2, field(2).and_then(|value| value.parse::<i32>().ok()).is_some_and(|value| value > 0))];
        let (check_id, correction) = if family == "710.15" {
            if let Some(value) = field(3) { assessed.push((3, value.parse::<u8>().is_ok_and(|value| (1..=5).contains(&value) || value == 99))); }
            if field(3).and_then(|value| value.parse::<u8>().ok()) == Some(99) { assessed.push((4, field(4).is_some())); }
            for position in [6, 7] { if let Some(value) = field(position) { assessed.push((position, value.parse::<f64>().is_ok_and(f64::is_finite))); } }
            if let Some(value) = field(10) { assessed.push((10, value.parse::<u8>().is_ok_and(|value| value <= 1))); }
            ("vdi3805.20.record.710.15", "20-0004")
        } else {
            if let Some(value) = field(4) { assessed.push((4, value.parse::<f64>().is_ok_and(f64::is_finite))); }
            ("vdi3805.20.record.710.41", "20-0006")
        };
        return Some(CorrectedFields { check_id, correction, positions: assessed.iter().map(|(position, _)| *position).collect(), invalid: assessed.into_iter().filter_map(|(position, valid)| (!valid).then_some(position)).collect() });
    }
    let (check_id, correction, positions): (&str, &str, &[usize]) = match family {
        "300" if date >= 201901 => ("vdi3805.20.record.300", "20-0015", &[2]),
        "300" if date >= 201702 => ("vdi3805.20.record.300", "VDI 3805 Blatt 20:2017-02", &[2]),
        "400" if date >= 201901 => ("vdi3805.20.record.400", "20-0016", &[2]),
        "710.03" if date >= 201901 => ("vdi3805.20.record.710.03", "20-0014", &[25, 26]),
        "110" if date >= 201901 => ("vdi3805.20.record.110", "20-0001, 20-0012", &[2]),
        "110" if date >= 201705 => ("vdi3805.20.record.110", "20-0001", &[2]),
        _ => return None,
    };
    let mut result = CorrectedFields { check_id, correction, positions: Vec::new(), invalid: Vec::new() };
    for &position in positions {
        let Some(value) = fields.get(position - 1).map(|value| value.trim()).filter(|value| !value.is_empty()) else { continue };
        let valid = value.parse::<u32>().is_ok_and(|value| match family {
            "710.03" => value <= 1,
            "300" => (1..=if date >= 201901 { 4 } else { 3 }).contains(&value) || (100..=999).contains(&value),
            "400" => (1..=3).contains(&value) || (100..=999).contains(&value),
            _ => (1..=if date >= 201901 { 9 } else { 8 }).contains(&value) || (100..=999).contains(&value),
        });
        result.positions.push(position);
        if !valid { result.invalid.push(position); }
    }
    (!result.positions.is_empty()).then_some(result)
}
