//! 🏠 Figure 4 and 5 roof evidence calculated from documented ordered model layers.

use super::{ENTRIES, STANDARD, UNVENTILATED_ROOF_ENTRY, unventilated_roof_limit, unventilated_roof_minimum_sd};
use super::super::{LayerDocument, sd_m};
use semio_s_artifact_norm_din4108_model::EnvelopeElement;
use semio_s_plugin_norm_compliance::design_case::DesignCase;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, SubjectRef};

/// 🛖 Assesses a documented homogeneous roof path from the interior to the first ventilated space.
pub fn evaluate_table3_roof_model(case: &DesignCase, annex: AnnexChoice, elements: &[EnvelopeElement]) -> Option<CheckResult> {
    let text = |key| case.values.texts.get(key).map_or("", String::as_str);
    if case.entry_id != UNVENTILATED_ROOF_ENTRY || text("table3_roof_build_up") != "model-confirmed" {
        return None;
    }
    let entry = ENTRIES.iter().find(|entry| entry.id == UNVENTILATED_ROOF_ENTRY)?;
    let metrics = (!text("table3_roof_record").trim().is_empty())
        .then(|| stack_metrics(elements, text("table3_roof_element"), [
            text("table3_roof_control_layer"), text("table3_roof_first_insulation"),
            text("table3_roof_last_insulation"), text("table3_roof_last_before_ventilation"),
        ])).flatten();
    let (status, explanation) = match metrics {
        Some((exterior, interior, fraction)) => {
            let exterior_for_check = snap_roundoff(exterior, &[0.1, 0.3, 2.0]);
            let minimum = unventilated_roof_minimum_sd(exterior_for_check);
            let interior_for_check = minimum.map_or(interior, |minimum| snap_roundoff(interior, &[minimum]));
            let status = match unventilated_roof_limit(exterior_for_check, interior_for_check, snap_roundoff(fraction, &[0.20])) {
                Some(true) => CheckStatus::Pass,
                Some(false) => CheckStatus::Fail,
                None => CheckStatus::UnverifiedBasis,
            };
            let limits = minimum.map_or_else(
                || LocalizedCopy::new("Table 3 covers exterior s_d up to 2 m.", "Tabelle 3 erfasst äußere s_d-Werte bis 2 m."),
                |minimum| LocalizedCopy::new(
                    format!("Table 3 requires interior s_d ≥ {minimum:.3} m and a resistance share of at most 20%."),
                    format!("Tabelle 3 erfordert innen s_d ≥ {} m und höchstens 20 % Widerstandsanteil.", format!("{minimum:.3}").replace('.', ",")),
                ),
            );
            let share = fraction * 100.0;
            let de_number = |value: String| value.replace('.', ",");
            (status, LocalizedCopy::new(
                format!("The model gives exterior s_d {exterior:.3} m, interior s_d {interior:.3} m, and a room-side resistance share of {share:.2}%. {}", limits.en),
                format!("Das Modell ergibt außen s_d {} m, innen s_d {} m und einen raumseitigen Widerstandsanteil von {} %. {}",
                    de_number(format!("{exterior:.3}")), de_number(format!("{interior:.3}")), de_number(format!("{share:.2}")), limits.de),
            ))
        }
        None => (CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Link one exterior roof and document the homogeneous path, ordered insulation layers, room-side vapour control and the last layer before ventilation.",
            "Ein Außendach verknüpfen und den homogenen Aufbau, die geordneten Dämmschichten, den raumseitigen Diffusionsschutz und die letzte Schicht vor der Belüftung nachweisen.",
        )),
    };
    let title = LocalizedCopy::new(entry.en, entry.de);
    let subject = SubjectRef::new(&case.id, format!("cases[id={}]", case.id), title.clone());
    Some(CheckResult::assess(format!("din4108-3.annex-a.basis.{}", case.id), STANDARD, ClauseId::new("DIN 4108-3", "5", entry.clause), subject, title)
        .annex(annex).status(status).explanation(explanation).build())
}

fn stack_metrics(elements: &[EnvelopeElement], target: &str, ids: [&str; 4]) -> Option<(f64, f64, f64)> {
    let mut matching = elements.iter().filter(|element| !target.is_empty() && element.id == target);
    let roof = matching.next()?;
    if matching.next().is_some() || roof.kind != "roof" || roof.adjacent != "exterior" {
        return None;
    }
    let index = |id: &str| {
        let mut matches = roof.layers.iter().enumerate().filter(|(_, layer)| !id.is_empty() && layer.id == id);
        let (index, _) = matches.next()?;
        matches.next().is_none().then_some(index)
    };
    let [control, first, last, end] = [index(ids[0])?, index(ids[1])?, index(ids[2])?, index(ids[3])?];
    if !(control < first && first <= last && last <= end) {
        return None;
    }
    let stack = &roof.layers[..=end];
    if stack.iter().any(|layer| !layer.segments.is_empty() || !layer.thickness_m.is_finite() || layer.thickness_m <= 0.0
        || !layer.lambda.is_finite() || layer.lambda <= 0.0 || !layer.mu.is_finite() || layer.mu < 0.0)
    {
        return None;
    }
    let resistance = |layers: &[LayerDocument]| layers.iter().map(|layer| layer.thickness_m / layer.lambda).sum::<f64>();
    let total = resistance(stack);
    let exterior = stack[last + 1..].iter().map(sd_m).sum::<f64>();
    let interior = stack[..first].iter().map(sd_m).sum::<f64>();
    (total.is_finite() && total > 0.0 && exterior.is_finite() && interior.is_finite())
        .then(|| (exterior, interior, resistance(&stack[..control]) / total))
}

/// ⚖️ Restores exact tabular boundaries inside the rounding error of the model's floating-point products.
fn snap_roundoff(value: f64, boundaries: &[f64]) -> f64 {
    boundaries.iter().copied().find(|boundary| {
        (value - boundary).abs() <= 4.0 * f64::EPSILON * boundary.abs()
    }).unwrap_or(value)
}
