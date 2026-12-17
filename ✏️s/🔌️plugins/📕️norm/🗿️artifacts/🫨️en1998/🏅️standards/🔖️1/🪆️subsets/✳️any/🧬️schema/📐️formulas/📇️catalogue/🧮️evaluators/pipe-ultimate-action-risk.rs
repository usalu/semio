//! ⚖️ Documents pipeline ultimate seismic action and rupture risk under EN 1998-4 §§5.2.2 and 6.2.2.

use super::{CheckStatus, Inputs, LocalizedCopy, Outcome, Row};

/// 📑️ Records the project action basis and applicable rupture exposure factors for either pipeline location.
pub fn evaluate(q: &Inputs<'_>) -> Outcome {
    let read = |key| q.t(key).unwrap_or("").trim();
    let scope = read("pipe_ultimate_risk_scope");
    let reference = read("pipe_ultimate_risk_reference");
    let result = |key, status, steps| Row::evidence(
        key, "Ultimate seismic action basis", "Grundlage der Erdbebeneinwirkung für den Grenzzustand der Tragfähigkeit", status, steps,
    );
    if scope == "outside" {
        return Ok(vec![result("outside", CheckStatus::NotApplicable, LocalizedCopy::new(
            "The case is outside the pipeline scope.", "Der Fall liegt außerhalb des Anwendungsbereichs für Rohrleitungen.",
        ))]);
    }
    if !matches!(scope, "above-ground" | "buried") || reference.is_empty() {
        return Ok(vec![result("unconfirmed", CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Identify the pipeline location and project assessment record.",
            "Lage der Rohrleitung und projektbezogenes Nachweisdokument bezeichnen.",
        ))]);
    }

    let factors = [
        ("rupture", "Rupture consequences and transported contents", "Bruchfolgen und befördertes Medium", read("pipe_ultimate_risk_rupture")),
        ("remoteness", "Location and remoteness", "Lage und Abgelegenheit", read("pipe_ultimate_risk_remoteness")),
        ("population", "Population exposure to rupture effects", "Exposition der Bevölkerung gegenüber Bruchfolgen", read("pipe_ultimate_risk_population")),
    ];
    let environment_source = read("pipe_ultimate_risk_environment_source");
    let environment_risk = read("pipe_ultimate_risk_environment_risk");
    let environment = match read("pipe_ultimate_risk_environment") {
        "sensitive" if !environment_source.is_empty() && !environment_risk.is_empty() => Some(LocalizedCopy::new(
            format!("The recorded environmentally sensitive location is included in the acceptable-risk basis ({environment_source} · {environment_risk})."),
            format!("Der dokumentierte umweltsensible Standort ist in der Grundlage des vertretbaren Risikos berücksichtigt ({environment_source} · {environment_risk})."),
        )),
        "not-sensitive" if !environment_source.is_empty() => Some(LocalizedCopy::new(
            format!("The project environmental screening records the area's sensitivity classification ({environment_source})."),
            format!("Die projektbezogene Umweltprüfung dokumentiert die Einstufung der Gebietsempfindlichkeit ({environment_source})."),
        )),
        _ => None,
    };
    let action_source = read("pipe_ultimate_risk_action");
    let summary = if factors.iter().all(|(_, _, _, source)| !source.is_empty()) && environment.is_some() && !action_source.is_empty() {
        result("action", CheckStatus::Info, LocalizedCopy::new(
            format!("The project documents the ultimate seismic action basis and its applicable rupture exposure factors ({reference} · {action_source})."),
            format!("Das Projekt dokumentiert die Grundlage der Erdbebeneinwirkung für den Grenzzustand der Tragfähigkeit und die maßgebenden Bruchfolgen ({reference} · {action_source})."),
        ))
    } else {
        result("unconfirmed", CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            format!("Complete the documented linkage between the applicable rupture exposure and the ultimate seismic action basis ({reference})."),
            format!("Dokumentierte Zuordnung von maßgebenden Bruchfolgen und der Grundlage der Erdbebeneinwirkung für den Grenzzustand der Tragfähigkeit vervollständigen ({reference})."),
        ))
    };
    let mut rows = vec![summary];
    rows.extend(factors.map(|(key, en, de, source)| {
        let (status, copy) = if source.is_empty() {
            (CheckStatus::UnverifiedBasis, LocalizedCopy::new(
                "Record the project assessment for this factor.",
                "Projektbezogene Bewertung für diesen Faktor erfassen.",
            ))
        } else {
            (CheckStatus::Info, LocalizedCopy::new(source, source))
        };
        Row::evidence(key, en, de, status, copy)
    }));
    let (status, copy) = match environment {
        Some(copy) => (CheckStatus::Info, copy),
        None => (CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Document the environmental sensitivity and, in a sensitive area, the rupture impact in the acceptable-risk assessment.",
            "Umweltempfindlichkeit und in einem umweltsensiblen Gebiet die Bruchauswirkungen in der Bewertung des vertretbaren Risikos dokumentieren.",
        )),
    };
    rows.push(Row::evidence("environment", "Environmental sensitivity and acceptable risk", "Umweltempfindlichkeit und vertretbares Risiko", status, copy));
    Ok(rows)
}
