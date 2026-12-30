//! ⏱️ ISO 16757-4:2025 §4.5.2 catalogue runtime-property values.

use semio_s_artifact_norm_iso16757_checks_common::{assess, copy, entries::{open, value_missing}, q_dim, subject};
use semio_s_artifact_norm_iso16757_model::{CatalogueValue, Iso16757Snapshot, part_1::{Catalogue, PropertyKind}, part_4::Dictionary};
use semio_s_plugin_norm_compliance::{CheckReport, CheckStatus};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict { Static, Runtime, Unknown }

fn value_kind(catalogue: &Catalogue, dictionary: &Dictionary, id: &str, budget: &mut usize) -> Verdict {
    if id.trim().is_empty() { return Verdict::Unknown; }
    let mut definition = None;
    for item in &catalogue.property_definitions {
        let Some(next) = budget.checked_sub(1) else { return Verdict::Unknown };
        *budget = next;
        if item.id == id {
            if definition.is_some() { return Verdict::Unknown; }
            definition = Some(item);
        }
    }
    let Some(definition) = definition else { return Verdict::Unknown };
    if let Some(dictionary_id) = &definition.dictionary_property_id {
        let mut matched = None;
        for item in &dictionary.properties {
            let Some(next) = budget.checked_sub(1) else { return Verdict::Unknown };
            *budget = next;
            if item.id == *dictionary_id {
                if matched.is_some() { return Verdict::Unknown; }
                matched = Some(item.kind);
            }
        }
        if matched != Some(definition.kind) { return Verdict::Unknown; }
    }
    match definition.kind { PropertyKind::Static => Verdict::Static, PropertyKind::Dynamic | PropertyKind::External => Verdict::Runtime, PropertyKind::Selection => Verdict::Unknown }
}

pub(super) fn check_runtime_values(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    let mut budget = 100_000;
    let mut record = |id: &str, value: &CatalogueValue, key: String, path: String| {
        if value_missing(value) {
            let field = subject(id, path, "Catalogue value", "Katalogwert");
            report.push(open(format!("iso16757.4.4.5.runtimeValue.{key}"), "4", "4.5.2", copy("Catalogue runtime-property value", "Katalogwert einer Laufzeiteigenschaft"), &[field]));
            return;
        }
        let verdict = value_kind(&doc.catalogue, &doc.dictionary, id, &mut budget);
        let (status, explanation) = match verdict {
            Verdict::Static => (CheckStatus::Pass, copy("The recorded catalogue value has a static property kind. Other property requirements are assessed separately.", "Der erfasste Katalogwert hat eine statische Eigenschaftsart. Weitere Eigenschaftenanforderungen werden gesondert beurteilt.")),
            Verdict::Runtime => (CheckStatus::Fail, copy("Dynamic and external properties obtain values at runtime and must not carry a catalogue value.", "Dynamische und externe Eigenschaften erhalten Werte zur Laufzeit und dürfen keinen Katalogwert enthalten.")),
            Verdict::Unknown => (CheckStatus::UnverifiedBasis, copy("The property kind cannot be established from unique, consistent definitions within the review budget.", "Die Eigenschaftsart lässt sich nicht anhand eindeutiger, übereinstimmender Definitionen innerhalb des Prüfbudgets bestimmen.")),
        };
        report.push(assess(format!("iso16757.4.4.5.runtimeValue.{key}"), "4", "4.5.2", subject(id, path, id, id), copy("Catalogue runtime-property value", "Katalogwert einer Laufzeiteigenschaft"), explanation, status, q_dim(0.0), q_dim(0.0), Vec::new()));
    };
    for series in &doc.catalogue.product_series {
        for (id, value) in series.shared_property_values.iter() { record(id, value, format!("series.{}.{}", series.id, id), format!("catalogue.productSeries[id={}].sharedPropertyValues.{id}", series.id)); }
    }
    for product in &doc.catalogue.products {
        for (index, value) in product.static_properties.iter().enumerate() { record(&value.definition_id, &value.value, format!("product.{}.{index}", product.id), format!("catalogue.products[id={}].staticProperties[{index}]", product.id)); }
        for variant in &product.variants {
            for (index, value) in variant.property_values.iter().enumerate() { record(&value.definition_id, &value.value, format!("variant.{}.{}.{index}", product.id, variant.id), format!("catalogue.products[id={}].variants[id={}].propertyValues[{index}]", product.id, variant.id)); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(value: &serde_json::Value) -> PropertyKind {
        match value.as_str().unwrap() { "Static" => PropertyKind::Static, "Dynamic" => PropertyKind::Dynamic, "External" => PropertyKind::External, "Selection" => PropertyKind::Selection, _ => panic!("unsupported fixture kind") }
    }

    #[test]
    fn runtime_value_cases_reach_each_report_location() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("cases.json")).unwrap();
        let base = Iso16757Snapshot::reference_fixture();
        for case in cases {
            let mut doc = base.clone();
            doc.catalogue.property_definitions = case["definitions"].as_array().unwrap().iter().map(|row| {
                let mut value = base.catalogue.property_definitions[0].clone();
                value.id = row[0].as_str().unwrap().into(); value.kind = kind(&row[1]); value.dictionary_property_id = row[2].as_str().map(str::to_string); value
            }).collect();
            doc.dictionary.properties = case["dictionary"].as_array().unwrap().iter().map(|row| {
                let mut value = base.dictionary.properties[0].clone(); value.id = row[0].as_str().unwrap().into(); value.kind = kind(&row[1]); value
            }).collect();
            let mut value = base.catalogue.products[0].variants[0].property_values[0].clone();
            value.definition_id = "p".into();
            doc.catalogue.product_series[0].shared_property_values = semio_s_artifact_norm_iso16757_model::IdMap::from([("p".into(), value.value.clone())]);
            doc.catalogue.products[0].static_properties = vec![value.clone()];
            doc.catalogue.products[0].variants[0].property_values = vec![value];
            let mut report = CheckReport::default();
            check_runtime_values(&doc, &mut report);
            let expected = match case["expected"].as_str().unwrap() { "Static" => CheckStatus::Pass, "Runtime" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
            assert_eq!(report.checks.len(), 3, "{}", case["id"]);
            assert!(report.checks.iter().all(|check| check.status == expected), "{}", case["id"]);
        }
        assert_eq!(value_kind(&base.catalogue, &base.dictionary, "prop-dn", &mut 0), Verdict::Unknown);
    }
}
