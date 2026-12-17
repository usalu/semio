//! 🧾️ Routes buried pipeline hazard checks under EN 1998-4:2006 §§6.2 and 6.3.1.

use super::{CheckStatus, Inputs, LocalizedCopy, Outcome, Row};

/// ⚖️ Records ultimate and damage limitation evidence for the selected seismic hazard.
pub fn evaluate(q: &Inputs<'_>) -> Outcome {
    let read = |key| q.t(key).unwrap_or("").trim();
    let scope = read("buried_limit_scope");
    let reference = read("buried_limit_reference");
    let hazard = read("buried_limit_hazard");
    let summary = |key, status, steps| Row::evidence(
        key, "Buried pipeline limit state verification", "Grenzzustandsnachweis erdverlegter Rohrleitungen", status, steps,
    );
    if scope == "outside" {
        return Ok(vec![summary("outside", CheckStatus::NotApplicable, LocalizedCopy::new(
            "The case is outside the buried pipeline scope.", "Der Fall liegt außerhalb des Anwendungsbereichs für erdverlegte Rohrleitungen.",
        ))]);
    }
    if scope != "buried" || reference.is_empty() || !matches!(hazard, "wave" | "permanent" | "combined") {
        return Ok(vec![summary("unconfirmed", CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Identify the buried segment, seismic hazard and assessment record.",
            "Erdverlegten Abschnitt, Erdbebengefährdung und Nachweisdokument bezeichnen.",
        ))]);
    }

    let ultimate_source = read("buried_limit_ultimate_source");
    let ultimate = match (ultimate_source.is_empty(), read("buried_limit_ultimate")) {
        (false, "met") => Some(true),
        (false, "not-met") => Some(false),
        _ => None,
    };
    let (ultimate_status, ultimate_en, ultimate_de) = match ultimate {
        Some(true) => (CheckStatus::Info, "The project reports that the ultimate limit state is fulfilled.", "Das Projekt weist die Erfüllung des Grenzzustands der Tragfähigkeit aus."),
        Some(false) => (CheckStatus::Fail, "The project reports that the ultimate limit state is unmet.", "Das Projekt weist einen nicht erfüllten Grenzzustand der Tragfähigkeit aus."),
        None => (CheckStatus::UnverifiedBasis, "Record the ultimate verification and its project risk basis.", "Tragfähigkeitsnachweis und zugehörige projektbezogene Risikogrundlage erfassen."),
    };
    let ultimate_detail = if ultimate.is_some() { format!("{reference} · {ultimate_source}") } else { reference.into() };
    let ultimate_row = Row::evidence("uls", "Ultimate limit state evidence", "Nachweis des Grenzzustands der Tragfähigkeit", ultimate_status,
        LocalizedCopy::new(format!("{ultimate_en} ({ultimate_detail})"), format!("{ultimate_de} ({ultimate_detail})")));

    let (key, status, en, de) = match (read("buried_limit_route"), hazard, ultimate, read("buried_limit_damage")) {
        ("by-uls", "permanent", Some(true), _) => ("dls-by-uls", CheckStatus::Info,
            "The documented ultimate verification is used for damage limitation for this permanent ground deformation hazard under 6.3.1(3).",
            "Für diese Gefährdung durch bleibende Bodenverformung wird nach 6.3.1(3) der dokumentierte Tragfähigkeitsnachweis zur Schadensbegrenzung herangezogen."),
        ("by-uls", "permanent", Some(false), _) => ("dls-by-uls", CheckStatus::UnverifiedBasis,
            "An unmet ultimate verification cannot provide the damage limitation evidence.",
            "Ein nicht erfüllter Tragfähigkeitsnachweis kann den Nachweis der Schadensbegrenzung nicht ersetzen."),
        ("by-uls", "permanent", None, _) => ("dls-by-uls", CheckStatus::UnverifiedBasis,
            "Provide the documented ultimate verification for this permanent ground deformation hazard.",
            "Dokumentierten Tragfähigkeitsnachweis für diese Gefährdung durch bleibende Bodenverformung vorlegen."),
        ("by-uls", _, _, _) => ("dls-by-uls", CheckStatus::UnverifiedBasis,
            "Assess damage limitation separately for wave effects. The single-verification provision applies to permanent ground deformation.",
            "Schadensbegrenzung für Welleneinwirkungen gesondert nachweisen. Die Regel für einen Einzelnachweis gilt für bleibende Bodenverformungen."),
        ("separate", _, _, "integrity") => ("dls", CheckStatus::Info,
            "The separate project assessment records retained pipeline integrity.",
            "Die gesonderte Projektbewertung weist die Erhaltung der Rohrleitungsintegrität aus."),
        ("separate", _, _, "supply") => ("dls", CheckStatus::Info,
            "The separate project assessment records retained supplying capacity.",
            "Die gesonderte Projektbewertung weist die Erhaltung eines Teils der Versorgungskapazität aus."),
        ("separate", _, _, "neither") => ("dls", CheckStatus::Fail,
            "The separate project assessment reports loss of both integrity and supplying capacity.",
            "Die gesonderte Projektbewertung weist den Verlust der Integrität und der Versorgungskapazität aus."),
        _ => ("dls", CheckStatus::UnverifiedBasis,
            "Record the applicable damage limitation verification and the evidence of integrity or supplying capacity.",
            "Anwendbaren Nachweis der Schadensbegrenzung und Nachweis der Integrität oder Versorgungskapazität erfassen."),
    };
    let dls_detail = if key == "dls-by-uls" && hazard == "permanent" { ultimate_detail.as_str() } else { reference };
    let damage_row = Row::evidence(key, "Damage limitation evidence", "Nachweis der Schadensbegrenzung", status,
        LocalizedCopy::new(format!("{en} ({dls_detail})"), format!("{de} ({dls_detail})")));
    Ok(vec![ultimate_row, damage_row])
}
