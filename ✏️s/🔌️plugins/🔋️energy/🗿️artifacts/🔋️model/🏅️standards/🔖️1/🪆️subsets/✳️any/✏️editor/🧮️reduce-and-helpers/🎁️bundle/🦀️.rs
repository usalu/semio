//! 🎁️ Applying a library bundle: the named zones, else the selected ones, in one emission and so one undo step.

use super::*;
use crate::editor_interaction::catalogue::bundles;

/// 🎁️ The emission of the bundle command, `None` for every other command. `zones` is a comma-separated list of zone ids.
pub(crate) fn bundle_emit(command: &EnergyModelEditorCommand, doc: &ArtifactView<'_, EnergyModelSnapshot>, selection: &[String]) -> Option<Result<Emit<EnergyModelMutation, EnergyModelConfigMutation>, Fault>> {
    let EnergyModelEditorCommand::ApplyLibraryBundle { bundle, zones, language } = command else { return None };
    let locale = match language.as_str() {
        "en" => semio_ui_locale::Locale::En,
        "de" => semio_ui_locale::Locale::De,
        _ => return Some(Err(crate::editor_commands::refusal("app.command.invalid-payload", "name the language of the new names: en or de", "die Sprache der neuen Namen angeben: en oder de"))),
    };
    let named: Vec<String> = zones.split(',').filter(|zone| !zone.trim().is_empty()).map(str::to_string).collect();
    let targets = if named.is_empty() { selection } else { &named };
    Some(
        bundles::apply(&doc.snapshot, bundle, targets, locale)
            .map(|artifact_mutations| Emit { artifact_mutations, ..Default::default() })
            .map_err(|refused| crate::editor_commands::refusal("app.command.invalid-payload", refused.en, refused.de)),
    )
}
