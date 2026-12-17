//! 🧷️ Evidence-bounded classification of an installed membrane overlap.

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Outcome { Pass, Fail, Unknown }

pub(crate) fn classify(detail: &str, inspection: &str, method: &str, method_detail: &str, finding: &str) -> Outcome {
    if detail.trim().is_empty() || inspection.trim().is_empty() { return Outcome::Unknown; }
    match finding {
        "incomplete" => Outcome::Fail,
        "complete" if (matches!(method, "tape" | "adhesive" | "weld") || (method == "other" && !method_detail.trim().is_empty())) => Outcome::Pass,
        _ => Outcome::Unknown,
    }
}
