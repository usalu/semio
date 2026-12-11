//! 📏️ ISO 16757-5:2025 §5.3 planarity of directly modeled static symbolic geometry.

use semio_s_artifact_norm_iso16757_checks_common::{assess, copy, q_dim, subject};
use semio_s_artifact_norm_iso16757_model::{Iso16757Snapshot, part_2::solid::static_symbolic_xy};
use semio_s_plugin_norm_compliance::{CheckReport, CheckStatus};

pub(super) fn check_symbolic_plane(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    for (id, object) in doc.geometry.objects.iter() {
        let Some(symbolic) = object.symbolic.as_ref() else { continue };
        let result = if object.parameter_bindings.is_empty() { static_symbolic_xy(symbolic, &doc.geometry) } else { None };
        let (status, explanation) = match result {
            Some(true) => (CheckStatus::Pass, copy("The represented symbol lies on the XY plane.", "Das dargestellte Symbol liegt in der XY-Ebene.")),
            Some(false) => (CheckStatus::Fail, copy("The represented symbol extends outside the XY plane. Set its Z coordinates to zero.", "Das dargestellte Symbol ragt aus der XY-Ebene. Setzen Sie seine Z-Koordinaten auf null.")),
            None => (CheckStatus::UnverifiedBasis, copy("Planarity requires static primitives, unions or resolved unbound shape references with valid dimensions and placements.", "Für die Ebenheit sind statische Primitive, Vereinigungen oder aufgelöste ungebundene Formverweise mit gültigen Maßen und Platzierungen erforderlich.")),
        };
        report.push(assess(
            format!("iso16757.5.geometry.symbolicPlane.{id}"), "5", "5.3",
            subject(id, format!("geometry.objects.{id}.symbolic"), id, id),
            copy("Symbolic geometry on the XY plane", "Symbolgeometrie in der XY-Ebene"),
            explanation, status, q_dim(0.0), q_dim(0.0), Vec::new(),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn symbolic_plane_report_matches_reference_vectors() {
        let vectors: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧪️.json")).unwrap();
        let mut document = Iso16757Snapshot::default();
        let mut object = document.geometry.objects.values().next().unwrap().clone();
        document.geometry.objects.cold_clear();
        for vector in vectors {
            let id = vector["id"].as_str().unwrap();
            object.id = id.into();
            object.shape = None;
            object.symbolic = Some(serde_json::from_value(vector["geometry"].clone()).unwrap());
            object.parameter_bindings.cold_clear();
            if vector["bound"] == true {
                object.parameter_bindings.cold_insert("depth".into(), "variableDepth".into());
            }
            document.geometry.objects.cold_insert(id.into(), object.clone());
            if !vector["target"].is_null() {
                let mut target = object.clone();
                target.id = "target".into();
                target.symbolic = None;
                target.shape = Some(serde_json::from_value(vector["target"].clone()).unwrap());
                target.parameter_bindings.cold_clear();
                if vector["targetBound"] == true {
                    target.parameter_bindings.cold_insert("depth".into(), "variableDepth".into());
                }
                document.geometry.objects.cold_insert("target".into(), target);
            }
            let mut report = CheckReport::default();
            check_symbolic_plane(&document, &mut report);
            assert_eq!(report.checks.len(), 1);
            let result = &report.checks[0];
            assert_eq!(result.id, format!("iso16757.5.geometry.symbolicPlane.{id}"));
            assert_eq!(format!("{:?}", result.status), vector["expected"].as_str().unwrap(), "{id}");
            document.geometry.objects.cold_clear();
        }
    }
}
