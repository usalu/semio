//! 🪨️ Documents the fault crossing design decision under EN 1998-4:2006 §6.6(1).

use super::{CheckStatus, Inputs, LocalizedCopy, Outcome, Row};

/// 📋️ Associates the selected crossing design with the five project decision factors.
pub fn evaluate(q: &Inputs<'_>) -> Outcome {
    let read = |key| q.t(key).unwrap_or("").trim();
    let scope = read("fault_design_scope");
    let reference = read("fault_design_reference");
    let decision = |key, status, steps| Row::evidence(
        key, "Special fault crossing design decision", "Entscheidung über besondere Ausführung der Verwerfungsquerung", status, steps,
    );
    if scope == "outside" {
        return Ok(vec![decision("outside", CheckStatus::NotApplicable, LocalizedCopy::new(
            "The case is outside the potentially active fault crossing scope.",
            "Der Fall liegt außerhalb des Anwendungsbereichs für Querungen möglicherweise aktiver Verwerfungen.",
        ))]);
    }
    if scope != "potentially-active" || reference.is_empty() {
        return Ok(vec![decision("unconfirmed", CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Identify the crossing and the project decision record.",
            "Querung und projektbezogenes Entscheidungsdokument bezeichnen.",
        ))]);
    }
    let factors = [
        ("cost", "Crossing design cost", "Kosten der Querungsausführung", read("fault_design_cost")),
        ("activity", "Potential fault activity", "Mögliche Aktivität der Verwerfung", read("fault_design_activity")),
        ("rupture", "Consequences of pipeline rupture", "Folgen eines Rohrleitungsbruchs", read("fault_design_rupture")),
        ("environment", "Environmental impact of rupture", "Umweltauswirkungen eines Rohrleitungsbruchs", read("fault_design_environment")),
        ("other", "Other hazards over the pipeline service life", "Weitere Gefährdungen während der Nutzungsdauer", read("fault_design_other")),
    ];
    let (key, status, en, de) = match (
        read("fault_design_decision"),
        factors.iter().all(|(_, _, _, source)| !source.is_empty()),
    ) {
        ("special", true) => ("special", CheckStatus::Info,
            "The project selected a special crossing design. Continue with the applicable site-specific displacement and crossing measures.",
            "Das Projekt wählt eine besondere Querungsausführung. Die einschlägigen standortspezifischen Verschiebungen und Maßnahmen an der Querung weiter prüfen."),
        ("ordinary", true) => ("ordinary", CheckStatus::Info,
            "The project selected its regular crossing design and recorded the factors considered. Verify the affected segment for the documented seismic actions.",
            "Das Projekt wählt die reguläre Querungsausführung und dokumentiert die berücksichtigten Faktoren. Den betroffenen Abschnitt für die dokumentierten Erdbebeneinwirkungen nachweisen."),
        _ => ("unconfirmed", CheckStatus::UnverifiedBasis,
            "Record the project decision and how each factor was considered.",
            "Projektentscheidung und Berücksichtigung aller Faktoren dokumentieren."),
    };
    let mut rows = vec![decision(key, status, LocalizedCopy::new(format!("{en} ({reference})"), format!("{de} ({reference})")))];
    rows.extend(factors.map(|(key, en, de, source)| {
        let (status, copy) = if source.is_empty() {
            (CheckStatus::UnverifiedBasis, LocalizedCopy::new(
                "Record the project evidence for this factor.",
                "Projektbezogenen Nachweis für diesen Faktor erfassen.",
            ))
        } else {
            (CheckStatus::Info, LocalizedCopy::new(source, source))
        };
        Row::evidence(key, en, de, status, copy)
    }));
    Ok(rows)
}
