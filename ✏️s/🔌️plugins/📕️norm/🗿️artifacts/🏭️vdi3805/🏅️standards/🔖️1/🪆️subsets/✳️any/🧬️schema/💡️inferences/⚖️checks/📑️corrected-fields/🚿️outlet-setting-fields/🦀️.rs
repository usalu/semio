//! 🚿️ Published field formats for VDI 3805 Blatt 32 manifold and collector records.

use super::CorrectedFields;

/// 📏️ Apply the positional requirements in the published corrections.
pub(super) fn corrected_fields(family: &str, fields: &[String], date: u32) -> Option<CorrectedFields> {
    let field = |position: usize| fields.get(position - 1).map(|value| value.trim());
    let integer = |position| field(position).and_then(|value| value.parse::<i32>().ok());
    let bounded = |position, max| integer(position).is_some_and(|value| (1..=max).contains(&value));
    let numeric = |position| field(position).is_some_and(|value| {
        value.is_empty() || value.parse::<f64>().is_ok_and(f64::is_finite)
    });
    let (check_id, correction) = match family {
        "710.03" if date >= 201907 => ("vdi3805.32.record.710.03", "32-0019 / 32-0020"),
        "710.04" if date >= 201611 => ("vdi3805.32.record.710.04", "32-0007"),
        "710.05" if date >= 201401 => ("vdi3805.32.record.710.05", "32-0003"),
        "710.08" if date >= 201904 => ("vdi3805.32.record.710.08", "32-0016"),
        "710.23" if date >= 201904 => ("vdi3805.32.record.710.23", "32-0017"),
        "710.31" if date >= 201907 => ("vdi3805.32.record.710.31", "32-0021"),
        "710.32" if date >= 201907 => ("vdi3805.32.record.710.32", "32-0022"),
        "710.41" if date >= 201611 => ("vdi3805.32.record.710.41", "32-0009"),
        "710.51" if date >= 201401 => ("vdi3805.32.record.710.51", "32-0005"),
        "710.52" if date >= 201401 => ("vdi3805.32.record.710.52", "32-0006"),
        _ => return None,
    };
    let mut checks = vec![(1, field(1) == Some(family))];
    match family {
        "710.03" => checks.extend([(16, matches!(integer(16), Some(0 | 1))), (17, matches!(integer(17), Some(1..=3)))]),
        "710.04" => checks.push((6, matches!(integer(6), Some(0..=100)))),
        "710.05" => checks.extend([(11, bounded(11, i32::MAX)), (12, matches!(integer(12), Some(0 | 1)))]),
        "710.08" => checks.extend([(2, bounded(2, i32::MAX)), (3, bounded(3, i32::MAX)), (4, bounded(4, 999)), (5, bounded(5, 999))]),
        "710.23" => checks.extend([(2, bounded(2, i32::MAX)), (3, bounded(3, i32::MAX)), (4, field(4) == Some("") || bounded(4, i32::MAX))]),
        "710.41" => checks.extend((5..=13).map(|position| (position, field(position).is_none_or(str::is_empty)))),
        "710.51" => checks.push((4, bounded(4, i32::MAX))),
        "710.52" => {
            let selector = |position| field(position) == Some("") || matches!(integer(position), Some(0 | 2..));
            let outlet_count = |position| matches!(integer(position), Some(0..));
            checks.extend([(2, bounded(2, i32::MAX)), (3, selector(3)), (4, selector(4)), (5, outlet_count(5)), (6, outlet_count(6))]);
        }
        _ => {
            checks.extend([(2, bounded(2, 99_999)), (3, field(3).is_some()), (4, numeric(4)), (5, field(5) == Some("") || integer(5).is_some_and(|steps| steps >= 0))]);
            checks.extend((6..=9).map(|position| (position, numeric(position))));
        }
    }
    Some(CorrectedFields {
        check_id,
        correction,
        positions: checks.iter().map(|&(position, _)| position).collect(),
        invalid: checks.into_iter().filter_map(|(position, valid)| (!valid).then_some(position)).collect(),
    })
}
