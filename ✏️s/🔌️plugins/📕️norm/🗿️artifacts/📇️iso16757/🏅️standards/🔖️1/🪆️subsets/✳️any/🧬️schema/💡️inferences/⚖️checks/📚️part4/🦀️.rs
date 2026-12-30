//! 📚️ ISO 16757-4 dictionary structure, constraints, ISO 12006 mappings.

use semio_s_artifact_norm_iso16757_checks_common::{Section, ALL_FACETS, assess, copy, fail, na, pass, q_dim, range_width, subject, controlled_ordinal, reference_slot_score, value_text};
use semio_s_plugin_norm_compliance::{CheckReport, CheckStatus, Remedy, RemedyBound, SubjectRef};
use semio_s_artifact_norm_iso16757_checks_common::entries::{confirm, dimension_missing, open, zero_note};
use semio_s_artifact_norm_iso16757_checks_common::part_libraries::part_4::{self as helpers, DictionaryIssue, RelationshipEnd};
use semio_s_artifact_norm_iso16757_checks_common::words::{axis_word, choice, place_note, RELATIONSHIP_KIND_ROWS, SUBJECT_KIND_ROWS};
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
use std::collections::BTreeSet;

#[path = "🪢️inheritance/🦀️.rs"]
mod inheritance;

#[path = "🧱️block-links/🦀️.rs"]
mod block_links;

#[path = "🧩️part-links/🦀️.rs"]
mod part_links;

#[path = "⏱️runtime-values/🦀️.rs"]
mod runtime_values;

#[path = "🔗️property-kind/🦀️.rs"]
mod property_kind;

#[path = "🎚️controlled-values/🦀️.rs"]
mod controlled_values;

/// 🧮️ The sections of Part 4 in report order.
pub const SECTIONS: &[Section] = &[
    Section { id: "dictionary-typing", reads: ALL_FACETS, run: |d, r| check_dictionary_typing(d, r) },
    Section { id: "inherited-product-properties", reads: &["dictionary"], run: inheritance::check_inherited_product_properties },
    Section { id: "block-links", reads: &["dictionary"], run: block_links::check_block_links },
    Section { id: "part-links", reads: &["dictionary"], run: part_links::check_part_links },
    Section { id: "runtime-values", reads: &["catalogue", "dictionary"], run: runtime_values::check_runtime_values },
    Section { id: "property-kind", reads: &["catalogue", "dictionary"], run: property_kind::check_property_kinds },
    Section { id: "controlled-values", reads: &["catalogue", "dictionary"], run: controlled_values::check_controlled_values },
    Section { id: "dictionary-structure", reads: &["dictionary", "catalogue.descriptiveObjects"], run: |d, r| check_dictionary_structure(d, r) },
];

/// 🪪️ The identifiers of the dictionary that are not entered, those of its subjects first.
fn blank_ids(dictionary: &semio_s_artifact_norm_iso16757_model::part_4::Dictionary) -> Vec<SubjectRef> {
    let subjects = dictionary.subjects.iter().enumerate().map(|(index, entry)| (format!("subjects[{index}]"), &entry.id, ("a dictionary subject", "eines Wörterbuchsubjekts")));
    let meta_subjects = dictionary.meta_subjects.iter().enumerate().map(|(index, entry)| (format!("metaSubjects[{index}]"), &entry.id, ("a meta subject", "eines Metasubjekts")));
    let relationships = dictionary.relationships.iter().enumerate().map(|(index, entry)| (format!("relationships[{index}]"), &entry.id, ("a relationship", "einer Beziehung")));
    let properties = dictionary.properties.iter().enumerate().map(|(index, entry)| (format!("properties[{index}]"), &entry.id, ("a dictionary property", "einer Wörterbucheigenschaft")));
    let lists = dictionary.controlled_lists.iter().enumerate().map(|(index, entry)| (format!("controlledLists[{index}]"), &entry.id, ("a controlled list", "einer kontrollierten Liste")));
    let ids = subjects.chain(meta_subjects).chain(relationships).chain(properties).chain(lists);
    ids.filter(|(_, id, _)| id.trim().is_empty()).map(|(entry, _, (en, de))| subject("dictionary", format!("dictionary.{entry}.id"), format!("Identifier of {en}"), format!("Kennung {de}"))).collect()
}

/// 🩹️ The remedy at the entry an issue of the dictionary structure lies in.
fn relationship_remedy(issue: &DictionaryIssue, dictionary: &semio_s_artifact_norm_iso16757_model::part_4::Dictionary) -> Remedy {
    match issue {
        DictionaryIssue::SubtypeCycle => Remedy::advisory(subject("dictionary", "dictionary.relationships", "Relationships", "Beziehungen"), copy("Remove one subtype relationship of the cycle.", "Eine Untertypbeziehung des Kreises entfernen.")),
        DictionaryIssue::Cardinality { relationship } => Remedy::advisory(
            subject("dictionary", format!("dictionary.relationships[id={relationship}].cardinality.min"), "Smallest number of targets", "Kleinste Anzahl der Ziele"),
            copy("Enter a cardinality that allows one target.", "Eine Kardinalität eintragen, die ein Ziel zulässt."),
        ),
        DictionaryIssue::UnknownSubject { relationship, end, .. } => {
            let (field, en, de, (side, seite)) = match end {
                RelationshipEnd::Source => ("sourceId", "Relationship source", "Beziehungsquelle", ("source", "Quelle")),
                RelationshipEnd::Target => ("targetId", "Relationship target", "Beziehungsziel", ("target", "Ziel")),
            };
            Remedy::one_of(
                subject("dictionary", format!("dictionary.relationships[id={relationship}].{field}"), en, de),
                dictionary.subjects.iter().map(|entry| entry.id.clone()).collect(),
                copy(format!("Choose an existing dictionary subject as the {side} of the relationship '{relationship}'."), format!("Ein vorhandenes Wörterbuchsubjekt als {seite} der Beziehung '{relationship}' wählen.")),
            )
        }
    }
}

/// 🌳️ The dictionary relationship structure and the ISO 12006-3 mapping.
fn check_dictionary_structure(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    let dictionary = &doc.dictionary;
    let issues = helpers::validate_dictionary(dictionary);
    let blank = blank_ids(dictionary);
    if issues.is_empty() && !blank.is_empty() {
        report.push(open("iso16757.4.4.3.structure", "4", "4.2", copy("Dictionary structure", "Wörterbuchstruktur"), &blank));
    } else if issues.is_empty() {
        let note = zero_note(dictionary.relationships.is_empty());
        report.push(pass(
            "iso16757.4.4.3.structure",
            "4",
            "4.2",
            subject("dictionary", "dictionary", "Dictionary", "Wörterbuch"),
            copy("Dictionary structure", "Wörterbuchstruktur"),
            copy(
                format!("{}{} dictionary relationships are acyclic with resolvable endpoints.", dictionary.relationships.len(), note.en),
                format!("{}{} Wörterbuchbeziehungen sind azyklisch mit auflösbaren Endpunkten.", dictionary.relationships.len(), note.de),
            ),
        ));
    } else {
        for issue in &issues {
            let (en, de) = issue.words();
            report.push(fail(
                format!("iso16757.4.4.3.{}", issue.code()),
                "4",
                "4.2",
                subject("dictionary", "dictionary.relationships", "Dictionary", "Wörterbuch"),
                copy("Dictionary structure", "Wörterbuchstruktur"),
                copy(format!("The dictionary structure is not valid: {en}."), format!("Die Wörterbuchstruktur ist nicht gültig: {de}.")),
                vec![relationship_remedy(issue, dictionary)],
            ));
        }
    }

    if dictionary.subjects.is_empty() {
        report.push(na(
            "iso16757.4.5.1.mapping",
            "4",
            "5.1",
            subject("dictionary", "dictionary.subjects", "Dictionary subjects", "Wörterbuchsubjekte"),
            copy("ISO 12006-3 mapping", "ISO-12006-3-Abbildung"),
            copy("Dictionary has no subjects to map.", "Wörterbuch hat keine Subjekte zum Abbilden."),
        ));
    } else {
        let mappings = helpers::to_iso12006_mappings(dictionary);
        let unmapped: Vec<SubjectRef> = blank.into_iter().filter(|field| field.path.starts_with("dictionary.subjects")).collect();
        if !unmapped.is_empty() {
            report.push(open("iso16757.4.5.1.mapping", "4", "5.1", copy("ISO 12006-3 mapping", "ISO-12006-3-Abbildung"), &unmapped));
        } else if mappings.len() == dictionary.subjects.len() {
            report.push(pass(
                "iso16757.4.5.1.mapping",
                "4",
                "5.1",
                subject("dictionary", "dictionary.subjects", "Dictionary subjects", "Wörterbuchsubjekte"),
                copy("ISO 12006-3 mapping", "ISO-12006-3-Abbildung"),
                copy(
                    format!("Every dictionary subject has an ISO 12006-3 mapping URI. Number of subjects: {}.", mappings.len()),
                    format!("Jedes Wörterbuch-Subjekt hat eine ISO-12006-3-Abbildungs-URI. Anzahl der Subjekte: {}.", mappings.len()),
                ),
            ));
        } else {
            report.push(assess(
                "iso16757.4.5.1.mapping",
                "4",
                "5.1",
                subject("dictionary", "dictionary.subjects", "Dictionary subjects", "Wörterbuchsubjekte"),
                copy("ISO 12006-3 mapping", "ISO-12006-3-Abbildung"),
                copy(
                    format!("Mapped {} of {} subjects to ISO 12006-3.", mappings.len(), dictionary.subjects.len()),
                    format!("{} von {} Subjekten nach ISO 12006-3 abgebildet.", mappings.len(), dictionary.subjects.len()),
                ),
                CheckStatus::Fail,
                q_dim(mappings.len() as f64),
                q_dim(dictionary.subjects.len() as f64),
                vec![Remedy::advisory(
                    subject("dictionary", "dictionary.subjects", "Dictionary subjects", "Wörterbuchsubjekte"),
                    copy("Ensure every dictionary subject is included in the ISO 12006-3 mapping set.", "Jedes Wörterbuchsubjekt in die ISO-12006-3-Abbildungsmenge aufnehmen."),
                )],
            ));
        }
    }

    if dictionary.controlled_lists.is_empty() {
        report.push(na(
            "iso16757.4.6.3.2.controlled",
            "4",
            "6.3.2",
            subject("dictionary", "dictionary.controlledLists", "Controlled lists", "Kontrollierte Listen"),
            copy("Controlled value lists", "Kontrollierte Wertelisten"),
            copy("No controlled value lists declared.", "Keine kontrollierten Wertelisten deklariert."),
        ));
    }

    let mut failed = 0u32;
    for list in &dictionary.controlled_lists {
        let contexts = if list.context_subject_ids.is_empty() {
            dictionary.subjects.iter().map(|s| s.id.clone()).collect::<Vec<_>>()
        } else {
            list.context_subject_ids.clone()
        };
        for ctx in &contexts {
            if !list.values.is_empty() && !helpers::offers_values(list, ctx, dictionary) {
                failed += 1;
                report.push(fail(
                    format!("iso16757.4.6.3.2.{}.{}", list.id, ctx),
                    "4",
                    "6.3.2",
                    subject(&list.id, format!("dictionary.controlledLists[id={}]", list.id), &list.id, &list.id),
                    copy("Context-filtered controlled values", "Kontextgefilterte kontrollierte Werte"),
                    copy(
                        format!("Controlled list '{}' yields no values for subject context '{}'.", list.id, ctx),
                        format!("Kontrollierte Liste '{}' liefert keine Werte für Subjektkontext '{}'.", list.id, ctx),
                    ),
                    vec![Remedy {
                        target: subject(&list.id, format!("dictionary.controlledLists[id={}].contextSubjectIds", list.id), &list.id, &list.id),
                        current: q_dim(0.0),
                        required: q_dim(1.0),
                        bound: RemedyBound::OneOf,
                        options: Vec::new(),
                        action: copy(
                            format!("Choose the context subjects of '{}' among '{ctx}' and its subtypes, or clear the context.", list.id),
                            format!("Die Kontext-Subjekte von '{}' unter '{ctx}' und seinen Untertypen wählen oder den Kontext leeren.", list.id),
                        ),
                        applicable: true,
                    }],
                ));
            }
        }
    }

    for media in &doc.catalogue.descriptive_objects {
        let ok = !media.id.trim().is_empty() && !media.media_type.trim().is_empty() && !media.uri.trim().is_empty();
        if ok {
            report.push(pass(
                format!("iso16757.4.media.{}", media.id),
                "1",
                "7.4",
                subject(&media.id, format!("catalogue.descriptiveObjects[id={}]", media.id), &media.id, &media.id),
                copy("Descriptive media", "Beschreibende Medien"),
                copy(
                    format!("Descriptive object '{}' has the MIME type '{}' and a URI.", media.id, media.media_type),
                    format!("Beschreibendes Objekt '{}' hat den MIME-Typ '{}' und eine URI.", media.id, media.media_type),
                ),
            ));
        } else {
            report.push(fail(
                format!("iso16757.4.media.{}", media.id),
                "1",
                "7.4",
                subject(&media.id, format!("catalogue.descriptiveObjects[id={}].uri", media.id), &media.id, &media.id),
                copy("Descriptive media", "Beschreibende Medien"),
                copy(
                    format!("Descriptive object '{}' needs an id, a MIME type and a URI.", media.id),
                    format!("Beschreibendes Objekt '{}' braucht eine Id, einen MIME-Typ und eine URI.", media.id),
                ),
                vec![Remedy {
                    target: subject(&media.id, format!("catalogue.descriptiveObjects[id={}].uri", media.id), &media.id, &media.id),
                    current: q_dim(0.0),
                    required: q_dim(1.0),
                    bound: RemedyBound::OneOf,
                    options: Vec::new(),
                    action: copy(
                        format!("Enter the URI and the MIME type of the descriptive object '{}'.", media.id),
                        format!("URI und MIME-Typ des beschreibenden Objekts '{}' eingeben.", media.id),
                    ),
                    applicable: true,
                }],
            ));
        }
    }

    if failed == 0 && !dictionary.controlled_lists.is_empty() {
        report.push(assess(
            "iso16757.4.6.3.2.controlled", "4", "6.3.2",
            subject("dictionary", "dictionary.controlledLists", "Controlled lists", "Kontrollierte Listen"),
            copy("Controlled value lists", "Kontrollierte Wertelisten"),
            copy("Complete context-filtered list applicability remains unverified; explicitly referenced values are assessed separately.", "Die vollständige kontextgefilterte Listenanwendbarkeit bleibt ungeprüft; ausdrücklich referenzierte Werte werden gesondert beurteilt."),
            CheckStatus::UnverifiedBasis, q_dim(0.0), q_dim(0.0), Vec::new(),
        ));
    }

    {
        let subject_ids: BTreeSet<_> = dictionary.subjects.iter().map(|s| s.id.clone()).chain(dictionary.meta_subjects.iter().map(|s| s.id.clone())).collect();
        for rel in &dictionary.relationships {
            for (field, target) in [("sourceId", &rel.source_id), ("targetId", &rel.target_id)] {
                let ok = subject_ids.contains(target);
                report.push(assess(
                    format!("iso16757.4.4.relEndpoint.{}.{}", rel.id, field),
                    "4",
                    "4.4",
                    subject(&rel.id, format!("dictionary.relationships[id={}].{}", rel.id, field), &rel.id, &rel.id),
                    copy("Dictionary relationship endpoint", "Wörterbuch-Beziehungsendpunkt"),
                    copy(
                        format!("The {} '{}' of relationship '{}' {}.", if field == "sourceId" { "source" } else { "target" }, target, rel.id, if ok { "exists" } else { "is unknown" }),
                        format!("{} '{}' der Beziehung '{}' ist {}.", if field == "sourceId" { "Die Quelle" } else { "Das Ziel" }, target, rel.id, if ok { "vorhanden" } else { "unbekannt" }),
                    ),
                    if ok { CheckStatus::Pass } else { CheckStatus::Fail },
                    q_dim(1.0),
                    q_dim(1.0),
                    if ok {
                        Vec::new()
                    } else {
                        vec![Remedy::one_of(
                            subject(&rel.id, format!("dictionary.relationships[id={}].{}", rel.id, field), &rel.id, &rel.id),
                            subject_ids.iter().cloned().collect(),
                            copy("Choose an existing subject.", "Ein vorhandenes Subjekt wählen."),
                        )]
                    },
                ));
            }
            let max_c = rel.cardinality.max.unwrap_or(u32::MAX) as f64;
            let min_c = rel.cardinality.min as f64;
            if min_c > max_c {
                let bound = |name: &str| subject(&rel.id, format!("dictionary.relationships[id={}].cardinality.{name}", rel.id), &rel.id, &rel.id);
                report.push(fail(
                    format!("iso16757.4.4.relCard.{}", rel.id),
                    "4",
                    "4.4",
                    bound("max"),
                    copy("Dictionary relationship cardinality", "Wörterbuch-Beziehungskardinalität"),
                    copy(format!("Relationship '{}' cardinality min {min_c} exceeds max {max_c}.", rel.id), format!("Beziehung '{}' Kardinalität min {} überschreitet max {}.", rel.id, semio_s_plugin_norm_compliance::german_number(format_args!("{min_c}")), semio_s_plugin_norm_compliance::german_number(format_args!("{max_c}")))),
                    vec![Remedy::at_least(bound("max"), q_dim(max_c), q_dim(min_c), copy("Raise the largest number to the smallest or above.", "Die größte Anzahl mindestens auf die kleinste anheben."))],
                ));
                continue;
            }
            if rel.cardinality.max == Some(0) {
                let field = subject(&rel.id, format!("dictionary.relationships[id={}].cardinality.max", rel.id), "Largest number of targets", "Größte Anzahl der Ziele");
                report.push(confirm(format!("iso16757.4.4.relCard.{}", rel.id), "4", "4.4", copy("Dictionary relationship cardinality", "Wörterbuch-Beziehungskardinalität"), &[field]));
                continue;
            }
            let note = zero_note(rel.cardinality.min == 0);
            report.push(assess(
                format!("iso16757.4.4.relCard.{}", rel.id),
                "4",
                "4.4",
                subject(&rel.id, format!("dictionary.relationships[id={}].cardinality.max", rel.id), &rel.id, &rel.id),
                copy("Dictionary relationship cardinality", "Wörterbuch-Beziehungskardinalität"),
                copy(
                    format!("Relationship '{}' cardinality [{min_c}{}, {max_c}]; the value shown is the width of the range.", rel.id, note.en),
                    format!("Beziehung '{}' Kardinalität [{}{}; {}]; der gezeigte Wert ist die Breite des Bereichs.", rel.id, semio_s_plugin_norm_compliance::german_number(format_args!("{min_c}")), note.de, semio_s_plugin_norm_compliance::german_number(format_args!("{max_c}"))),
                ),
                CheckStatus::Pass,
                q_dim(range_width(Some(min_c), rel.cardinality.max.map(f64::from))),
                q_dim(0.0),
                Vec::new(),
            ));
        }
    }

}

/// 📚️ Part 4 §4.2–4.5 and §5.1 — dictionary reference, property typing, controlled lists, relationship endpoints.
fn check_dictionary_typing(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    let dict = &doc.dictionary;
    check_dictionary_subjects_and_relationships(report, dict);
    check_dictionary_properties(report, dict);
    let subject_ids = check_dictionary_values_and_catalogue_tokens(doc, report, dict);
    check_dictionary_references(report, dict, &subject_ids);
}

/// 🧱️ Checks the dictionary structure, the subject id uniqueness and the relationships of the dictionary.
fn check_dictionary_subjects_and_relationships(report: &mut CheckReport, dict: &semio_s_artifact_norm_iso16757_model::part_4::Dictionary) {
    if dict.reference.id.trim().is_empty() || dict.reference.version.trim().is_empty() {
        report.push(fail(
            "iso16757.4.4.3.reference",
            "4",
            "4.2",
            subject("dictionary", "dictionary.reference.id", "Dictionary", "Wörterbuch"),
            copy("Dictionary reference", "Wörterbuch-Referenz"),
            copy("The dictionary reference needs an id and a version (Part 4 §4.2).", "Die Wörterbuch-Referenz braucht eine Id und eine Version (Teil 4 §4.2)."),
            vec![Remedy {
                target: subject("dictionary", "dictionary.reference.id", "Dictionary", "Wörterbuch"),
                current: q_dim(0.0),
                required: q_dim(1.0),
                bound: RemedyBound::OneOf,
                options: vec![],
                action: copy("Enter the id and the version of the dictionary.", "Id und Version des Wörterbuchs eingeben."),
                applicable: true,
            }],
        ));
    } else {
        report.push(assess(
            "iso16757.4.4.3.reference",
            "4",
            "4.2",
            subject("dictionary", "dictionary.reference.version", "Dictionary", "Wörterbuch"),
            copy("Dictionary reference", "Wörterbuch-Referenz"),
            copy(
                format!("Dictionary reference {}@{} is set.", dict.reference.id, dict.reference.version),
                format!("Wörterbuch-Referenz {}@{} ist gesetzt.", dict.reference.id, dict.reference.version),
            ),
            CheckStatus::Pass,
            q_dim(1.0),
            q_dim(1.0),
            Vec::new(),
        ));
    }
    let mut subject_ids = BTreeSet::new();
    for s in &dict.subjects {
        if !subject_ids.insert(s.id.clone()) {
            report.push(fail(
                format!("iso16757.4.4.3.subjectDup.{}", s.id),
                "4",
                "4.3",
                subject(&s.id, format!("dictionary.subjects[id={}].id", s.id), &s.id, &s.id),
                copy("Subject id uniqueness", "Subjekt-Id-Eindeutigkeit"),
                copy(format!("Duplicate dictionary subject id '{}'.", s.id), format!("Doppelte Wörterbuch-Subjekt-Id '{}'.", s.id)),
                vec![Remedy {
                    target: subject(&s.id, format!("dictionary.subjects[id={}].id", s.id), &s.id, &s.id),
                    current: q_dim(0.0),
                    required: q_dim(1.0),
                    bound: RemedyBound::OneOf,
                    options: vec![format!("{}-b", s.id)],
                    action: copy("Rename the duplicate subject id.", "Doppelte Subjekt-Id umbenennen."),
                    applicable: true,
                }],
            ));
        }
    }
    for s in &dict.subjects {
        use semio_s_artifact_norm_iso16757_model::part_4::SubjectKind;
        const KINDS: [&str; 10] = ["productGroup", "productClass", "productSpecialization", "catalogueMetadata", "manufacturerMetadata", "propertyBlock", "port", "inlet", "outlet", "inOutlet"];
        let kind = match s.kind {
            SubjectKind::ProductGroup => KINDS[0],
            SubjectKind::ProductClass => KINDS[1],
            SubjectKind::ProductSpecialization => KINDS[2],
            SubjectKind::CatalogueMetadata => KINDS[3],
            SubjectKind::ManufacturerMetadata => KINDS[4],
            SubjectKind::PropertyBlock => KINDS[5],
            SubjectKind::Port => KINDS[6],
            SubjectKind::Inlet => KINDS[7],
            SubjectKind::Outlet => KINDS[8],
            SubjectKind::InOutlet => KINDS[9],
        };
        let score = controlled_ordinal(kind, &KINDS);
        let (label, place) = (choice(SUBJECT_KIND_ROWS, kind), place_note(score));
        report.push(assess(
            format!("iso16757.4.4.3.subjectKind.{}", s.id),
            "4",
            "4.3",
            subject(&s.id, format!("dictionary.subjects[id={}].kind", s.id), &s.id, &s.id),
            copy("Subject kind", "Subjektart"),
            copy(format!("The kind of dictionary subject '{}' is {}.{}", s.id, label.en, place.en), format!("Die Art des Wörterbuch-Subjekts '{}' ist {}.{}", s.id, label.de, place.de)),
            CheckStatus::Pass,
            q_dim(score),
            q_dim(KINDS.len() as f64),
            Vec::new(),
        ));
    }
    for rel in &dict.relationships {
        use semio_s_artifact_norm_iso16757_model::part_4::RelationshipKind;
        const KINDS: [&str; 5] = ["isSubtypeOf", "hasPart", "hasBlock", "isDependentOn", "isSubkindOf"];
        let kind = match rel.kind {
            RelationshipKind::IsSubtypeOf => KINDS[0],
            RelationshipKind::HasPart => KINDS[1],
            RelationshipKind::HasBlock => KINDS[2],
            RelationshipKind::IsDependentOn => KINDS[3],
            RelationshipKind::IsSubkindOf => KINDS[4],
        };
        let score = controlled_ordinal(kind, &KINDS);
        let (label, place) = (choice(RELATIONSHIP_KIND_ROWS, kind), place_note(score));
        report.push(assess(
            format!("iso16757.4.4.4.relationshipKind.{}", rel.id),
            "4",
            "4.4",
            subject(&rel.id, format!("dictionary.relationships[id={}].kind", rel.id), &rel.id, &rel.id),
            copy("Relationship kind", "Beziehungsart"),
            copy(format!("The kind of relationship '{}' is {}.{}", rel.id, label.en, place.en), format!("Die Art der Beziehung '{}' ist {}.{}", rel.id, label.de, place.de)),
            CheckStatus::Pass,
            q_dim(score),
            q_dim(KINDS.len() as f64),
            Vec::new(),
        ));
        let src_ok = subject_ids.contains(&rel.source_id);
        let tgt_ok = subject_ids.contains(&rel.target_id);
        let resolved = u32::from(src_ok) + u32::from(tgt_ok);

        report.push(assess(
            format!("iso16757.4.4.4.relationship.target.{}", rel.id),
            "4",
            "4.4",
            subject(&rel.id, format!("dictionary.relationships[id={}].targetId", rel.id), &rel.id, &rel.id),
            copy("Relationship target", "Beziehungsziel"),
            copy(
                format!("The target '{1}' of relationship '{0}' {2}.", rel.id, rel.target_id, if tgt_ok { "exists" } else { "is unknown" }),
                format!("Das Ziel '{1}' der Beziehung '{0}' ist {2}.", rel.id, rel.target_id, if tgt_ok { "vorhanden" } else { "unbekannt" }),
            ),
            if tgt_ok { CheckStatus::Pass } else { CheckStatus::Fail },
            q_dim(reference_slot_score(&rel.target_id, subject_ids.iter())),
            q_dim(1.0),
            if tgt_ok {
                Vec::new()
            } else {
                vec![Remedy {
                    target: subject(&rel.id, format!("dictionary.relationships[id={}].targetId", rel.id), &rel.id, &rel.id),
                    current: q_dim(0.0),
                    required: q_dim(1.0),
                    bound: RemedyBound::OneOf,
                    options: subject_ids.iter().cloned().collect(),
                    action: copy("Choose an existing subject as the target.", "Ein vorhandenes Subjekt als Ziel wählen."),
                    applicable: true,
                }]
            },
        ));
        if !src_ok || !tgt_ok {
            report.push(fail(
                format!("iso16757.4.4.4.relationship.{}", rel.id),
                "4",
                "4.4",
                subject(&rel.id, format!("dictionary.relationships[id={}].targetId", rel.id), &rel.id, &rel.id),
                copy("Relationship endpoints", "Beziehungsendpunkte"),
                copy(
                    format!("Relationship '{}' endpoints '{}'→'{}' must resolve to subjects.", rel.id, rel.source_id, rel.target_id),
                    format!("Beziehung '{}' Endpunkte '{}'→'{}' müssen auf Subjekte zeigen.", rel.id, rel.source_id, rel.target_id),
                ),
                [(src_ok, "sourceId"), (tgt_ok, "targetId")]
                    .into_iter()
                    .filter(|(resolved, _)| !resolved)
                    .map(|(_, field)| Remedy::one_of(
                        subject(&rel.id, format!("dictionary.relationships[id={}].{field}", rel.id), &rel.id, &rel.id),
                        subject_ids.iter().cloned().collect(),
                        copy("Choose an existing subject.", "Ein vorhandenes Subjekt wählen."),
                    ))
                    .collect(),
            ));
        }
        if src_ok && tgt_ok {
            report.push(assess(
                format!("iso16757.4.4.4.relationship.{}", rel.id),
                "4",
                "4.4",
                subject(&rel.id, format!("dictionary.relationships[id={}].targetId", rel.id), &rel.id, &rel.id),
                copy("Relationship endpoints", "Beziehungsendpunkte"),
                copy(
                    format!("Relationship '{}' connects the subjects '{}' and '{}', and both exist.", rel.id, rel.source_id, rel.target_id),
                    format!("Beziehung '{}' verbindet die Subjekte '{}' und '{}', beide sind vorhanden.", rel.id, rel.source_id, rel.target_id),
                ),
                CheckStatus::Pass,
                q_dim(f64::from(resolved)),
                q_dim(2.0),
                Vec::new(),
            ));
        }
    }
}

/// 🪵️ Checks the properties of the dictionary.
fn check_dictionary_properties(report: &mut CheckReport, dict: &semio_s_artifact_norm_iso16757_model::part_4::Dictionary) {
    for prop in &dict.properties {
        let type_missing = prop.data_type.trim().is_empty();
        let unit_gap = prop.unit.as_ref().and_then(|unit| if unit.symbol.trim().is_empty() { Some("unit.symbol") } else if unit.si_factor.is_finite() && unit.si_factor > 0.0 { None } else { Some("unit.siFactor") });
        let (l, m, ti, te) = prop.unit.as_ref().map(|u| (u.dimension.length, u.dimension.mass, u.dimension.time, u.dimension.temperature)).unwrap_or((0, 0, 0, 0));
        let dim_sum = i32::from(l) + i32::from(m) + i32::from(ti) + i32::from(te);
        if let Some(field) = if type_missing { Some("dataType") } else { unit_gap } {
            report.push(fail(
                format!("iso16757.4.5.1.property.{}", prop.id),
                "4",
                "4.5",
                subject(&prop.id, format!("dictionary.properties[id={}].{field}", prop.id), &prop.id, &prop.id),
                copy("Dictionary property typing", "Wörterbuch-Eigenschafts-Typisierung"),
                copy(
                    format!("Property '{}' needs a data type, and a unit needs a symbol and a factor to SI greater than 0.", prop.id),
                    format!("Eigenschaft '{}' braucht einen Datentyp, eine Einheit braucht ein Einheitenzeichen und einen Umrechnungsfaktor zur SI-Einheit größer als 0.", prop.id),
                ),
                vec![Remedy {
                    target: subject(&prop.id, format!("dictionary.properties[id={}].{field}", prop.id), &prop.id, &prop.id),
                    current: q_dim(if field == "unit.siFactor" { prop.unit.as_ref().map_or(0.0, |unit| unit.si_factor) } else { 0.0 }),
                    required: q_dim(1.0),
                    bound: RemedyBound::OneOf,
                    options: if type_missing { vec!["decimal".into()] } else { Vec::new() },
                    action: copy("Enter the data type, the unit symbol and a factor to SI greater than 0.", "Datentyp, Einheitenzeichen und einen Umrechnungsfaktor zur SI-Einheit größer als 0 eingeben."),
                    applicable: type_missing,
                }],
            ));
        } else {
            let factor = prop.unit.as_ref().map(|u| u.si_factor).unwrap_or(1.0);
            let dimension = prop.unit.as_ref().is_some_and(dimension_missing);
            let field = subject(&prop.id, format!("dictionary.properties[id={}].unit.dimension", prop.id), "Dimension exponents of the unit", "Dimensionsexponenten der Einheit");
            report.push(if dimension { open(format!("iso16757.4.5.1.property.{}", prop.id), "4", "4.5", copy("Dictionary property typing", "Wörterbuch-Eigenschafts-Typisierung"), &[field]) } else { assess(
                format!("iso16757.4.5.1.property.{}", prop.id),
                "4",
                "4.5",
                subject(&prop.id, format!("dictionary.properties[id={}].dataType", prop.id), &prop.id, &prop.id),
                copy("Dictionary property typing", "Wörterbuch-Eigenschafts-Typisierung"),
                copy(
                    format!("Property '{}' has the data type '{}', the factor {factor} to SI and dimension exponents that add up to {dim_sum}; the value shown is the sum of both and the place of the data type in the list of this application.", prop.id, prop.data_type),
                    format!("Eigenschaft '{}' hat den Datentyp '{}', den Umrechnungsfaktor {} zur SI-Einheit und Dimensionsexponenten mit der Summe {dim_sum}; der gezeigte Wert ist die Summe aus beiden und dem Platz des Datentyps in der Liste dieser Anwendung.", prop.id, prop.data_type, semio_s_plugin_norm_compliance::german_number(factor)),
                ),
                CheckStatus::Pass,
                q_dim(controlled_ordinal(&prop.data_type, &["decimal", "quantity", "integer", "text", "boolean", "controlled"]) + factor + dim_sum as f64),
                q_dim(1.0),
                Vec::new(),
            ) });
            if let Some(unit) = &prop.unit {
                let score = controlled_ordinal(&unit.symbol, &["m", "mm", "cm", "kg", "g", "s", "K", "Pa", "bar", "W", "m3", "l", "-"]);
                let place = place_note(score);
                report.push(assess(
                    format!("iso16757.4.5.1.propertySymbol.{}", prop.id),
                    "4",
                    "4.5",
                    subject(&prop.id, format!("dictionary.properties[id={}].unit.symbol", prop.id), &prop.id, &prop.id),
                    copy("Dictionary property unit symbol", "Wörterbuch-Eigenschafts-Einheitssymbol"),
                    copy(
                        format!("The unit symbol of property '{}' is '{}'.{}", prop.id, unit.symbol, place.en),
                        format!("Das Einheitenzeichen der Eigenschaft '{}' ist '{}'.{}", prop.id, unit.symbol, place.de),
                    ),
                    CheckStatus::Pass,
                    q_dim(score),
                    q_dim(1.0),
                    Vec::new(),
                ));
                report.push(assess(
                    format!("iso16757.4.5.1.propertySiFactor.{}", prop.id),
                    "4",
                    "4.5",
                    subject(&prop.id, format!("dictionary.properties[id={}].unit.siFactor", prop.id), &prop.id, &prop.id),
                    copy("Dictionary property SI factor", "Wörterbuch-Eigenschafts-SI-Faktor"),
                    copy(
                        format!("The unit of property '{}' has the factor {} to SI.", prop.id, unit.si_factor),
                        format!("Die Einheit der Eigenschaft '{}' hat den Umrechnungsfaktor {} zur SI-Einheit.", prop.id, semio_s_plugin_norm_compliance::german_number(unit.si_factor)),
                    ),
                    CheckStatus::Pass,
                    q_dim(unit.si_factor),
                    q_dim(unit.si_factor),
                    Vec::new(),
                ));
                let axes = [
                    ("length", unit.dimension.length as f64, "unit.dimension.length"),
                    ("mass", unit.dimension.mass as f64, "unit.dimension.mass"),
                    ("time", unit.dimension.time as f64, "unit.dimension.time"),
                    ("temperature", unit.dimension.temperature as f64, "unit.dimension.temperature"),
                ];
                for (axis, value, path_suffix) in axes.into_iter().filter(|_| !dimension) {
                    report.push(assess(
                        format!("iso16757.4.5.1.propertyDim.{}.{axis}", prop.id),
                        "4",
                        "4.5",
                        subject(&prop.id, format!("dictionary.properties[id={}].{path_suffix}", prop.id), &prop.id, &prop.id),
                        copy("Dictionary property dimension", "Wörterbuch-Eigenschaftsdimension"),
                        copy(
                            format!("The unit of property '{}' has the {} exponent {value}.", prop.id, axis_word(axis).0),
                            format!("Die Einheit der Eigenschaft '{}' hat für die {} den Exponenten {value}.", prop.id, axis_word(axis).1),
                        ),
                        CheckStatus::Pass,
                        q_dim(value),
                        q_dim(value),
                        Vec::new(),
                    ));
                }
            }
        }
        for (ci, c) in prop.value_constraints.iter().enumerate() {
            let lo = c.min.unwrap_or(f64::NEG_INFINITY);
            let hi = c.max.unwrap_or(f64::INFINITY);
            if c.min.is_some() && c.max.is_some() && lo > hi {
                report.push(fail(
                    format!("iso16757.4.5.1.constraint.{}.{}", prop.id, ci),
                    "4",
                    "4.5",
                    subject(&prop.id, format!("dictionary.properties[id={}].valueConstraints[{ci}].min", prop.id), &prop.id, &prop.id),
                    copy("Value constraint range", "Werteinschränkungsbereich"),
                    copy(format!("Constraint min {lo} > max {hi}."), format!("Einschränkung min {} > max {}.", semio_s_plugin_norm_compliance::german_number(lo), semio_s_plugin_norm_compliance::german_number(hi))),
                    vec![Remedy::at_least(
                        subject(&prop.id, format!("dictionary.properties[id={}].valueConstraints[{ci}].max", prop.id), &prop.id, &prop.id),
                        q_dim(hi),
                        q_dim(lo),
                        copy("Raise the upper bound to the lower or above.", "Die obere Grenze mindestens auf die untere anheben."),
                    )],
                ));
            } else if c.min == Some(0.0) && c.max == Some(0.0) {
                let bounds = ["min", "max"].map(|bound| subject(&prop.id, format!("dictionary.properties[id={}].valueConstraints[{ci}].{bound}", prop.id), "Bound of the value constraint", "Grenze der Werteinschränkung"));
                report.push(confirm(format!("iso16757.4.5.1.constraint.{}.{}", prop.id, ci), "4", "4.5", copy("Value constraint range", "Werteinschränkungsbereich"), &bounds));
            } else if c.min.is_none() && c.max.is_none() && c.allowed_values.iter().all(|value| value.trim().is_empty()) {
                let field = subject(&prop.id, format!("dictionary.properties[id={}].valueConstraints[{ci}]", prop.id), "Bounds or allowed values of the value constraint", "Grenzen oder zulässige Werte der Werteinschränkung");
                report.push(open(format!("iso16757.4.5.1.constraint.{}.{}", prop.id, ci), "4", "4.5", copy("Value constraint range", "Werteinschränkungsbereich"), &[field]));
            } else if c.min.is_some() || c.max.is_some() {
                report.push(assess(
                    format!("iso16757.4.5.1.constraint.{}.{}", prop.id, ci),
                    "4",
                    "4.5",
                    subject(&prop.id, format!("dictionary.properties[id={}].valueConstraints[{ci}].min", prop.id), &prop.id, &prop.id),
                    copy("Value constraint range", "Werteinschränkungsbereich"),
                    copy(format!("Constraint range [{lo}, {hi}]; the value shown is its width or its only bound."), format!("Einschränkungsbereich [{}; {}]; der gezeigte Wert ist seine Breite oder seine einzige Grenze.", semio_s_plugin_norm_compliance::german_number(lo), semio_s_plugin_norm_compliance::german_number(hi))),
                    CheckStatus::Pass,
                    q_dim(range_width(c.min, c.max)),
                    q_dim(0.0),
                    Vec::new(),
                ));
            }
        }
    }
}

/// 🔩️ Checks the dictionary values and collects the tokens the catalogue uses.
fn check_dictionary_values_and_catalogue_tokens(
    doc: &Iso16757Snapshot,
    report: &mut CheckReport,
    dict: &semio_s_artifact_norm_iso16757_model::part_4::Dictionary,
) -> BTreeSet<String> {
    let subject_ids: BTreeSet<_> = dict
        .subjects
        .iter()
        .map(|s| s.id.clone())
        .chain(dict.meta_subjects.iter().map(|s| s.id.clone()))
        .collect();
    for prop in &dict.properties {
        for (si, sid) in prop.applicable_subject_ids.iter().enumerate() {
            let path = format!("dictionary.properties[id={}].applicableSubjectIds[{si}]", prop.id);
            if subject_ids.contains(sid) {
                report.push(assess(
                    format!("iso16757.4.5.applicable.{}.{}", prop.id, sid),
                    "4",
                    "5.2.2",
                    subject(&prop.id, path, &prop.id, &prop.id),
                    copy("Dictionary property applicable subject", "Wörterbuch-Eigenschaft anwendbares Subjekt"),
                    copy(
                        format!("Property '{}' applies to '{sid}'.", prop.id),
                        format!("Eigenschaft '{}' gilt für '{sid}'.", prop.id),
                    ),
                    CheckStatus::Pass,
                    q_dim(1.0),
                    q_dim(1.0),
                    Vec::new(),
                ));
            } else {
                report.push(fail(
                    format!("iso16757.4.5.applicable.{}.{}", prop.id, sid),
                    "4",
                    "5.2.2",
                    subject(&prop.id, path.clone(), &prop.id, &prop.id),
                    copy("Dictionary property applicable subject", "Wörterbuch-Eigenschaft anwendbares Subjekt"),
                    copy(
                        format!("Property '{}' lists unknown subject '{sid}'.", prop.id),
                        format!("Eigenschaft '{}' listet unbekanntes Subjekt '{sid}'.", prop.id),
                    ),
                    vec![Remedy::one_of(
                        subject(&prop.id, path, &prop.id, &prop.id),
                        subject_ids.iter().cloned().collect(),
                        copy("Choose an existing subject the property applies to.", "Ein vorhandenes Subjekt wählen, für das die Eigenschaft gilt."),
                    )],
                ));
            }
        }
    }
    let catalogue_tokens: Vec<String> = doc
        .catalogue
        .products
        .iter()
        .flat_map(|product| product.variants.iter().flat_map(|variant| variant.parameter_values.values()).chain(product.parameter_domains.iter().flat_map(|domain| &domain.allowed_values)))
        .filter_map(value_text)
        .collect();
    for list in &dict.controlled_lists {
        for (vi, val) in list.values.iter().enumerate() {
            let list_score = if val.trim().is_empty() {
                0.0
            } else {
                reference_slot_score(val, catalogue_tokens.iter().map(String::as_str))
            };
            let place = if list_score > 0.0 { copy(" The catalogue uses this value.", " Der Katalog verwendet diesen Wert.") } else { copy(" The catalogue does not use this value, so the value shown is 0 or less.", " Der Katalog verwendet diesen Wert nicht, daher ist der gezeigte Wert 0 oder kleiner.") };
            report.push(assess(
                format!("iso16757.4.6.listValue.{}.{}", list.id, vi),
                "4",
                "6.3.2",
                subject(&list.id, format!("dictionary.controlledLists[id={}].values[{vi}]", list.id), &list.id, &list.id),
                copy("Controlled list value", "Kontrollierter Listenwert"),
                copy(
                    format!("Value {} of controlled list '{}' is '{val}'.{}", vi + 1, list.id, place.en),
                    format!("Wert {} der kontrollierten Liste '{}' ist '{val}'.{}", vi + 1, list.id, place.de),
                ),
                if val.trim().is_empty() { CheckStatus::Fail } else { CheckStatus::Pass },
                q_dim(list_score),
                q_dim(1.0),
                if val.trim().is_empty() {
                    vec![Remedy {
                        target: subject(&list.id, format!("dictionary.controlledLists[id={}].values[{vi}]", list.id), &list.id, &list.id),
                        current: q_dim(0.0),
                        required: q_dim(1.0),
                        bound: RemedyBound::OneOf,
                        options: catalogue_tokens.clone(),
                        action: copy("Set a non-empty controlled value.", "Nicht-leeren kontrollierten Wert setzen."),
                        applicable: true,
                    }]
                } else {
                    Vec::new()
                },
            ));
        }
    }
    subject_ids
}

/// ⚙️ Checks the references of the dictionary against the subject ids.
fn check_dictionary_references(report: &mut CheckReport, dict: &semio_s_artifact_norm_iso16757_model::part_4::Dictionary, subject_ids: &BTreeSet<String>) {
    for list in &dict.controlled_lists {
        if list.values.is_empty() {
            report.push(fail(
                format!("iso16757.4.5.1.controlledList.{}", list.id),
                "4",
                "6.3.2",
                subject(&list.id, format!("dictionary.controlledLists[id={}].values", list.id), &list.id, &list.id),
                copy("Controlled list values", "Kontrollierte Listenwerte"),
                copy(format!("Controlled list '{}' must declare ≥1 value.", list.id), format!("Kontrollierte Liste '{}' muss ≥1 Wert deklarieren.", list.id)),
                vec![Remedy {
                    target: subject(&list.id, format!("dictionary.controlledLists[id={}].values[0]", list.id), &list.id, &list.id),
                    current: q_dim(0.0),
                    required: q_dim(1.0),
                    bound: RemedyBound::OneOf,
                    options: Vec::new(),
                    action: copy("Add at least one controlled value.", "Mindestens einen kontrollierten Wert hinzufügen."),
                    applicable: true,
                }],
            ));
        } else {
            report.push(assess(
                format!("iso16757.4.5.1.controlledList.{}", list.id),
                "4",
                "6.3.2",
                subject(&list.id, format!("dictionary.controlledLists[id={}].values", list.id), &list.id, &list.id),
                copy("Controlled list values", "Kontrollierte Listenwerte"),
                copy(
                    format!("Controlled list '{}' has {} values.", list.id, list.values.len()),
                    format!("Kontrollierte Liste '{}' hat {} Werte.", list.id, list.values.len()),
                ),
                CheckStatus::Pass,
                q_dim(1.0),
                q_dim(1.0),
                Vec::new(),
            ));
        }
        for ctx in &list.context_subject_ids {
            if !subject_ids.contains(ctx) {
                report.push(fail(
                    format!("iso16757.4.5.1.controlledListCtx.{}.{}", list.id, ctx),
                    "4",
                    "6.3.2",
                    subject(&list.id, format!("dictionary.controlledLists[id={}].contextSubjectIds", list.id), &list.id, &list.id),
                    copy("Controlled list context", "Kontrollierte Listen-Kontext"),
                    copy(format!("Context subject '{ctx}' is unknown."), format!("Kontext-Subjekt '{ctx}' ist unbekannt.")),
                    vec![Remedy {
                        target: subject(&list.id, format!("dictionary.controlledLists[id={}].contextSubjectIds[0]", list.id), &list.id, &list.id),
                        current: q_dim(0.0),
                        required: q_dim(1.0),
                        bound: RemedyBound::OneOf,
                        options: subject_ids.iter().cloned().collect(),
                        action: copy("Choose existing subjects as the context.", "Vorhandene Subjekte als Kontext wählen."),
                        applicable: true,
                    }],
                ));
            }
        }
    }
}
