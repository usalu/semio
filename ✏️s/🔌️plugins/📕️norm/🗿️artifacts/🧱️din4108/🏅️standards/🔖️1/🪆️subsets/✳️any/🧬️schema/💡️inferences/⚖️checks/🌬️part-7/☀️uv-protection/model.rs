//! ☀️ Evidence-bounded UV protection and product endurance decision.

/// ☀️ A limited observation or product-specific exposure comparison.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Outcome { Protected, Within, Exceeded, Unknown }

/// 🛡️ Classifies only an identified installation and its documented observed interval.
pub(crate) fn classify(detail: &str, observed: &str, product: &str, condition: &str, days: Option<f64>, limit: Option<f64>) -> Outcome {
    if detail.trim().is_empty() || observed.trim().is_empty() { return Outcome::Unknown; }
    match condition {
        "covered" | "other-protection" => Outcome::Protected,
        "exposed" if !product.trim().is_empty() => match (days, limit) {
            (Some(days), Some(limit)) if days.is_finite() && days >= 0.0 && limit.is_finite() && limit >= 0.0 => {
                if days <= limit { Outcome::Within } else { Outcome::Exceeded }
            }
            _ => Outcome::Unknown,
        },
        _ => Outcome::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neutral_cases() {
        for line in include_str!("cases.tsv").lines().skip(1) {
            let c: Vec<_> = line.split('\t').collect();
            let value = |x: &str| x.parse::<f64>().ok();
            let actual = classify(c[0], c[1], c[2], c[3], value(c[4]), value(c[5]));
            assert_eq!(format!("{actual:?}"), c[6], "{line}");
        }
    }
}
