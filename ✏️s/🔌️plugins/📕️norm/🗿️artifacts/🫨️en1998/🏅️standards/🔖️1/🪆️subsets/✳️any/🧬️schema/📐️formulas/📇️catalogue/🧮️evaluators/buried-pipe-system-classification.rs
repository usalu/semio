//! 🛣️ Classifies buried pipeline system boundaries under EN 1998-4:2006 §6.1(2)–(5).

use super::pipe_system_classification::{LineRelation, line_relation};
use super::{CheckStatus, Inputs, LocalizedCopy, Outcome, Row};

/// 🗺️ Determines the single-line or network route and records the applicable network design basis.
pub fn evaluate(q: &Inputs<'_>) -> Outcome {
    let read = |key| q.t(key).unwrap_or("").trim();
    let scope = read("buried_system_scope");
    let reference = read("buried_system_reference");
    let row = |key, status, steps| Row::evidence(
        key, "Buried pipeline system classification", "Einordnung des erdverlegten Rohrleitungssystems", status, steps,
    );
    if scope == "outside" {
        return Ok(vec![row("outside", CheckStatus::NotApplicable, LocalizedCopy::new(
            "The case is outside the buried pipeline scope.", "Der Fall liegt außerhalb des Anwendungsbereichs für erdverlegte Rohrleitungen.",
        ))]);
    }
    let relation = if scope == "buried" && !reference.is_empty() {
        line_relation(read("buried_system_influence"), read("buried_system_consequences"))
    } else {
        LineRelation::Unconfirmed
    };
    match relation {
        LineRelation::Unconfirmed => return Ok(vec![row("unconfirmed", CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Identify the buried system and establish the influence of other pipelines and the functions affected by failure.",
            "Erdverlegtes System bezeichnen und den Einfluss anderer Rohrleitungen sowie die vom Ausfall betroffenen Funktionen ermitteln.",
        ))]),
        LineRelation::Single => return Ok(vec![row("single", CheckStatus::Info, LocalizedCopy::new(
            format!("The recorded response and consequences qualify the system as a single line ({reference})."),
            format!("Dokumentiertes Verhalten und Ausfallfolgen qualifizieren das System als Einzelleitung ({reference})."),
        ))]),
        LineRelation::Network => (),
    }

    let network = row("network", CheckStatus::Info, LocalizedCopy::new(
        format!("The documented dependencies or affected functions require network assessment ({reference})."),
        format!("Die dokumentierten Abhängigkeiten oder betroffenen Funktionen erfordern eine Netzbewertung ({reference})."),
    ));
    let division_source = read("buried_system_division_source");
    let division = match (read("buried_system_division"), division_source.is_empty()) {
        ("regional", false) => Some(("Regional distribution boundaries", "Räumliche Verteilungsgrenzen")),
        ("function", false) => Some(("Service-based boundaries with shared elements where applicable", "Versorgungsbezogene Grenzen gegebenenfalls mit gemeinsam genutzten Elementen")),
        ("combined", false) => Some(("Regional distribution and service-based boundaries", "Räumliche Verteilungsgrenzen und versorgungsbezogene Grenzen")),
        ("whole", false) => Some(("Whole network assessment with a documented boundary", "Bewertung des gesamten Netzes mit dokumentierter Grenze")),
        _ => None,
    };
    let (division_status, division_copy) = if let Some((en, de)) = division {
        (CheckStatus::Info, LocalizedCopy::new(format!("{en} ({division_source})."), format!("{de} ({division_source}).")))
    } else {
        (CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Document the assessed network boundary and the distribution or service grouping that was applied.",
            "Bewertete Netzgrenze und angewandte Aufteilung nach Verteilungsgebieten oder Versorgungsfunktionen dokumentieren.",
        ))
    };
    let reliability = read("buried_system_reliability");
    let (reliability_status, reliability_copy) = if reliability.is_empty() {
        (CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Identify the additional project network reliability and design basis.",
            "Zusätzliche projektbezogene Anforderungen an Netzzuverlässigkeit und Bemessung angeben.",
        ))
    } else {
        (CheckStatus::Info, LocalizedCopy::new(
            format!("The additional project network reliability and design basis is recorded ({reliability})."),
            format!("Die zusätzliche projektbezogene Grundlage für Netzzuverlässigkeit und Bemessung ist dokumentiert ({reliability})."),
        ))
    };
    Ok(vec![
        network,
        Row::evidence("division", "Network assessment extent", "Umfang der Netzbewertung", division_status, division_copy),
        Row::evidence("reliability", "Network reliability basis", "Grundlage der Netzzuverlässigkeit", reliability_status, reliability_copy),
    ])
}
