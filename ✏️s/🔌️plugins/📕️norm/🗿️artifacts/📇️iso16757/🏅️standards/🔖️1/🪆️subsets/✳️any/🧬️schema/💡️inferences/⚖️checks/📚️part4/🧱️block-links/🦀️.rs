//! 🧱️ ISO 16757-4:2025 §4.4.3 hasBlock relationship endpoint review.

use semio_s_artifact_norm_iso16757_checks_common::{assess, copy, q_dim, subject};
use semio_s_artifact_norm_iso16757_model::{Iso16757Snapshot, part_4::{Dictionary, Relationship, RelationshipKind, SubjectKind}};
use semio_s_plugin_norm_compliance::{CheckReport, CheckStatus};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Verdict { Valid, Invalid, Unknown }

pub(super) fn endpoint(dict: &Dictionary, id: &str, budget: &mut usize) -> Option<SubjectKind> {
    if id.trim().is_empty() { return None; }
    let mut result = None;
    for item in &dict.subjects {
        *budget = budget.checked_sub(1)?;
        if item.id == id {
            if result.is_some() { return None; }
            result = Some(item.kind);
        }
    }
    result
}

fn block_link(dict: &Dictionary, relation: &Relationship, budget: &mut usize) -> Verdict {
    let (Some(source), Some(target)) = (endpoint(dict, &relation.source_id, budget), endpoint(dict, &relation.target_id, budget)) else { return Verdict::Unknown };
    use SubjectKind::*;
    let source = match source { ProductClass | CatalogueMetadata => Some(true), PropertyBlock | Port | Inlet | Outlet | InOutlet => Some(false), _ => None };
    let target = match target { PropertyBlock | Port | Inlet | Outlet | InOutlet => Some(true), ProductClass | CatalogueMetadata => Some(false), _ => None };
    match (source, target) {
        (Some(false), _) | (_, Some(false)) => Verdict::Invalid,
        (Some(true), Some(true)) => Verdict::Valid,
        _ => Verdict::Unknown,
    }
}

pub(super) fn check_block_links(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    let mut budget = 100_000;
    for relation in &doc.dictionary.relationships {
        if relation.kind != RelationshipKind::HasBlock { continue; }
        let verdict = block_link(&doc.dictionary, relation, &mut budget);
        let (status, explanation) = match verdict {
            Verdict::Valid => (CheckStatus::Pass, copy("The endpoints of the recorded 'Has block' relationship are a product or catalogue subject and a block subject. Other dictionary requirements are assessed separately.", "Die Endpunkte der erfassten Beziehung 'Hat Block' sind ein Produkt- oder Katalogsubjekt und ein Blocksubjekt. Weitere Wörterbuchanforderungen werden gesondert beurteilt.")),
            Verdict::Invalid => (CheckStatus::Fail, copy("An endpoint of the recorded 'Has block' relationship has an incompatible modeled subject kind. The source must be a product or catalogue subject and the target a block subject.", "Ein Endpunkt der erfassten Beziehung 'Hat Block' hat eine unvereinbare modellierte Subjektart. Die Quelle muss ein Produkt- oder Katalogsubjekt und das Ziel ein Blocksubjekt sein.")),
            Verdict::Unknown => (CheckStatus::UnverifiedBasis, copy("The endpoints of the 'Has block' relationship cannot be established from unique, explicitly mapped subjects within the review budget.", "Die Endpunkte der Beziehung 'Hat Block' lassen sich nicht anhand eindeutiger, ausdrücklich zugeordneter Subjekte innerhalb des Prüfbudgets bestimmen.")),
        };
        report.push(assess(format!("iso16757.4.4.3.blockLink.{}", relation.id), "4", "4.4.3", subject(&relation.id, format!("dictionary.relationships[id={}]", relation.id), &relation.id, &relation.id), copy("Dictionary block relationship", "Wörterbuch-Blockbeziehung"), explanation, status, q_dim(0.0), q_dim(0.0), Vec::new()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_norm_iso16757_model::Cardinality;

    #[test]
    fn block_link_cases_reach_report() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("cases.json")).unwrap();
        let base = Iso16757Snapshot::reference_fixture();
        for case in cases {
            let mut doc = base.clone();
            doc.dictionary.subjects = case["subjects"].as_array().unwrap().iter().map(|pair| {
                let mut item = base.dictionary.subjects[0].clone();
                item.id = pair[0].as_str().unwrap().into();
                item.kind = match pair[1].as_str().unwrap() {
                    "ProductClass" => SubjectKind::ProductClass, "CatalogueMetadata" => SubjectKind::CatalogueMetadata,
                    "PropertyBlock" => SubjectKind::PropertyBlock, "Port" => SubjectKind::Port,
                    "ProductGroup" => SubjectKind::ProductGroup, _ => panic!("unsupported fixture kind"),
                };
                item
            }).collect();
            doc.dictionary.relationships = vec![Relationship { id: "link".into(), kind: RelationshipKind::HasBlock, source_id: case["source"].as_str().unwrap().into(), target_id: case["target"].as_str().unwrap().into(), cardinality: Cardinality::optional() }];
            let mut report = CheckReport::default();
            check_block_links(&doc, &mut report);
            let status = match case["expected"].as_str().unwrap() { "Valid" => CheckStatus::Pass, "Invalid" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
            assert_eq!(report.checks[0].status, status, "{}", case["id"]);
        }
        let mut budget = 0;
        let relation = Relationship { id: "x".into(), kind: RelationshipKind::HasBlock, source_id: "a".into(), target_id: "b".into(), cardinality: Cardinality::optional() };
        assert_eq!(block_link(&base.dictionary, &relation, &mut budget), Verdict::Unknown);
    }
}
