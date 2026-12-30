//! 🙅️ The typed refusal of an evaluator: why a case gives no result, in both languages, and which inputs are concerned.

use std::ops::{Bound, RangeBounds};

use crate::design_case::{self, inline_label, CaseCatalogue, InputSpec, WHOLE_NUMBER, YES_NO};
use crate::{CheckBuilder, CheckResult, CheckStatus, LocalizedCopy, Remedy, SubjectRef, UnitId};
use semio_ui_locale::Locale;

/// 🚦️ What a refusal means for its row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefusalKind {
    /// An input to complete or correct: the case stays open.
    Open,
    /// The entered situation or the National Annex does not ask for the check.
    NotApplicable,
    /// No confirmed rule covers the part: the case stays open and the part is to be verified separately.
    Unconfirmed,
    /// The calculation shows that the part does not hold although it has no utilization: the check fails.
    Exceeded,
}

/// 🙅️ Why an evaluator gives no result: a stable `code`, the keys of the inputs concerned and the sentence in English and German. In a sentence `{label}` stands for the labels of [`Refusal::fields`], `{offers}` for the choices of the first one and `{unit}` for its unit, all taken from the input vocabulary, and `{value}` for what was entered ([`Refusal::with_value`]), so that typed text is never read as a placeholder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub code: &'static str,
    pub fields: Vec<String>,
    pub en: String,
    pub de: String,
    pub kind: RefusalKind,
    pub value: String,
}

impl Refusal {
    /// 🆕️ An input to complete or correct, in words of its own: the case stays open.
    pub fn new(code: &'static str, fields: &[&str], en: impl Into<String>, de: impl Into<String>) -> Self {
        Self { code, fields: fields.iter().map(|field| field.to_string()).collect(), en: en.into(), de: de.into(), kind: RefusalKind::Open, value: String::new() }
    }

    /// ✍️ What was entered, shown where the sentence says `{value}`.
    pub fn with_value(mut self, value: impl std::fmt::Display) -> Self {
        self.value = value.to_string();
        self
    }

    /// ➖️ A check the entered situation or the National Annex does not ask for.
    pub fn not_applicable(code: &'static str, fields: &[&str], en: impl Into<String>, de: impl Into<String>) -> Self {
        Self { kind: RefusalKind::NotApplicable, ..Self::new(code, fields, en, de) }
    }

    /// ❔️ A part no confirmed rule covers: the advice is to verify it separately, not to correct an input.
    pub fn unconfirmed(code: &'static str, fields: &[&str], en: impl Into<String>, de: impl Into<String>) -> Self {
        Self { kind: RefusalKind::Unconfirmed, ..Self::new(code, fields, en, de) }
    }

    /// 💥️ A calculation that proves a failure without a utilization: the check fails.
    pub fn exceeded(code: &'static str, fields: &[&str], en: impl Into<String>, de: impl Into<String>) -> Self {
        Self { kind: RefusalKind::Exceeded, ..Self::new(code, fields, en, de) }
    }

    /// 🔢️ A number that has to be whole.
    pub fn whole_number(key: &str) -> Self {
        Self::new("input.whole-number", &[key], WHOLE_NUMBER.0, WHOLE_NUMBER.1)
    }

    /// 🔘️ A yes or no input that holds another number than 0 or 1.
    pub fn yes_no(key: &str) -> Self {
        Self::new("input.yes-no", &[key], YES_NO.0, YES_NO.1)
    }

    /// 🕳️ An input that is not entered.
    pub fn missing(key: &str) -> Self {
        Self::new("input.missing", &[key], "The input “{label}” is missing", "Die Eingabe „{label}“ fehlt")
    }

    /// 🕳️ Inputs of which at least one has to be entered.
    pub fn missing_any(keys: &[&str]) -> Self {
        Self::new("input.missing-any", keys, "Enter at least one of these: {label}", "Mindestens eine dieser Eingaben angeben: {label}")
    }

    /// 🕳️ Inputs that all have to be entered.
    pub fn missing_all(keys: &[&str]) -> Self {
        Self::new("input.missing", keys, "These inputs are missing: {label}", "Diese Eingaben fehlen: {label}")
    }

    /// ♾️ A number that is infinite or no number at all.
    pub fn not_finite(key: &str) -> Self {
        Self::new("input.not-finite", &[key], "“{label}” must be a finite number", "„{label}“ muss eine endliche Zahl sein")
    }

    /// 📜️ A row of a list input that does not have the `form`, such as `r_e:r_t`.
    pub fn row_form(key: &str, row: impl std::fmt::Display, form: &str) -> Self {
        Self::new("series.row-form", &[key], format!("Row “{{value}}” of “{{label}}” must have the form {form}"), format!("Zeile „{{value}}“ in „{{label}}“ muss die Form {form} haben")).with_value(row)
    }

    /// 📏️ A number outside `range`, whose limits the caller takes from the value that decides: `1.0..=4.0`, `..=limit`, `(Bound::Excluded(0.0), Bound::Unbounded)`.
    pub fn out_of_range(key: &str, range: impl RangeBounds<f64>) -> Self {
        let bounds = |words: [&str; 4], and: &str, number: fn(f64) -> String| {
            let part = |bound: Bound<&f64>, inclusive: &str, exclusive: &str| {
                let (word, value) = match bound {
                    Bound::Included(value) => (inclusive, value),
                    Bound::Excluded(value) => (exclusive, value),
                    Bound::Unbounded => return None,
                };
                Some(format!("{word} {}{{unit}}", number(*value)))
            };
            [part(range.start_bound(), words[0], words[1]), part(range.end_bound(), words[2], words[3])].into_iter().flatten().collect::<Vec<_>>().join(and)
        };
        let en = bounds(["at least", "greater than", "at most", "less than"], " and ", |value| value.to_string());
        let de = bounds(["mindestens", "größer als", "höchstens", "kleiner als"], " und ", |value| german_number(value));
        Self::new("input.out-of-range", &[key], format!("“{{label}}” must be {en}"), format!("„{{label}}“ muss {de} sein"))
    }

    /// ❓️ A value that is not one of the offered ones.
    pub fn not_offered(key: &str, value: impl std::fmt::Display) -> Self {
        Self::new("input.not-offered", &[key], "“{value}” is not offered for “{label}”{offers}", "„{value}“ wird für „{label}“ nicht angeboten{offers}").with_value(value)
    }

    /// ⚖️ Inputs that are each valid but do not fit together.
    pub fn inconsistent(keys: &[&str]) -> Self {
        Self::new("input.inconsistent", keys, "These inputs do not fit together: {label}", "Diese Eingaben passen nicht zusammen: {label}")
    }

    fn sentence(&self, inputs: &[Option<&'static InputSpec>], locale: Locale) -> String {
        let (text, offered) = match locale {
            Locale::En => (&self.en, "the choices are"),
            Locale::De => (&self.de, "zur Wahl stehen"),
        };
        let labels = self.fields.iter().zip(inputs).map(|(field, input)| input.map_or(field.as_str(), |row| inline_label(row.label(&locale)))).collect::<Vec<_>>().join(", ");
        let first = inputs.first().copied().flatten();
        let choices: Vec<_> = first.map(|row| row.choices.iter().map(|choice| if matches!(locale, Locale::En) { choice.en } else { choice.de }).collect()).unwrap_or_default();
        let offers = if choices.is_empty() { String::new() } else { format!("; {offered} {}", choices.join(", ")) };
        let unit = first.filter(|row| row.unit != UnitId::One).map(|row| format!(" {}", row.unit.symbol())).unwrap_or_default();
        filled(text.trim_end_matches('.'), &[("{label}", &labels), ("{offers}", &offers), ("{unit}", &unit), ("{value}", &self.value)])
    }

    /// 🔎️ The vocabulary row of every field: the one the entry declares, else one the vocabulary holds for it, as a case may carry an input its entry does not list.
    fn inputs<C: CaseCatalogue>(&self, entry_id: &str) -> Vec<Option<&'static InputSpec>> {
        let declared = design_case::entry::<C>(entry_id).map(|entry| design_case::declared::<C>(&entry)).unwrap_or_default();
        let find = |field: &str| {
            let vocabulary = C::vocabulary();
            declared.iter().copied().find(|row| names(row, field)).or_else(|| vocabulary.iter().find(|row| names(row, field) && row.applies_to(entry_id))).or_else(|| vocabulary.iter().find(|row| names(row, field)))
        };
        let inputs: Vec<_> = self.fields.iter().map(|field| find(field)).collect();
        debug_assert!(inputs.iter().all(Option::is_some), "{entry_id} names no input of the vocabulary: {:?}", self.fields);
        inputs
    }

    /// 🗣️ The reason as a check explanation `"<entry>: <sentence>."` in both languages, with the labels of the input vocabulary.
    pub fn copy<C: CaseCatalogue>(&self, entry_id: &str) -> LocalizedCopy {
        let inputs = self.inputs::<C>(entry_id);
        LocalizedCopy::new(format!("{entry_id}: {}.", self.sentence(&inputs, Locale::En)), format!("{entry_id}: {}.", self.sentence(&inputs, Locale::De)))
    }

    /// 🕳️ The row of a design case that its entry refuses to evaluate. Open: one advisory remedy on every input of [`Refusal::fields`], or one on the case when no input is to blame. Unconfirmed and exceeded rows advise on the case. `case_id` is `None` when the values come from another entity than a design case.
    pub fn row<C: CaseCatalogue>(&self, check: CheckBuilder, entry_id: &str, case_id: Option<&str>) -> CheckResult {
        let copy = self.copy::<C>(entry_id);
        let (status, advice) = match self.kind {
            RefusalKind::NotApplicable => return check.not_applicable(copy).build(),
            RefusalKind::Open => (CheckStatus::UnverifiedBasis, None),
            RefusalKind::Unconfirmed => (CheckStatus::UnverifiedBasis, Some(("Verify this part separately.", "Diesen Teil gesondert nachweisen."))),
            RefusalKind::Exceeded => (CheckStatus::Fail, Some(("Enlarge the section or reduce the actions.", "Querschnitt vergrößern oder Einwirkungen verringern."))),
        };
        let open = check.evidence_only(status).explanation(copy);
        let Some((entry, case_id)) = design_case::entry::<C>(entry_id).zip(case_id) else { return open.build() };
        let mut inputs: Vec<_> = self.inputs::<C>(entry_id).into_iter().flatten().collect();
        inputs.dedup_by_key(|row| row.key);
        match advice.or_else(|| inputs.is_empty().then_some(("Check the inputs of this case.", "Die Eingaben dieses Falls prüfen."))) {
            Some((en, de)) => {
                let target = SubjectRef::new(case_id, format!("cases[id={case_id}]"), LocalizedCopy::new(entry.en, entry.de));
                open.remedy(Remedy::advisory(target, LocalizedCopy::new(en, de))).build()
            }
            None => inputs.into_iter().fold(open, |open, row| open.remedy(Remedy::advisory(design_case::input_target(case_id, row), LocalizedCopy::new(format!("Complete or correct the input {}.", row.en), format!("Die Eingabe {} ergänzen oder berichtigen.", row.de))))).build(),
        }
    }
}

/// 🇩🇪️ A number written for a German sentence, with the decimal comma: `german_number(format_args!("{value:.2}"))`.
pub fn german_number(number: impl std::fmt::Display) -> String {
    number.to_string().replace('.', ",")
}

/// 🧵️ `template` with every placeholder replaced in one pass: what is put in is not read again.
fn filled(template: &str, holes: &[(&str, &str)]) -> String {
    let (mut text, mut rest) = (String::new(), template);
    while let Some(at) = rest.find('{') {
        text.push_str(&rest[..at]);
        rest = &rest[at..];
        let (hole, value) = holes.iter().copied().find(|(hole, _)| rest.starts_with(hole)).unwrap_or(("{", "{"));
        text.push_str(value);
        rest = &rest[hole.len()..];
    }
    text + rest
}

fn names(row: &InputSpec, field: &str) -> bool {
    row.key == field || row.element_index(field).is_some()
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{} {:?}: {}", self.code, self.fields, self.en)
    }
}

/// ⚖️ The law every catalogue's refusals hold.
#[cfg(any(test, feature = "test-support", feature = "compliance-testing"))]
#[path = "⚖️law/🦀️.rs"]
pub mod law;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
