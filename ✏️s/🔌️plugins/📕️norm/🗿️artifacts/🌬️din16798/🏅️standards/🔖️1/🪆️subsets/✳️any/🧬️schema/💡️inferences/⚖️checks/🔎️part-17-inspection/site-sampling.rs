//! 📋️ Reported site sampling for DIN EN 16798-17:2019-09 §§5.5 and 8.

#[derive(Debug, PartialEq, Eq)]
pub(super) enum SamplingEvidence<'a> {
    Absent,
    Incomplete,
    Documented { scope: &'a str, count: u32, reference: &'a str },
}

/// 📝️ Separates documented zero measurements from an unanswered count.
pub(super) fn sampling_evidence<'a>(scope: Option<&'a str>, count: Option<u32>, reference: Option<&'a str>) -> SamplingEvidence<'a> {
    let scope = scope.map(str::trim).filter(|text| !text.is_empty());
    let reference = reference.map(str::trim).filter(|text| !text.is_empty());
    match (scope, count, reference) {
        (Some(scope), Some(count), Some(reference)) => SamplingEvidence::Documented { scope, count, reference },
        (None, None, None) => SamplingEvidence::Absent,
        _ => SamplingEvidence::Incomplete,
    }
}

#[cfg(test)]
mod tests {
    use super::{SamplingEvidence, sampling_evidence};

    #[test]
    fn site_sampling_matches_shared_vectors() {
        fn optional_text(text: &str) -> Option<&str> {
            match text { "-" => None, "spaces" => Some("   "), value => Some(value) }
        }
        for line in include_str!("site-sampling.tsv").lines().skip(1) {
            let [scope, count, reference, expected] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
            let count = if count == "-" { None } else { Some(count.parse().unwrap()) };
            let actual = match sampling_evidence(optional_text(scope), count, optional_text(reference)) {
                SamplingEvidence::Absent => "Absent",
                SamplingEvidence::Incomplete => "Incomplete",
                SamplingEvidence::Documented { scope: seen, count: measured, reference: cited } => {
                    assert_eq!((Some(seen), Some(measured), Some(cited)), (optional_text(scope), count, optional_text(reference)));
                    "Documented"
                }
            };
            assert_eq!(actual, expected, "{line}");
        }
    }
}
