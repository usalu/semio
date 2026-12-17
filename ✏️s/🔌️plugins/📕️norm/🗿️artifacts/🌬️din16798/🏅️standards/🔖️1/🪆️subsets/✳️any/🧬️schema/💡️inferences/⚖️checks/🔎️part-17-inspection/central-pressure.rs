//! 🌬️ Measured central-system pressure pairs for EN 16798-17:2017 Method 1.

#[derive(Debug, PartialEq)]
pub(super) enum PressurePair<'a> {
    Absent,
    Incomplete,
    Documented { before_pa: f64, after_pa: f64, change_pa: f64, reference: &'a str },
}

/// 🧮️ Keeps both gauge readings and the signed downstream-minus-upstream change at one operating point.
pub(super) fn measured_pressure_pair(before_pa: Option<f64>, after_pa: Option<f64>, reference: Option<&str>) -> PressurePair<'_> {
    let reference = reference.map(str::trim).filter(|text| !text.is_empty());
    match (before_pa, after_pa, reference) {
        (None, None, None) => PressurePair::Absent,
        (Some(before_pa), Some(after_pa), Some(reference)) if before_pa.is_finite() && after_pa.is_finite() => {
            let change_pa = after_pa - before_pa;
            if change_pa.is_finite() {
                PressurePair::Documented { before_pa, after_pa, change_pa, reference }
            } else {
                PressurePair::Incomplete
            }
        }
        _ => PressurePair::Incomplete,
    }
}

#[cfg(test)]
mod tests {
    use super::{PressurePair, measured_pressure_pair};

    #[test]
    fn measured_central_pressure_matches_shared_cases() {
        let optional_number = |text: &str| if text == "-" { None } else { Some(text.parse::<f64>().unwrap()) };
        for source in include_str!("central-pressure.tsv").lines().skip(1) {
            let [_, before, after, citation, expected, difference] = source.split('\t').collect::<Vec<_>>().try_into().unwrap();
            let reference = match citation { "-" => None, "spaces" => Some("   "), other => Some(other) };
            let actual = measured_pressure_pair(optional_number(before), optional_number(after), reference);
            match (actual, expected) {
                (PressurePair::Absent, "Absent") | (PressurePair::Incomplete, "Incomplete") => {}
                (PressurePair::Documented { before_pa, after_pa, change_pa, reference }, "Documented") => {
                    assert_eq!(Some(before_pa), optional_number(before), "{source}");
                    assert_eq!(Some(after_pa), optional_number(after), "{source}");
                    assert_eq!(Some(change_pa), optional_number(difference), "{source}");
                    assert_eq!(reference, citation, "{source}");
                }
                (actual, _) => panic!("{source}: {actual:?}"),
            }
        }
    }
}
