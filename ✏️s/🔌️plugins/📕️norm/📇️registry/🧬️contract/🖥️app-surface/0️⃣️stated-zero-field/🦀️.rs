//! 0️⃣ The editor field that states an entry's 0 as meant: one draft per entry, its text is the reason, and an empty text withdraws the statement.

use crate::evidence_draft::{self, DraftCopy};
use crate::render_text_chunks;
use semio_plugin::{BuiltNode, UiAssemblyResult, UiPublicationRevision};
use semio_s_plugin_norm_compliance::{covering, CheckResult, CheckStatus, LocalizedCopy, StatedZero, ZeroPath, STATED_ZERO_FIELD};
use semio_ui_locale::Locale;

/// 0️⃣ One entry an author can state, with the reason it has so far.
#[derive(Clone, Debug, PartialEq)]
pub struct StatedZeroField {
    pub entry: String,
    pub reason: String,
    pub heading: LocalizedCopy,
}

/// 🧾️ The entries of 0 that keep `check` open, then the statements it is about and those of the entries `concerns` picks.
pub fn fields(check: Option<&CheckResult>, statements: &[StatedZero], paths: &[ZeroPath], concerns: impl Fn(&str) -> bool) -> Vec<StatedZeroField> {
    let reason = |entry: &str| statements.iter().find(|statement| statement.path == entry).map(|statement| statement.reason.clone()).unwrap_or_default();
    let mut fields: Vec<StatedZeroField> = Vec::new();
    let mut offer = |entry: String, heading: LocalizedCopy| {
        if fields.iter().all(|field| field.entry != entry) {
            fields.push(StatedZeroField { reason: reason(&entry), entry, heading });
        }
    };
    for target in check.into_iter().filter(|check| check.status == CheckStatus::UnverifiedBasis).flat_map(|check| &check.remedies).map(|remedy| &remedy.target) {
        if let Some((entry, rule)) = covering(paths, &target.path) {
            offer(entry, LocalizedCopy::new(
                format!("{} is 0. If that is meant, enter the reason: {}.", target.label.en, rule.hint.0),
                format!("{} ist 0. Ist das gemeint, die Begründung eintragen: {}.", target.label.de, rule.hint.1),
            ));
        }
    }
    for statement in statements.iter().filter(|statement| check.is_some_and(|check| check.subject.path == statement.path) || concerns(&statement.path)) {
        offer(statement.path.clone(), LocalizedCopy::new(format!("Stated as meant to be 0: {}.", statement.path), format!("Als gemeinte 0 bestätigt: {}.", statement.path)));
    }
    fields
}

/// 💾️ The revision-bound draft of every field; `setField` stores the text at the entry's [`STATED_ZERO_FIELD`].
pub fn render(fields: Vec<StatedZeroField>, locale: Locale, revision: UiPublicationRevision) -> UiAssemblyResult<Vec<BuiltNode>> {
    let mut nodes = Vec::with_capacity(fields.len() * 2);
    for StatedZeroField { entry, reason, heading } in fields {
        nodes.push(render_text_chunks(if locale == Locale::De { &heading.de } else { &heading.en })?);
        nodes.push(evidence_draft::render(format!("norm-stated-zero/{entry}"), &format!("{entry}{STATED_ZERO_FIELD}"), reason, locale, revision, [
            DraftCopy {
                name: "Reason for the 0",
                save: "State the 0",
                syntax: "Invalid reason.",
                validation: "Enter a reason, and check that the entry is still 0.",
                instructions: "Save the reason to state the 0. Save an empty text to withdraw the statement.",
            },
            DraftCopy {
                name: "Begründung der 0",
                save: "0 bestätigen",
                syntax: "Ungültige Begründung.",
                validation: "Begründung eintragen und prüfen, ob der Eintrag noch 0 ist.",
                instructions: "Begründung speichern, um die 0 zu bestätigen. Leeren Text speichern, um die Bestätigung zurückzunehmen.",
            },
        ])?);
    }
    Ok(nodes)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
