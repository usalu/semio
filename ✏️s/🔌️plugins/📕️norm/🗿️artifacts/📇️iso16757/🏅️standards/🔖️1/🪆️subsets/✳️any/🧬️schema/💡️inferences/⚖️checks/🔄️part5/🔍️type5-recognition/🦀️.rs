//! 🔍️ ISO 16757-5 recognition evidence for explicitly associated Type 5 shapes.

use semio_s_artifact_norm_iso16757_checks_common::{assess, copy, q_dim, subject};
use semio_s_artifact_norm_iso16757_model::{
    Iso16757Snapshot,
    part_1::{Catalogue, RecognitionResult, Type5Evidence, valid_type5_assessed_at},
    part_2::{GeometryCatalogue, ShapeFingerprintError, shape_fingerprint, solid::{MAX_CATALOGUE_NODES, MAX_SHAPE_NODES}},
};
use semio_s_plugin_norm_compliance::{CheckReport, CheckStatus, LocalizedCopy};
use std::collections::HashMap;

pub(super) fn check_type5_recognition(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    let mut fingerprints = HashMap::new();
    let mut remaining = MAX_CATALOGUE_NODES;
    for product in &doc.catalogue.products {
        let class = product_class(&doc.catalogue, &product.series_id);
        let product_path = format!("catalogue.products[id={}]", product.id);
        let mut record = |key: String, path: String, evidence| {
            let (status, explanation) = recognition_evidence(&doc.geometry, class, evidence, &mut fingerprints, &mut remaining);
            report.push(assess(
                format!("iso16757.5.type5.recognition.{key}"), "5", "5.4",
                subject(&key, path, &key, &key),
                copy("Type 5 class recognition", "Klassenerkennung bei Typ 5"),
                explanation, status, q_dim(0.0), q_dim(0.0), Vec::new(),
            ));
        };
        record(product.id.clone(), format!("{product_path}.type5"), product.type5.as_ref());
        for variant in &product.variants {
            if let Some(evidence) = variant.type5.as_ref() {
                record(format!("{}/{}", product.id, variant.id), format!("{product_path}.variants[id={}].type5", variant.id), Some(evidence));
            }
        }
    }
}

fn product_class<'a>(catalogue: &'a Catalogue, series_id: &str) -> Option<&'a str> {
    let mut series = catalogue.product_series.iter().filter(|series| series.id == series_id);
    let class = series.next()?.class_id.as_str();
    (series.next().is_none() && catalogue.product_classes.iter().filter(|entry| entry.id == class).take(2).count() == 1).then_some(class)
}

fn recognition_evidence<'a>(
    geometry: &GeometryCatalogue,
    class: Option<&str>,
    evidence: Option<&'a Type5Evidence>,
    fingerprints: &mut HashMap<&'a str, Result<String, ShapeFingerprintError>>,
    remaining: &mut usize,
) -> (CheckStatus, LocalizedCopy) {
    let unverified = |en, de| (CheckStatus::UnverifiedBasis, copy(en, de));
    let Some(evidence) = evidence else {
        return unverified("Associate a geometry explicitly as the product's Type 5 view.", "Eine Geometrie ausdrücklich der Typ-5-Darstellung des Produkts zuordnen.");
    };
    let Some(assessment) = evidence.recognition.as_ref() else {
        return unverified("The Type 5 view has no recorded class recognition assessment.", "Für die Typ-5-Darstellung liegt keine aufgezeichnete Beurteilung der Klassenerkennung vor.");
    };
    let Some(class) = class else {
        return unverified("The product class cannot be resolved uniquely.", "Die Produktklasse kann nicht eindeutig aufgelöst werden.");
    };
    if assessment.assessor.trim().is_empty() || !valid_type5_assessed_at(&assessment.assessed_at) {
        return unverified("Record the assessor and the assessment time in UTC.", "Prüfperson und Beurteilungszeitpunkt in UTC angeben.");
    }
    if assessment.assessed_class_id != class {
        return unverified("The recorded assessment concerns a different product class.", "Die aufgezeichnete Beurteilung betrifft eine andere Produktklasse.");
    }
    let fingerprint = fingerprints.entry(&evidence.geometry_id).or_insert_with(|| shape_fingerprint(geometry, &evidence.geometry_id, (*remaining).min(MAX_SHAPE_NODES), |_| { *remaining -= 1; true }));
    match fingerprint {
        Err(_) => unverified("The assessed shape cannot be resolved as finite static geometry.", "Die beurteilte Form kann nicht als endliche statische Geometrie aufgelöst werden."),
        Ok(current) if *current != assessment.assessed_geometry_fingerprint => unverified("The shape or a referenced shape changed after the assessment.", "Die Form oder eine referenzierte Form wurde nach der Beurteilung geändert."),
        Ok(_) => match assessment.result {
            RecognitionResult::Recognized => (CheckStatus::Info, copy(
                format!("{} recorded that this shape identifies class {class} on {}.", assessment.assessor, assessment.assessed_at),
                format!("{} hat am {} aufgezeichnet, dass diese Form die Klasse {class} erkennen lässt.", assessment.assessor, assessment.assessed_at),
            )),
            RecognitionResult::NotRecognized => (CheckStatus::Warning, copy(
                format!("{} recorded that this shape did not identify class {class} on {}.", assessment.assessor, assessment.assessed_at),
                format!("{} hat am {} aufgezeichnet, dass diese Form die Klasse {class} nicht erkennen ließ.", assessment.assessor, assessment.assessed_at),
            )),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_norm_iso16757_model::part_1::RecognitionAssessment;
    use semio_s_artifact_norm_iso16757_model::part_2::GeometryNode;

    #[test]
    fn report_marks_changed_references_and_classes_unverified() {
        let mut document = Iso16757Snapshot::default();
        let id = document.geometry.objects.keys().next().unwrap().clone();
        let mut view = document.geometry.objects.get(&id).unwrap().clone();
        view.id = "type5-view".into();
        view.parameter_bindings = Default::default();
        view.shape = Some(GeometryNode::Reference { geometry_id: id.clone() });
        document.geometry.objects.get_mut(&id).unwrap().parameter_bindings = Default::default();
        document.geometry.objects.cold_insert(view.id.clone(), view);
        let fingerprint = shape_fingerprint(&document.geometry, "type5-view", 64, |_| true).unwrap();
        let class = product_class(&document.catalogue, &document.catalogue.products[0].series_id).unwrap().to_owned();
        let product = &mut document.catalogue.products[0];
        product.type5 = Some(Type5Evidence {
            geometry_id: "type5-view".into(),
            recognition: Some(RecognitionAssessment {
                result: RecognitionResult::Recognized,
                assessed_class_id: class,
                assessed_geometry_fingerprint: fingerprint,
                assessor: "Design review".into(),
                assessed_at: "2026-12-10T12:00:00Z".into(),
            }),
        });
        let mut variant_evidence = product.type5.clone().unwrap();
        variant_evidence.recognition.as_mut().unwrap().result = RecognitionResult::NotRecognized;
        product.variants[0].type5 = Some(variant_evidence);
        let report = |document: &Iso16757Snapshot| {
            let mut result = CheckReport::default();
            check_type5_recognition(document, &mut result);
            result.checks.into_iter().map(|check| check.status).collect::<Vec<_>>()
        };
        assert_eq!(&report(&document)[..2], &[CheckStatus::Info, CheckStatus::Warning]);
        let mut reclassified = document.clone();
        reclassified.catalogue.product_classes[0].id = "other-class".into();
        reclassified.catalogue.product_series[0].class_id = "other-class".into();
        assert_eq!(&report(&reclassified)[..2], &[CheckStatus::UnverifiedBasis; 2]);
        let object = document.geometry.objects.get_mut(&id).unwrap();
        object.shape = Some(GeometryNode::Transform {
            translation: [1.0, 0.0, 0.0],
            rotation_deg: [0.0; 3],
            child: Box::new(object.shape.take().unwrap()),
        });
        assert_eq!(&report(&document)[..2], &[CheckStatus::UnverifiedBasis; 2]);
    }
}
