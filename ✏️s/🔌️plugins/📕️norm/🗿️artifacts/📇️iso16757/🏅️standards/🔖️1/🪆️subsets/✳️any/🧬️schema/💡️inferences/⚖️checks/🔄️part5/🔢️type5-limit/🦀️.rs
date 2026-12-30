//! 🔢️ ISO 16757-5 Type 5 geometric element limit for supported static shapes.
//! @see https://standards.iteh.ai/catalog/standards/iso/11cac163-1770-4de9-b913-b5642ae60766/iso-16757-5-2025

use semio_s_artifact_norm_iso16757_checks_common::{assess, copy, q_dim, subject};
use semio_s_artifact_norm_iso16757_model::{Iso16757Snapshot, part_1::Type5Evidence, part_2::{count_type5_elements, solid::{MAX_CATALOGUE_NODES, MAX_SHAPE_NODES}}};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckReport, CheckStatus, drain_ndp_reads, ndp_number};
use std::collections::HashMap;

/// 📇️ The registry row that holds the largest number of geometric elements of a Type 5 shape.
const ELEMENT_LIMIT: &str = "ndp.iso16757-5.type5.max-elements";

pub(super) fn check_type5_limit(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    let mut counts = HashMap::new();
    let limit = ndp_number(ELEMENT_LIMIT, AnnexChoice::En);
    let basis = drain_ndp_reads();
    let mut remaining = MAX_CATALOGUE_NODES;
    for product in &doc.catalogue.products {
        let path = format!("catalogue.products[id={}]", product.id);
        let mut record = |key: String, path: String, evidence: &Type5Evidence| {
            let count = counts.entry(evidence.geometry_id.clone()).or_insert_with(|| count_type5_elements(&doc.geometry, &evidence.geometry_id, remaining.min(MAX_SHAPE_NODES), |_| { remaining -= 1; true }));
            let (status, explanation, actual) = match count {
                Ok(n) => (if *n as f64 <= limit { CheckStatus::Pass } else { CheckStatus::Fail }, copy(format!("The supported static Type 5 shape contains {n} geometric elements; the limit is {limit}. Class recognition and other requirements are assessed separately."), format!("Die unterstützte statische Typ-5-Form enthält {n} geometrische Elemente; der Grenzwert ist {limit}. Klassenerkennung und weitere Anforderungen werden gesondert beurteilt.")), *n as f64),
                Err(_) => (CheckStatus::UnverifiedBasis, copy("The element count cannot be established for this shape. Resolve it as supported static solids and unions for this assessment.", "Die Elementanzahl dieser Form kann nicht bestimmt werden. Für diese Beurteilung die Form als unterstützte statische Körper und Vereinigungen auflösen."), 0.0),
            };
            report.push(assess(format!("iso16757.5.type5.elements.{key}"), "5", "5.4", subject(&key, path, &key, &key), copy("Type 5 geometric element limit", "Grenzwert geometrischer Elemente für Typ 5"), explanation, status, q_dim(actual), q_dim(limit), Vec::new()).citing(&basis));
        };
        if let Some(evidence) = product.type5.as_ref() { record(product.id.clone(), format!("{path}.type5"), evidence); }
        for variant in &product.variants {
            if let Some(evidence) = variant.type5.as_ref() { record(format!("{}/{}", product.id, variant.id), format!("{path}.variants[id={}].type5", variant.id), evidence); }
        }
    }
}

#[cfg(test)]
#[test]
fn shared_limit_cases() {
    use semio_s_artifact_norm_iso16757_model::part_2::{BooleanOperator, GeometryNode};
    let mut doc = Iso16757Snapshot::default();
    let id = doc.geometry.objects.keys().next().unwrap().clone();
    let primitive = |kind: &str, valid: bool| {
        let mut parameters: semio_s_artifact_norm_iso16757_model::IdMap<f64> = Default::default();
        parameters.cold_insert("width".into(), if valid { 1.0 } else { -1.0 });
        parameters.cold_insert("height".into(), 1.0);
        parameters.cold_insert("depth".into(), 1.0);
        GeometryNode::Primitive { kind: kind.into(), parameters }
    };
    for row in include_str!("cases.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let shape = match fields[1] {
            "box" | "binding" => primitive("box", true),
            "invalid" => primitive("box", false),
            "unknown" => primitive("custom", true),
            "union3" | "union4" => GeometryNode::Boolean { operator: BooleanOperator::Union, children: (0..if fields[1] == "union3" { 3 } else { 4 }).map(|_| primitive("box", true)).collect() },
            "difference" => GeometryNode::Boolean { operator: BooleanOperator::Difference, children: vec![primitive("box", true), primitive("box", true)] },
            "empty" => GeometryNode::Boolean { operator: BooleanOperator::Union, children: vec![] },
            _ => unreachable!(),
        };
        let geometry = doc.geometry.objects.get_mut(&id).unwrap();
        geometry.shape = Some(shape);
        geometry.parameter_bindings = Default::default();
        if fields[1] == "binding" { geometry.parameter_bindings.cold_insert("width".into(), "x".into()); }
        let count = count_type5_elements(&doc.geometry, &id, 100, |_| true);
        assert_eq!(count.ok(), fields[2].parse::<usize>().ok(), "{}", fields[0]);
        doc.catalogue.products[0].type5 = Some(Type5Evidence { geometry_id: id.clone(), recognition: None });
        doc.catalogue.products[0].variants[0].type5 = Some(Type5Evidence { geometry_id: id.clone(), recognition: None });
        let mut report = CheckReport::default();
        check_type5_limit(&doc, &mut report);
        let expected = match fields[3] { "Pass" => CheckStatus::Pass, "Fail" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
        assert_eq!(report.checks[0].status, expected, "{}", fields[0]);
        assert_eq!(report.checks[1].status, expected, "{} variant", fields[0]);
        for check in &report.checks {
            assert_eq!((check.ndps().as_slice(), check.limit.value), (&[ELEMENT_LIMIT.to_owned()][..], 3.0), "{}", fields[0]);
        }
    }
}
