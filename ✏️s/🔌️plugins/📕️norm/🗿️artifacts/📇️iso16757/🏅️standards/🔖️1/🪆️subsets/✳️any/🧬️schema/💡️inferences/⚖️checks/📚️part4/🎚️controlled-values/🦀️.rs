//! 🎚️ Explicit controlled-list value membership in an imported ISO 16757 catalogue.

use semio_s_artifact_norm_iso16757_checks_common::{assess, copy, entries::open, q_dim, subject};
use semio_s_artifact_norm_iso16757_model::{Iso16757Snapshot, CatalogueValue, part_4::Dictionary};
use semio_s_plugin_norm_compliance::{CheckReport, CheckStatus};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict { Member, NotMember, Context, Unknown }

fn membership(dictionary: &Dictionary, list_id: &str, value: &str, budget: &mut usize) -> Verdict {
    if list_id.trim().is_empty() { return Verdict::Unknown; }
    let mut list = None;
    for candidate in &dictionary.controlled_lists {
        let Some(next) = budget.checked_sub(1) else { return Verdict::Unknown }; *budget = next;
        if candidate.id == list_id {
            if list.is_some() { return Verdict::Unknown; }
            list = Some(candidate);
        }
    }
    let Some(list) = list else { return Verdict::Unknown };
    let mut found = false;
    for candidate in &list.values {
        let Some(next) = budget.checked_sub(1) else { return Verdict::Unknown }; *budget = next;
        found |= candidate == value;
    }
    if !found { Verdict::NotMember } else if list.context_subject_ids.is_empty() { Verdict::Member } else { Verdict::Context }
}

pub(super) fn check_controlled_values(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    let mut budget = 100_000;
    let mut record = |value: &CatalogueValue, id: String, path: String| {
        let CatalogueValue::Controlled { value, list_id } = value else { return };
        if value.trim().is_empty() {
            let field = subject(&id, path, "Controlled value", "Kontrollierter Wert");
            report.push(open(format!("iso16757.4.6.3.2.explicitValue.{id}"), "4", "6.3.2", copy("Referenced controlled value", "Referenzierter kontrollierter Wert"), &[field]));
            return;
        }
        let (status, explanation) = match membership(&doc.dictionary, list_id, value, &mut budget) {
            Verdict::Member => (CheckStatus::Pass, copy("The value occurs in its explicitly referenced unfiltered list. Other dictionary requirements are assessed separately.", "Der Wert ist in seiner ausdrücklich referenzierten ungefilterten Liste enthalten. Weitere Wörterbuchanforderungen werden gesondert beurteilt.")),
            Verdict::NotMember => (CheckStatus::Fail, copy("The value is absent from its explicitly referenced list.", "Der Wert fehlt in seiner ausdrücklich referenzierten Liste.")),
            Verdict::Context => (CheckStatus::UnverifiedBasis, copy("The value occurs in its referenced list, but the applicable subject context is not established by this check.", "Der Wert ist in seiner referenzierten Liste enthalten; der maßgebende Subjektkontext ist durch diese Prüfung nicht belegt.")),
            Verdict::Unknown => (CheckStatus::UnverifiedBasis, copy("The referenced list is missing, ambiguous or exceeds the review budget.", "Die referenzierte Liste fehlt, ist mehrdeutig oder überschreitet das Prüfbudget.")),
        };
        report.push(assess(format!("iso16757.4.6.3.2.explicitValue.{id}"), "4", "6.3.2", subject(&id, path, &id, &id), copy("Referenced controlled value", "Referenzierter kontrollierter Wert"), explanation, status, q_dim(0.0), q_dim(0.0), Vec::new()));
    };
    for series in &doc.catalogue.product_series {
        for (index, (_, value)) in series.shared_property_values.iter().enumerate() { record(value, format!("series.{}.{index}", series.id), format!("catalogue.productSeries[id={}].sharedPropertyValues", series.id)); }
    }
    for product in &doc.catalogue.products {
        for (index, value) in product.static_properties.iter().enumerate() { record(&value.value, format!("product.{}.{index}", product.id), format!("catalogue.products[id={}].staticProperties[{index}]", product.id)); }
        for variant in &product.variants {
            for (index, value) in variant.property_values.iter().enumerate() { record(&value.value, format!("variant.{}.{}.{index}", product.id, variant.id), format!("catalogue.products[id={}].variants[id={}].propertyValues[{index}]", product.id, variant.id)); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_norm_iso16757_model::{IdMap, part_4::ControlledValueList};

    #[test]
    fn explicit_list_cases_reach_every_value_location() {
        let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("cases.json")).unwrap();
        let base = Iso16757Snapshot::reference_fixture();
        for row in rows {
            let mut doc = base.clone();
            doc.dictionary.controlled_lists = row["lists"].as_array().unwrap().iter().map(|list| ControlledValueList {
                id: list["id"].as_str().unwrap().into(),
                values: list["values"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().into()).collect(),
                context_subject_ids: list["contexts"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().into()).collect(),
            }).collect();
            let value = CatalogueValue::Controlled { value: row["value"].as_str().unwrap().into(), list_id: row["list"].as_str().unwrap().into() };
            doc.catalogue.product_series[0].shared_property_values = IdMap::from([("controlled".into(), value.clone())]);
            let mut property = doc.catalogue.products[0].variants[0].property_values[0].clone(); property.value = value;
            doc.catalogue.products[0].static_properties = vec![property.clone()];
            doc.catalogue.products[0].variants[0].property_values = vec![property];
            let mut report = CheckReport::default(); check_controlled_values(&doc, &mut report);
            let expected = match row["expected"].as_str().unwrap() { "Member" => CheckStatus::Pass, "NotMember" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
            assert_eq!(report.checks.len(), 3, "{}", row["id"]);
            assert!(report.checks.iter().all(|check| check.status == expected), "{}", row["id"]);
        }
        assert_eq!(membership(&base.dictionary, "dn-list", "50", &mut 0), Verdict::Unknown);
    }
}
