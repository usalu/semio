//! 🧩️ ISO 16757-4:2025 §4.4.2 hasPart relationship endpoint review.

use super::block_links::{endpoint, Verdict};
use semio_s_artifact_norm_iso16757_checks_common::{assess, copy, q_dim, subject};
use semio_s_artifact_norm_iso16757_model::{Iso16757Snapshot, part_4::{Dictionary, Relationship, RelationshipKind, SubjectKind}};
use semio_s_plugin_norm_compliance::{CheckReport, CheckStatus};

fn part_link(dict: &Dictionary, relation: &Relationship, budget: &mut usize) -> Verdict {
    let (Some(source), Some(target)) = (endpoint(dict, &relation.source_id, budget), endpoint(dict, &relation.target_id, budget)) else { return Verdict::Unknown };
    use SubjectKind::*;
    match (source, target) {
        (ProductClass, ProductClass) | (CatalogueMetadata, CatalogueMetadata) | (PropertyBlock, PropertyBlock) => Verdict::Valid,
        (ProductClass | CatalogueMetadata | PropertyBlock, ProductClass | CatalogueMetadata | PropertyBlock) => Verdict::Invalid,
        _ => Verdict::Unknown,
    }
}

pub(super) fn check_part_links(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    let mut budget = 100_000;
    for relation in &doc.dictionary.relationships {
        if relation.kind != RelationshipKind::HasPart { continue; }
        let verdict = part_link(&doc.dictionary, relation, &mut budget);
        let (status, explanation) = match verdict {
            Verdict::Valid => (CheckStatus::Pass, copy("The endpoints of the recorded 'Has part' relationship have the same explicitly mapped subject kind. Other dictionary requirements are assessed separately.", "Die Endpunkte der erfassten Beziehung 'Hat Teil' haben dieselbe ausdrücklich zugeordnete Subjektart. Weitere Wörterbuchanforderungen werden gesondert beurteilt.")),
            Verdict::Invalid => (CheckStatus::Fail, copy("The endpoints of the recorded 'Has part' relationship have different explicitly mapped subject kinds; the relationship requires the same kind.", "Die Endpunkte der erfassten Beziehung 'Hat Teil' haben unterschiedliche ausdrücklich zugeordnete Subjektarten; die Beziehung erfordert dieselbe Art.")),
            Verdict::Unknown => (CheckStatus::UnverifiedBasis, copy("The kinds of the endpoints of the 'Has part' relationship cannot be established from unique, explicitly mapped subjects within the review budget.", "Die Arten der Endpunkte der Beziehung 'Hat Teil' lassen sich nicht anhand eindeutiger, ausdrücklich zugeordneter Subjekte innerhalb des Prüfbudgets bestimmen.")),
        };
        report.push(assess(format!("iso16757.4.4.2.partLink.{}", relation.id), "4", "4.4.2", subject(&relation.id, format!("dictionary.relationships[id={}]", relation.id), &relation.id, &relation.id), copy("Dictionary part relationship", "Wörterbuch-Teilbeziehung"), explanation, status, q_dim(0.0), q_dim(0.0), Vec::new()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_norm_iso16757_model::Cardinality;

    #[test]
    fn part_link_cases_reach_report() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("cases.json")).unwrap();
        let base = Iso16757Snapshot::reference_fixture();
        for case in cases {
            let mut doc = base.clone();
            doc.dictionary.subjects = case["subjects"].as_array().unwrap().iter().map(|pair| {
                let mut item = base.dictionary.subjects[0].clone();
                item.id = pair[0].as_str().unwrap().into();
                item.kind = match pair[1].as_str().unwrap() {
                    "ProductClass" => SubjectKind::ProductClass, "CatalogueMetadata" => SubjectKind::CatalogueMetadata,
                    "PropertyBlock" => SubjectKind::PropertyBlock, "ProductGroup" => SubjectKind::ProductGroup,
                    _ => panic!("unsupported fixture kind"),
                };
                item
            }).collect();
            doc.dictionary.relationships = vec![Relationship { id: "link".into(), kind: RelationshipKind::HasPart, source_id: case["source"].as_str().unwrap().into(), target_id: case["target"].as_str().unwrap().into(), cardinality: Cardinality::optional() }];
            let mut report = CheckReport::default();
            check_part_links(&doc, &mut report);
            let status = match case["expected"].as_str().unwrap() { "Valid" => CheckStatus::Pass, "Invalid" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
            assert_eq!(report.checks[0].status, status, "{}", case["id"]);
        }
        let mut budget = 0;
        let relation = Relationship { id: "x".into(), kind: RelationshipKind::HasPart, source_id: "a".into(), target_id: "b".into(), cardinality: Cardinality::optional() };
        assert_eq!(part_link(&base.dictionary, &relation, &mut budget), Verdict::Unknown);
    }
}
