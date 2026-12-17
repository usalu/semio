//! 🧭️ Reviews welded steel fault crossing deformation measures under EN 1998-4:2006 §6.6(9).

use super::{CheckStatus, Inputs, LocalizedCopy, Outcome, Row};

/// 🛤️ Records the documented tension and bending response or the project compression strain verification.
pub fn evaluate(q: &Inputs<'_>) -> Outcome {
    let read = |key| q.t(key).unwrap_or("").trim();
    let reference = read("fault_orientation_reference");
    let (key, status, en, de) = match (
        read("fault_orientation_scope"),
        reference.is_empty(),
        read("fault_orientation_axial"),
        read("fault_orientation_bending"),
        read("fault_orientation_compression"),
    ) {
        ("outside", _, _, _, _) => ("outside", CheckStatus::NotApplicable,
            "The segment is outside the welded steel fault crossing scope.",
            "Der Abschnitt liegt außerhalb des Anwendungsbereichs für Verwerfungsquerungen geschweißter Stahlrohre."),
        ("crossing", false, "tension", "at-most-moderate", _) => ("tension", CheckStatus::Info,
            "The documented alignment induces tension with at most moderate bending. Verify the affected segment against the project deformation demands.",
            "Die dokumentierte Ausrichtung führt zu Zug mit höchstens mäßiger Biegung. Den betroffenen Abschnitt gegen die projektbezogenen Verformungsanforderungen nachweisen."),
        ("crossing", false, "tension", "more-than-moderate", _) => ("bending", CheckStatus::Warning,
            "The documented bending exceeds the project's moderate range. Review the alignment and verify the combined response.",
            "Die dokumentierte Biegung überschreitet den projektbezogenen mäßigen Bereich. Trasse prüfen und die kombinierte Beanspruchung nachweisen."),
        ("crossing", false, "compression", _, "within") => ("compression", CheckStatus::Warning,
            "The project reports compression strain within its local instability limit. Review whether a tension-promoting alignment is practical.",
            "Die Projektdokumentation bestätigt Druckdehnungen innerhalb der örtlichen Stabilitätsgrenze. Prüfen, ob eine zugbegünstigende Trasse praktisch möglich ist."),
        ("crossing", false, "compression", _, "above") => ("local-instability", CheckStatus::Warning,
            "The project reports compression strain above its wrinkling or local buckling limit. Review the alignment and local instability verification.",
            "Die Projektdokumentation gibt Druckdehnungen oberhalb der Grenze für Faltenbildung oder lokales Beulen an. Trasse und örtlichen Stabilitätsnachweis prüfen."),
        _ => ("unconfirmed", CheckStatus::UnverifiedBasis,
            "Identify the crossing and pipe deformation assessment. Document bending under tension or the strain check against wrinkling and local buckling under compression.",
            "Querung und Nachweis der Rohrverformung bezeichnen. Biegung bei Zug oder den Druckdehnungsnachweis gegen Faltenbildung und lokales Beulen dokumentieren."),
    };
    let copy = if reference.is_empty() || status == CheckStatus::NotApplicable {
        LocalizedCopy::new(en, de)
    } else {
        LocalizedCopy::new(format!("{en} ({reference})"), format!("{de} ({reference})"))
    };
    Ok(vec![Row::evidence(key, "Fault crossing pipe deformation", "Rohrverformung an der Verwerfungsquerung", status, copy)])
}
