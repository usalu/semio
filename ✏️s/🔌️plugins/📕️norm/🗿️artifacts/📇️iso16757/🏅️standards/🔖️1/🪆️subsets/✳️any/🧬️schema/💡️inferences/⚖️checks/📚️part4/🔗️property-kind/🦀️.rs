//! 🔗️ ISO 16757-4:2025 §4.5.2 dictionary property kind consistency.

use semio_s_artifact_norm_iso16757_checks_common::{assess, copy, q_dim, subject};
use semio_s_artifact_norm_iso16757_model::{Iso16757Snapshot, part_1::{PropertyDefinition, PropertyKind}, part_4::Dictionary};
use semio_s_plugin_norm_compliance::{CheckReport, CheckStatus};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict { Consistent, Conflict, Unknown }

fn property_kind(definition: &PropertyDefinition, dictionary: &Dictionary, budget: &mut usize) -> Verdict {
    let Some(id) = definition.dictionary_property_id.as_ref().filter(|id| !id.trim().is_empty()) else { return Verdict::Unknown };
    let mut matched = None;
    for item in &dictionary.properties {
        let Some(next) = budget.checked_sub(1) else { return Verdict::Unknown };
        *budget = next;
        if item.id == *id {
            if matched.is_some() { return Verdict::Unknown; }
            matched = Some(item.kind);
        }
    }
    let Some(kind) = matched else { return Verdict::Unknown };
    if definition.kind == PropertyKind::Selection || kind == PropertyKind::Selection { return Verdict::Unknown; }
    if definition.kind == kind { Verdict::Consistent } else { Verdict::Conflict }
}

pub(super) fn check_property_kinds(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    let mut budget = 100_000;
    for (index, definition) in doc.catalogue.property_definitions.iter().enumerate() {
        let verdict = property_kind(definition, &doc.dictionary, &mut budget);
        let (status, explanation) = match verdict {
            Verdict::Consistent => (CheckStatus::Pass, copy("The linked catalogue and dictionary definitions agree on their static, dynamic or external property kind. Other dictionary mappings are assessed separately.", "Die verknüpften Katalog- und Wörterbuchdefinitionen stimmen in ihrer statischen, dynamischen oder externen Eigenschaftsart überein. Weitere Wörterbuchzuordnungen werden gesondert beurteilt.")),
            Verdict::Conflict => (CheckStatus::Fail, copy("The linked catalogue and dictionary definitions declare conflicting static, dynamic or external property kinds.", "Die verknüpften Katalog- und Wörterbuchdefinitionen deklarieren widersprüchliche statische, dynamische oder externe Eigenschaftsarten.")),
            Verdict::Unknown => (CheckStatus::UnverifiedBasis, copy("A unique linked dictionary property with a comparable kind cannot be established within the review budget.", "Eine eindeutige verknüpfte Wörterbucheigenschaft mit vergleichbarer Art lässt sich innerhalb des Prüfbudgets nicht bestimmen.")),
        };
        report.push(assess(format!("iso16757.4.4.5.propertyKind.{index}"), "4", "4.5.2", subject(&definition.id, format!("catalogue.propertyDefinitions[{index}].kind"), &definition.id, &definition.id), copy("Dictionary property kind", "Wörterbuch-Eigenschaftsart"), explanation, status, q_dim(0.0), q_dim(0.0), Vec::new()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(value: &serde_json::Value) -> PropertyKind {
        match value.as_str().unwrap() { "Static" => PropertyKind::Static, "Dynamic" => PropertyKind::Dynamic, "External" => PropertyKind::External, "Selection" => PropertyKind::Selection, _ => panic!("unsupported fixture kind") }
    }

    #[test]
    fn linked_kind_cases_reach_report() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("cases.json")).unwrap();
        let base = Iso16757Snapshot::reference_fixture();
        for case in cases {
            let mut doc = base.clone();
            doc.catalogue.property_definitions[0].kind = kind(&case["kind"]);
            doc.catalogue.property_definitions[0].dictionary_property_id = case["link"].as_str().map(str::to_string);
            doc.dictionary.properties = case["dictionary"].as_array().unwrap().iter().map(|row| {
                let mut value = base.dictionary.properties[0].clone(); value.id = row[0].as_str().unwrap().into(); value.kind = kind(&row[1]); value
            }).collect();
            let mut report = CheckReport::default();
            check_property_kinds(&doc, &mut report);
            let expected = match case["expected"].as_str().unwrap() { "Consistent" => CheckStatus::Pass, "Conflict" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
            assert_eq!(report.checks[0].status, expected, "{}", case["id"]);
        }
        assert_eq!(property_kind(&base.catalogue.property_definitions[0], &base.dictionary, &mut 0), Verdict::Unknown);
    }
}
