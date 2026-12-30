//! 🗣️ What a sentence of a DIN 4108 report must not contain: a German number with a decimal point, or a stored choice in place of its label.

use semio_s_plugin_norm_compliance::design_case::InputChoice;
use semio_s_plugin_norm_compliance::{CheckResult, LocalizedCopy};

/// 🔟️ The numbers of a German text that are written with a decimal point; a point between thousands stands as a comma in the English text.
pub fn decimal_points<'a>(german: &'a str, english: &str) -> Vec<&'a str> {
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    german
        .split(|sign: char| !(sign.is_alphanumeric() || ".,§_-".contains(sign)))
        .map(|word| word.trim_matches(['.', ',', '-']))
        .filter(|word| word.split_once('.').is_some_and(|(whole, places)| digits(whole) && digits(places)) && !english.contains(&word.replace('.', ",")))
        .collect()
}

/// 🔽️ The stored values that stand in a sentence as themselves. A value its own label repeats, such as a class code, is no finding; an English sentence may use the plain word, so there it only counts after a sign that announces a value. Units, registry rows and labels with a bracket are left out.
pub fn raw_choices(text: &str, choices: &[InputChoice], german: bool) -> Vec<&'static str> {
    let part = |sign: char| sign.is_alphanumeric() || sign == '_' || sign == '-';
    let text = text.split(' ').filter(|word| !word.contains("ndp.")).collect::<Vec<_>>().join(" ").replace("W/", "").replace("/W", "");
    let text = choices.iter().map(|choice| if german { choice.de } else { choice.en }).filter(|label| label.contains('(')).fold(text, |text, label| text.replace(label, " "));
    choices
        .iter()
        .filter(|choice| !choice.value.is_empty() && !(if german { choice.de } else { choice.en }).split(|sign: char| !part(sign)).any(|word| word == choice.value))
        .filter(|choice| {
            text.match_indices(choice.value).any(|(at, _)| {
                let (before, after) = (&text[..at], &text[at + choice.value.len()..]);
                let coded = choice.value.contains(|sign: char| sign.is_ascii_uppercase() || sign == '_');
                !before.ends_with(part) && !after.starts_with(part) && (german || coded || before.trim_end().ends_with(['=', ':', '/', '\'', '(', '"']))
            })
        })
        .map(|choice| choice.value)
        .collect()
}

/// 📝️ The explanation and the remedies of a check.
pub fn sentences(check: &CheckResult) -> impl Iterator<Item = &LocalizedCopy> {
    std::iter::once(&check.explanation).chain(check.remedies.iter().map(|remedy| &remedy.action))
}
