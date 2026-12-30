//! 📏️ ISO 16757-5:2025 §5.3 planarity of directly modeled static symbolic geometry.

use semio_s_artifact_norm_iso16757_checks_common::{assess, copy, q_dim, subject};
use semio_s_artifact_norm_iso16757_model::{Iso16757Snapshot, part_2::{GeometryNode, solid::{static_symbolic_xy, MAX_CATALOGUE_NODES, MAX_SHAPE_DEPTH, MAX_SHAPE_NODES}}};
use semio_s_plugin_norm_compliance::{CheckReport, CheckStatus, Remedy};

fn resolve_static(node: &GeometryNode, doc: &Iso16757Snapshot, remaining: &mut usize, depth: usize) -> Option<GeometryNode> {
    if depth >= MAX_SHAPE_DEPTH { return None; }
    *remaining = remaining.checked_sub(1)?;
    match node {
        GeometryNode::Primitive { .. } => Some(node.clone()),
        GeometryNode::Transform { translation, rotation_deg, child } => Some(GeometryNode::Transform {
            translation: *translation, rotation_deg: *rotation_deg, child: Box::new(resolve_static(child, doc, remaining, depth + 1)?),
        }),
        GeometryNode::Boolean { operator, children } => Some(GeometryNode::Boolean {
            operator: *operator, children: children.iter().map(|child| resolve_static(child, doc, remaining, depth + 1)).collect::<Option<Vec<_>>>()?,
        }),
        GeometryNode::Reference { geometry_id } => {
            let object = doc.geometry.objects.get(geometry_id)?;
            if !object.parameter_bindings.is_empty() { return None; }
            resolve_static(object.shape.as_ref()?, doc, remaining, depth + 1)
        }
    }
}

pub(super) fn check_symbolic_plane(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    let mut remaining = MAX_CATALOGUE_NODES;
    for (id, object) in doc.geometry.objects.iter() {
        let Some(symbolic) = object.symbolic.as_ref() else { continue };
        let granted = remaining.min(MAX_SHAPE_NODES);
        let mut left = granted;
        let result = if object.parameter_bindings.is_empty() { resolve_static(symbolic, doc, &mut left, 0).as_ref().and_then(static_symbolic_xy) } else { None };
        remaining -= granted - left;
        let (status, explanation) = match result {
            Some(true) => (CheckStatus::Pass, copy("The represented symbol lies on the XY plane.", "Das dargestellte Symbol liegt in der XY-Ebene.")),
            Some(false) => (CheckStatus::Fail, copy("The represented symbol extends outside the XY plane. Set its Z coordinates to zero.", "Das dargestellte Symbol ragt aus der XY-Ebene. Setzen Sie seine Z-Koordinaten auf null.")),
            None => (CheckStatus::UnverifiedBasis, copy(
                format!("The symbolic geometry of '{id}' cannot be judged: planarity requires static primitives with an area, unions or resolved unbound shape references with valid dimensions and placements."),
                format!("Die Symbolgeometrie von '{id}' ist nicht beurteilbar: Für die Ebenheit sind statische Primitive mit einer Fläche, Vereinigungen oder aufgelöste ungebundene Formverweise mit gültigen Maßen und Platzierungen erforderlich."),
            )),
        };
        let target = subject(id, format!("geometry.objects.{id}.symbolic"), id, id);
        let remedies = if result.is_none() { vec![Remedy::advisory(target.clone(), copy("Enter every dimension and placement of the symbol as fixed numbers.", "Alle Maße und Platzierungen des Symbols als feste Zahlen eingeben."))] } else { Vec::new() };
        report.push(assess(
            format!("iso16757.5.geometry.symbolicPlane.{id}"), "5", "5.3",
            target,
            copy("Symbolic geometry on the XY plane", "Symbolgeometrie in der XY-Ebene"),
            explanation, status, q_dim(0.0), q_dim(0.0), remedies,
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
