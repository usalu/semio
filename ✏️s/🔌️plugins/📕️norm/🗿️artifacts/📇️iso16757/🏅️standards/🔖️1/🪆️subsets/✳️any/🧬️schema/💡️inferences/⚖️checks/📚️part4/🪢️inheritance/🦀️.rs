//! 🪢️ ISO 16757-4:2025 §§4.3.1 and 4.4.1 inherited properties of imported product subjects.

use semio_s_artifact_norm_iso16757_checks_common::{assess, copy, q_dim, quoted, subject};
use semio_s_artifact_norm_iso16757_model::{Iso16757Snapshot, part_4::{Dictionary, RelationshipKind, Subject, SubjectKind}};
use semio_s_plugin_norm_compliance::{CheckReport, CheckStatus};
use std::collections::HashSet;

const MAX_WORK: usize = 100_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Incomplete { Ambiguous, MultipleParents, Budget }

fn spend(work: &mut usize) -> Result<(), Incomplete> {
    *work = work.checked_sub(1).ok_or(Incomplete::Budget)?;
    Ok(())
}

fn product_subject<'a>(dict: &'a Dictionary, id: &str, work: &mut usize) -> Result<&'a Subject, Incomplete> {
    let mut found = None;
    for subject in &dict.subjects {
        spend(work)?;
        if subject.id == id {
            if found.is_some() || subject.kind != SubjectKind::ProductClass { return Err(Incomplete::Ambiguous); }
            found = Some(subject);
        }
    }
    found.ok_or(Incomplete::Ambiguous)
}

fn inherited_properties(dict: &Dictionary, root: &str, work: &mut usize) -> Result<Vec<String>, Incomplete> {
    let mut active = HashSet::new();
    let mut done = HashSet::new();
    let mut ancestors = HashSet::new();
    let mut pending = vec![(root, false)];
    while let Some((id, exit)) = pending.pop() {
        spend(work)?;
        if exit { active.remove(id); done.insert(id); continue; }
        if done.contains(id) { continue; }
        if !active.insert(id) { return Err(Incomplete::Ambiguous); }
        product_subject(dict, id, work)?;
        if id != root { ancestors.insert(id); }
        pending.push((id, true));
        let mut parents = 0;
        for relation in &dict.relationships {
            spend(work)?;
            if relation.kind == RelationshipKind::IsSubtypeOf && relation.source_id == id {
                parents += 1;
                if parents > 1 { return Err(Incomplete::MultipleParents); }
                pending.push((relation.target_id.as_str(), false));
            }
        }
    }
    let mut properties = HashSet::new();
    for property in &dict.properties {
        spend(work)?;
        let mut inherited = false;
        for id in &property.applicable_subject_ids {
            spend(work)?;
            inherited |= ancestors.contains(id.as_str());
        }
        if inherited && (property.id.trim().is_empty() || !properties.insert(property.id.clone())) { return Err(Incomplete::Ambiguous); }
    }
    let mut properties: Vec<_> = properties.into_iter().collect();
    properties.sort();
    Ok(properties)
}

pub(super) fn check_inherited_product_properties(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    let mut work = MAX_WORK;
    for item in &doc.dictionary.subjects {
        if item.kind != SubjectKind::ProductClass { continue; }
        let result = inherited_properties(&doc.dictionary, &item.id, &mut work);
        let (status, explanation, count) = match &result {
            Ok(properties) => {
                let names = quoted(properties.iter().take(3).map(|id| id.chars().take(80).collect::<String>()));
                let first = if names.is_empty() { copy(" (0 = none)", " (0 = keine)") } else { copy(format!(", first {names}"), format!(", zuerst {names}")) };
                (CheckStatus::Info, copy(
                    format!("Properties inherited through recorded subtype relationships of product subjects: {}{}. This count does not establish a complete data template.", properties.len(), first.en),
                    format!("Über erfasste Untertypbeziehungen von Produktsubjekten geerbte Eigenschaften: {}{}. Diese Anzahl belegt keine vollständige Datenvorlage.", properties.len(), first.de),
                ), properties.len() as f64)
            },
            Err(Incomplete::Ambiguous) => (CheckStatus::UnverifiedBasis, copy(
                "The inherited properties cannot be established because a reachable subject is missing, duplicated, cyclic or not modeled as a product class, or a property identity is ambiguous.",
                "Die geerbten Eigenschaften sind nicht bestimmbar, weil ein erreichbares Subjekt fehlt, doppelt, zyklisch oder nicht als Produktklasse modelliert ist oder eine Eigenschaftskennung mehrdeutig ist.",
            ), 0.0),
            Err(Incomplete::MultipleParents) => (CheckStatus::Fail, copy(
                "A reachable product subject is a subtype of more than one parent; ISO 16757-4:2025 4.4.1 allows at most one.",
                "Ein erreichbares Produktsubjekt hat mehr als ein Obersubjekt; ISO 16757-4:2025 4.4.1 erlaubt höchstens eines.",
            ), 0.0),
            Err(Incomplete::Budget) => (CheckStatus::UnverifiedBasis, copy(
                "The dictionary inheritance review exceeded its work budget; remaining subjects are unverified.",
                "Die Prüfung der Wörterbuchvererbung überschritt ihr Arbeitsbudget; die verbleibenden Subjekte sind ungeprüft.",
            ), 0.0),
        };
        report.push(assess(
            format!("iso16757.4.4.1.inherited.{}", item.id), "4", "4.4.1",
            subject(&item.id, format!("dictionary.subjects[id={}]", item.id), &item.id, &item.id),
            copy("Inherited product-subject properties", "Geerbte Produktsubjekt-Eigenschaften"), explanation,
            status, q_dim(count), q_dim(0.0), Vec::new(),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_norm_iso16757_model::{Cardinality, part_4::Relationship};

    #[test]
    fn imported_subtype_inheritance_matches_neutral_cases() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("cases.json")).unwrap();
        let base = Iso16757Snapshot::reference_fixture();
        for case in cases {
            let mut doc = base.clone();
            doc.dictionary.subjects = case["subjects"].as_array().unwrap().iter().map(|id| {
                let mut subject = base.dictionary.subjects[0].clone();
                subject.id = id.as_str().unwrap().into();
                subject.kind = SubjectKind::ProductClass;
                subject
            }).collect();
            doc.dictionary.relationships = case["edges"].as_array().unwrap().iter().enumerate().map(|(index, pair)| Relationship {
                id: index.to_string(), kind: RelationshipKind::IsSubtypeOf, source_id: pair[0].as_str().unwrap().into(), target_id: pair[1].as_str().unwrap().into(), cardinality: Cardinality::optional(),
            }).collect();
            doc.dictionary.properties = case["properties"].as_array().unwrap().iter().map(|pair| {
                let mut property = base.dictionary.properties[0].clone();
                property.id = pair[0].as_str().unwrap().into();
                property.applicable_subject_ids = vec![pair[1].as_str().unwrap().into()];
                property
            }).collect();
            let mut work = MAX_WORK;
            let result = inherited_properties(&doc.dictionary, case["root"].as_str().unwrap(), &mut work).ok();
            let expected = case["inherited"].as_array().map(|list| list.iter().map(|id| id.as_str().unwrap().to_string()).collect::<Vec<_>>());
            assert_eq!(result, expected, "{}", case["id"]);
            let mut report = CheckReport::default();
            check_inherited_product_properties(&doc, &mut report);
            let check = report.checks.iter().find(|check| check.id == format!("iso16757.4.4.1.inherited.{}", case["root"].as_str().unwrap())).unwrap();
            assert_eq!(check.status, if expected.is_some() { CheckStatus::Info } else if case["id"] == "diamond" { CheckStatus::Fail } else { CheckStatus::UnverifiedBasis }, "{}", case["id"]);
            if let Some(expected) = &expected { assert_eq!(check.computed.value, expected.len() as f64); }
        }
        let mut exhausted = 0;
        assert_eq!(inherited_properties(&base.dictionary, "subject-valve", &mut exhausted), Err(Incomplete::Budget));
    }
}
