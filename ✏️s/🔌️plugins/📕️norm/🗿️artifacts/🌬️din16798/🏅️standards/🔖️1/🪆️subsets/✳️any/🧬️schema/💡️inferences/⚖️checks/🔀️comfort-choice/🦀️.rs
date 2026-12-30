//! 🔀️ Decides between the adaptive and the fixed comfort limits by the recorded mechanical cooling.
//!
//! 🔗️ EN 16798-1 Annex B.2 gives the adaptive limits for rooms without mechanical cooling; the German national annex assesses hourly temperatures either way.

use super::*;
use semio_s_artifact_norm_din16798_model::MechanicalCooling;

/// 🔀️ Applies the limits the recorded cooling calls for under the adaptive choice; while it is not recorded, the adaptive row and every exceeded fixed limit stay open.
pub(super) fn review_comfort_choice(annex: AnnexChoice, zone: &ZoneDocument, checks: Vec<CheckResult>, evaluate: impl FnOnce(&ZoneDocument) -> Vec<CheckResult>) -> Vec<CheckResult> {
    if ComfortModel::parse(&zone.comfort_model) != ComfortModel::Adaptive || zone.mechanical_cooling == MechanicalCooling::Absent {
        return checks;
    }
    let mut fixed_zone = zone.clone();
    fixed_zone.comfort_model = ComfortModel::FixedHvac.as_str().into();
    fixed_zone.hourly_comfort = None;
    let fixed = evaluate(&fixed_zone);
    if zone.mechanical_cooling == MechanicalCooling::Present { cooled(annex, zone, checks, fixed) } else { undecided(zone, checks, &fixed) }
}

/// ❄️ The rows of a mechanically cooled room: the fixed limits, with the hourly assessment kept under the German annex.
fn cooled(annex: AnnexChoice, zone: &ZoneDocument, checks: Vec<CheckResult>, fixed: Vec<CheckResult>) -> Vec<CheckResult> {
    let adaptive = format!("din16798-1.adaptive.{}", zone.id);
    let hourly = format!("din16798-1.temperature.hourly.{}", zone.id);
    let mut kept = checks.into_iter().find(|row| annex == AnnexChoice::De && row.id == hourly);
    fixed.into_iter().map(|row| {
        if row.id != adaptive {
            return row;
        }
        kept.take().unwrap_or_else(|| missing_inputs::restated(&row).not_applicable(loc(
            "The adaptive model is selected, but the room is recorded as mechanically cooled. The adaptive limits of Annex B.2 do not apply to it; the fixed limits are assessed instead.",
            "Das adaptive Modell ist gewählt, der Raum ist jedoch als maschinell gekühlt erfasst. Die adaptiven Grenzwerte nach Anhang B.2 gelten dafür nicht; stattdessen werden die festen Grenzwerte bewertet.",
        )).build())
    }).collect()
}

/// ❔️ The rows of a room without a recorded state: nothing is decided, and every limit it could break stays visible.
fn undecided(zone: &ZoneDocument, checks: Vec<CheckResult>, fixed: &[CheckResult]) -> Vec<CheckResult> {
    let adaptive = format!("din16798-1.adaptive.{}", zone.id);
    let record = || Remedy::advisory(zone_subject(zone, format!("zones[id={}].mechanicalCooling", zone.id)), loc(
        "Record whether the room is mechanically cooled.",
        "Erfassen, ob der Raum maschinell gekühlt wird.",
    ));
    checks.into_iter().map(|mut check| {
        if check.id == adaptive {
            check.status = CheckStatus::UnverifiedBasis;
            check.explanation = loc(
                format!("Whether the room is mechanically cooled is not recorded, so it is open whether the adaptive limits apply. {}", check.explanation.en),
                format!("Ob der Raum maschinell gekühlt wird, ist nicht erfasst; daher ist offen, ob die adaptiven Grenzwerte gelten. {}", check.explanation.de),
            );
            check.remedies = vec![record()];
            return check.citing(&[]);
        }
        let exceeded = fixed.iter().find(|row| check.status == CheckStatus::NotApplicable && row.id == check.id && row.status == CheckStatus::Fail);
        let Some(row) = exceeded else {
            return check;
        };
        missing_inputs::restated(&check).informative(row.computed).status(CheckStatus::UnverifiedBasis).explanation(loc(
            format!("The adaptive model is selected, but the limit for mechanically cooled rooms is not met: {} Whether the room is mechanically cooled is not recorded.", row.explanation.en),
            format!("Das adaptive Modell ist gewählt, der Grenzwert für maschinell gekühlte Räume ist jedoch nicht eingehalten: {} Ob der Raum maschinell gekühlt wird, ist nicht erfasst.", row.explanation.de),
        )).remedy(record()).build()
    }).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
