//! 🕳️ Missing inputs of the EN 1998 checks: a value of zero that a check needs is reported by the check itself with the name of the entry, never by leaving the check out and never by passing it with a zero demand.

#[path = "📏️bounds/🦀️.rs"]
pub mod bounds;

#[path = "🎚️model-range/🦀️.rs"]
pub mod model_range;

#[path = "🏷️names/🦀️.rs"]
pub mod names;

use semio_s_plugin_norm_compliance::{CheckBuilder, CheckStatus, LocalizedCopy, Remedy, SubjectRef};

/// 🕳️ One input a check needs: where it is entered, its English and German name and its value, which counts as entered above zero.
#[derive(Clone, Debug)]
pub struct Need {
    target: SubjectRef,
    value: f64,
}

impl Need {
    pub fn new(entity: &str, path: &str, field: &str, en: &str, de: &str, value: f64) -> Self {
        Self { target: SubjectRef::new(entity, format!("{path}.{field}"), LocalizedCopy::new(en, de)), value }
    }

    /// 🕳️ Whether the value is entered; zero, negative and undefined values are not.
    pub fn is_met(&self) -> bool {
        self.value > 0.0
    }
}

fn judged(check: CheckBuilder, needs: &[Need], status: CheckStatus, en: &str, de: &str) -> CheckBuilder {
    let missing: Vec<&Need> = needs.iter().filter(|need| !need.is_met()).collect();
    if missing.is_empty() {
        return check;
    }
    let names = |name: fn(&LocalizedCopy) -> &str| missing.iter().map(|need| name(&need.target.label)).collect::<Vec<_>>().join(", ");
    let (names_en, names_de) = (names(|label| &label.en), names(|label| &label.de));
    let check = check.evidence_only(status).explanation(LocalizedCopy::new(format!("Missing input: {names_en}. {en}"), format!("Fehlende Eingabe: {names_de}. {de}")));
    missing.into_iter().fold(check, |check, need| {
        let action = LocalizedCopy::new(format!("Enter the {}.", need.target.label.en), format!("Eingeben: {}.", need.target.label.de));
        check.remedy(Remedy::advisory(need.target.clone(), action))
    })
}

/// 🕳️ Fails `check` as an input error when one of `needs` is not entered, naming every missing field; the check stays as it is otherwise.
pub fn require(check: CheckBuilder, needs: &[Need]) -> CheckBuilder {
    judged(check, needs, CheckStatus::Fail, "The check cannot be made without it, so it fails.", "Ohne sie ist der Nachweis nicht führbar, er gilt als nicht erfüllt.")
}

/// 🕳️ Leaves `check` open when one of `needs` is not entered: a missing entry proves no failure; the check stays as it is otherwise.
pub fn open(check: CheckBuilder, needs: &[Need]) -> CheckBuilder {
    judged(check, needs, CheckStatus::UnverifiedBasis, "The check cannot be made without it, so it is neither passed nor failed.", "Ohne sie ist der Nachweis nicht führbar, er gilt weder als erfüllt noch als nicht erfüllt.")
}

/// 🕳️ Marks `check` as an unverified basis when one of `needs` is zero and zero may be a true value or a forgotten input; the check stays as it is otherwise.
pub fn confirm(check: CheckBuilder, needs: &[Need]) -> CheckBuilder {
    judged(check, needs, CheckStatus::UnverifiedBasis, "Zero may be meant or may be a forgotten input, so the check is neither passed nor failed.", "Null kann gemeint oder eine vergessene Eingabe sein, der Nachweis gilt weder als erfüllt noch als nicht erfüllt.")
}

/// 🧭️ Leaves `check` open because the calculation model does not cover the case, with the reason; a check that already fails must not be passed in.
pub fn outside_model(check: CheckBuilder, reason: LocalizedCopy) -> CheckBuilder {
    check.evidence_only(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new(
        format!("Outside the range of the calculation model: {} The check is neither passed nor failed.", reason.en),
        format!("Außerhalb des Gültigkeitsbereichs des Rechenmodells: {} Der Nachweis gilt weder als erfüllt noch als nicht erfüllt.", reason.de),
    ))
}
