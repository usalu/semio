//! 📦️ ISO 16757-2 §5.3.1 containment of the product and its declared envelopes in the overall space: with the entered dimensions, and with the property value of every variant a dimension is bound to.

use super::*;
use semio_s_artifact_norm_iso16757_model::part_2::bound_dimensions::{metres, GeometryUser};
use semio_s_artifact_norm_iso16757_model::part_2::{BooleanOperator, BoundingBox};
use semio_s_artifact_norm_iso16757_model::IdMap;
use std::collections::HashMap;

/// 📏️ The round-off of a rotated placement in metres.
const ROUND_OFF_M: f64 = 1e-9;

/// 🧱️ What a resolved shape consists of: its primitives with their paths, whether its bounds are exact, and the bindings of the objects it refers to.
#[derive(Default)]
struct ShapeParts<'a> {
    primitives: Vec<(String, &'a str, &'a IdMap<f64>)>,
    cut: bool,
    bound: Vec<SubjectRef>,
}

fn shape_parts<'a>(geometry: &'a GeometryCatalogue, id: &'a str, shape: &'a GeometryNode) -> ShapeParts<'a> {
    let mut parts = ShapeParts::default();
    let mut entered = HashSet::from([id]);
    let mut pending = vec![(format!("geometry.objects.{id}.shape"), shape)];
    while let Some((path, node)) = pending.pop() {
        match node {
            GeometryNode::Primitive { kind, parameters } => parts.primitives.push((path, kind.as_str(), parameters)),
            GeometryNode::Transform { child, .. } => pending.push((format!("{path}.child"), &**child)),
            GeometryNode::Boolean { operator, children } => {
                parts.cut |= *operator != BooleanOperator::Union;
                pending.extend(children.iter().enumerate().rev().map(|(index, child)| (format!("{path}.children[{index}]"), child)));
            }
            GeometryNode::Reference { geometry_id } => {
                let Some(object) = geometry.objects.get(geometry_id).filter(|_| entered.insert(geometry_id)) else { continue };
                if !object.parameter_bindings.is_empty() {
                    parts.bound.push(subject(geometry_id, format!("geometry.objects.{geometry_id}.parameterBindings"), "Parameter bindings", "Parameterbindungen"));
                }
                pending.extend(object.shape.as_ref().map(|shape| (format!("geometry.objects.{geometry_id}.shape"), shape)));
            }
        }
    }
    parts
}

fn dimension_where(id: &str, parts: &ShapeParts<'_>, unfit: impl Fn(f64) -> bool) -> Vec<SubjectRef> {
    let mut found = Vec::new();
    for (path, kind, parameters) in &parts.primitives {
        let dimensions = PRIMITIVE_DIMENSIONS.iter().find(|(name, _)| name == kind).map_or(&[][..], |(_, dimensions)| *dimensions);
        found.extend(dimensions.iter().filter(|name| parameters.get(**name).is_some_and(|value| unfit(*value))).map(|name| SubjectRef::new(id, format!("{path}.parameters.{name}"), dimension_label(name, kind))));
    }
    found
}

fn holds(outer: BoundingBox, inner: BoundingBox) -> bool {
    (0..3).all(|axis| outer.min[axis] - ROUND_OFF_M <= inner.min[axis] && inner.max[axis] <= outer.max[axis] + ROUND_OFF_M)
}

/// ⚖️ What the shape says about the containment of the product.
enum Containment {
    Inside,
    Outside(LocalizedCopy),
    Unset(Vec<SubjectRef>),
    Unsure(SubjectRef, LocalizedCopy),
    OutsideModel,
}

fn product_containment(doc: &Iso16757Snapshot, id: &str, object: &GeometryObject, outer: BoundingBox, users: &[GeometryUser<'_>], effort: &mut Effort) -> Containment {
    let geometry = &doc.geometry;
    let field = subject(id, format!("geometry.objects.{id}.shape"), "Shape of the product", "Form des Produkts");
    let Some(shape) = object.shape.as_ref() else { return Containment::Unset(vec![field]) };
    let bounds = match bounding_box_within(shape, geometry, effort) {
        Ok(bounds) => bounds,
        Err(SolidError::OutsideModel) => return Containment::OutsideModel,
        Err(error) => {
            let (en, de) = error.words();
            return Containment::Unsure(field, copy(format!("{en}, so the bounds of the product are not known."), format!("{de}, daher sind die Grenzen des Produkts nicht bekannt.")));
        }
    };
    let parts = shape_parts(geometry, id, shape);
    if let Some(negative) = dimension_where(id, &parts, |value| value < 0.0).into_iter().next() {
        return Containment::Unsure(negative, copy("the dimension is negative, so the bounds of the product are not known.", "das Maß ist negativ, daher sind die Grenzen des Produkts nicht bekannt."));
    }
    let cut = |field: SubjectRef| Containment::Unsure(field, copy("the uncut solids extend outside the overall space; whether the remaining body does is not computed.", "die ungeschnittenen Körper ragen über den Gesamtraum hinaus; ob der verbleibende Körper das tut, wird nicht berechnet."));
    if !holds(outer, bounds) {
        return if parts.cut { cut(field) } else { Containment::Outside(copy("The product extends outside the overall space.", "Das Produkt ragt über den Gesamtraum hinaus.")) };
    }
    let blank = dimension_where(id, &parts, |value| value == 0.0);
    if !blank.is_empty() {
        return Containment::Unset(blank);
    }
    let used: Vec<(&String, &String)> = object.parameter_bindings.iter().filter(|(name, _)| parts.primitives.iter().any(|(path, _, parameters)| path.starts_with(&field.path) && parameters.contains_key(name.as_str()))).collect();
    let unresolved = |name: &str| Containment::Unsure(
        subject(id, format!("geometry.objects.{id}.parameterBindings.{name}"), "Parameter binding", "Parameterbindung"),
        copy(format!("the dimension '{name}' takes the value of a property, and not every product with this geometry gives a length greater than 0 for it."), format!("das Maß '{}' erhält den Wert einer Eigenschaft, und nicht jedes Produkt mit dieser Geometrie gibt dafür eine Länge größer als 0 an.", dimension_word(name))),
    );
    if let Some(bound) = parts.bound.into_iter().next() {
        return Containment::Unsure(bound, copy("a referenced shape takes dimensions from properties; they are not resolved here.", "eine verwendete Form erhält Maße aus Eigenschaften; sie werden hier nicht aufgelöst."));
    }
    if let (Some((name, _)), true) = (used.first(), users.is_empty()) {
        return unresolved(name);
    }
    let definitions: Vec<_> = used.iter().map(|(name, property)| (*name, doc.catalogue.property_definitions.iter().find(|definition| definition.id == **property))).collect();
    let mut tried = HashSet::new();
    for user in users.iter().filter(|_| !used.is_empty()) {
        let mut values = HashMap::new();
        for (name, definition) in &definitions {
            let Some(length) = definition.and_then(|definition| metres(user.value(&definition.id)?, definition)) else { return unresolved(name) };
            values.insert((*name).clone(), length);
        }
        if !tried.insert(definitions.iter().map(|(name, _)| values[*name].to_bits()).collect::<Vec<_>>()) {
            continue;
        }
        match bounding_box_within(&helpers::substitute_parameters(shape, &values), geometry, effort) {
            Ok(bounds) if holds(outer, bounds) => {}
            Ok(_) if parts.cut => return cut(field),
            Ok(_) => return Containment::Outside(copy(format!("With the property values of '{}' the product extends outside the overall space.", user.name()), format!("Mit den Eigenschaftswerten von '{}' ragt das Produkt über den Gesamtraum hinaus.", user.name()))),
            Err(_) => return Containment::OutsideModel,
        }
    }
    Containment::Inside
}

/// 📦️ Verifies the declared overall space against the product shape and the other declared envelopes.
pub(super) fn check_overall_space(doc: &Iso16757Snapshot, id: &str, object: &GeometryObject, users: &[GeometryUser<'_>], note: &LocalizedCopy, report: &mut CheckReport, effort: &mut Effort) {
    let mut overall = object.spaces.iter().filter(|space| space.kind == SpaceKind::Overall);
    let Some(space) = overall.next() else { return };
    let key = format!("iso16757.2.5.3.1.overall.{id}");
    let target = subject(id, format!("geometry.objects.{id}.spaces"), id, id);
    let title = copy("Overall space covers the product and its clearance envelopes", "Gesamtraum umfasst das Produkt und seine Freiraumhüllen");
    let outer = space.bounds;
    let corrective_action = vec![Remedy::advisory(target.clone(), copy("Revise the single overall space so it covers the product and the declared envelopes.", "Den einzelnen Gesamtraum so anpassen, dass das Produkt und die erklärten Hüllen enthalten sind."))];
    let result = if overall.next().is_some() {
        fail(key, "2", "5.3.1", target, title, copy("Model the overall space with one primitive.", "Den Gesamtraum mit einem Primitiv modellieren."), corrective_action)
    } else if envelope_volume(outer.min, outer.max).is_none() {
        fail(key, "2", "5.3.1", target, title, copy("The overall space has invalid bounds.", "Der Gesamtraum hat ungültige Grenzen."), corrective_action)
    } else if let Some(outside) = object.spaces.iter().filter(|other| other.kind != SpaceKind::Overall).find(|other| !contains_box(outer.min, outer.max, other.bounds.min, other.bounds.max)) {
        fail(key, "2", "5.3.1", target, title, copy(
            format!("The envelope '{}' is invalid or extends outside the overall space.", outside.id),
            format!("Die Hülle '{}' ist ungültig oder ragt über den Gesamtraum hinaus.", outside.id),
        ), corrective_action)
    } else {
        match product_containment(doc, id, object, outer, users, effort) {
            Containment::Inside => pass(key, "2", "5.3.1", target, title, with_note(copy("The modeled product and all declared envelopes fit.", "Das modellierte Produkt und alle erklärten Hüllen liegen innerhalb des Gesamtraums."), note)),
            Containment::Outside(explanation) => fail(key, "2", "5.3.1", target, title, with_note(explanation, note), corrective_action),
            Containment::Unset(fields) => open(key, "2", "5.3.1", title, &fields),
            Containment::OutsideModel => outside_model(key, "5.3.1", id, title),
            Containment::Unsure(field, reason) => {
                let name = named(&field);
                let explanation = copy(format!("{}: {} The row is neither passed nor failed.", name.en, reason.en), format!("{}: {} Die Zeile gilt weder als erfüllt noch als nicht erfüllt.", name.de, reason.de));
                let advice = Remedy::advisory(field.clone(), copy("Correct this entry so that the bounds of the product can be computed.", "Diesen Eintrag so berichtigen, dass die Grenzen des Produkts berechenbar sind."));
                assess(key, "2", "5.3.1", field, title, explanation, CheckStatus::UnverifiedBasis, q_dim(0.0), q_dim(0.0), vec![advice])
            }
        }
    };
    report.push(result);
}
