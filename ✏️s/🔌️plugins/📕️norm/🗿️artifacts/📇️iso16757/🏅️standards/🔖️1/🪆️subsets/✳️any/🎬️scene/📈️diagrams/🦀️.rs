//! 📈️ Diagrams: per geometry object a plan (width x, depth z) and an elevation (width x, height y) of the body primitives, space envelopes and ports, plus the space table; each with a table twin whose columns list every envelope corner.

use super::kit::{base_id, object_ref};
use super::layout::{drawable, extent_of, leaf_extent};
use super::model::part_2::solid::{placed_primitives_within, within_model, Effort};
use super::model::part_2::GeometryObject;
use super::model::Iso16757Snapshot;
use super::norm::{governing_check, CheckReport};
use super::scene::projection_kit::diagram_parts::{self, checked_marker_id, column, stroke};
use super::scene::*;
use super::words;

fn loc(en: &str, de: &str) -> LocalizedCopy {
    LocalizedCopy::new(en, de)
}

fn ring(lo: [f64; 3], hi: [f64; 3], axes: (usize, usize)) -> Vec<Vec2> {
    let (a, b) = axes;
    [(lo[a], lo[b]), (hi[a], lo[b]), (hi[a], hi[b]), (lo[a], hi[b]), (lo[a], lo[b])].into_iter().map(|(x, y)| Vec2::new(x, y)).collect()
}

fn known(report: &CheckReport, id: &str) -> Option<String> {
    governing_check(report.checks.iter().filter(|c| c.subject.entity_id == id)).map(|c| c.id.clone())
}

/// 🚧️ The outlines of body primitives one view draws.
pub const MAX_OUTLINES: usize = 500;

fn view(document: &Iso16757Snapshot, report: &CheckReport, effort: &mut Effort, id: &str, object: &GeometryObject, axes: (usize, usize), key: &str, names: ((&str, &str), (&str, &str), (&str, &str))) -> Diagram2d {
    let body = object.shape.as_ref().map(|shape| placed_primitives_within(shape, &document.geometry, effort));
    let refused = body.as_ref().and_then(|body| body.as_ref().err()).map(|cause| cause.words());
    let found = body.and_then(Result::ok).unwrap_or_default();
    let (total, drawn) = (found.len(), found.len().min(MAX_OUTLINES));
    let parts = object.spaces.iter().filter(|s| !drawable(&s.bounds)).count() + object.ports.iter().filter(|p| !within_model(&p.position)).count();
    let mut gap = (String::new(), String::new());
    if let Some((en, de)) = refused {
        let place = crate::layout::body_name(id, key == "symbolic");
        gap.0 += &format!(" The body is not drawn. {}: {en}.", place.0);
        gap.1 += &format!(" Der Körper ist nicht gezeichnet. {}: {de}.", place.1);
    }
    if drawn < total {
        gap.0 += &format!(" Only the first {drawn} of {total} body primitives are drawn.");
        gap.1 += &format!(" Nur die ersten {drawn} von {total} Grundkörpern sind gezeichnet.");
    }
    if parts > 0 {
        gap.0 += &format!(" Spaces or ports not drawn, because outside the range of our model: {parts}.");
        gap.1 += &format!(" Nicht gezeichnete Räume oder Anschlüsse, weil außerhalb des Bereichs unseres Modells: {parts}.");
    }
    let bounds = extent_of(&found, object);
    let pad = 0.05 * (bounds.max[axes.0] - bounds.min[axes.0]).max(bounds.max[axes.1] - bounds.min[axes.1]).max(0.1);
    let mut series = Vec::new();
    for (index, leaf) in found.iter().take(MAX_OUTLINES).enumerate() {
        let (lo, hi) = leaf_extent(leaf);
        let (en, de) = words::both(words::shape(leaf.shape.kind()), leaf.shape.kind());
        series.push(Series::Polyline { id: format!("body-{index}"), label: loc(&format!("Body primitive {} ({en})", index + 1), &format!("Grundkörper {} ({de})", index + 1)), points: ring(lo, hi, axes), style: stroke(Tone::Info, 2.0, Dash::Solid) });
    }
    for space in object.spaces.iter().filter(|s| drawable(&s.bounds)) {
        let (en, de) = words::space(space.kind);
        series.push(Series::Polyline { id: format!("space-{}", space.id), label: loc(&format!("{en} {}", space.id), &format!("{de} {}", space.id)), points: ring(space.bounds.min, space.bounds.max, axes), style: stroke(Tone::Neutral, 1.5, Dash::Dashed) });
    }
    let checked = known(report, id);
    let markers = object
        .ports
        .iter()
        .filter(|p| within_model(&p.position))
        .map(|p| {
            let (en, de) = words::both(words::medium(&p.medium), &p.medium);
            Marker { id: checked_marker_id(&format!("port-{}", p.id), &checked), at: Vec2::new(p.position[axes.0], p.position[axes.1]), shape: MarkerShape::Diamond, tone: Tone::Neutral, label: loc(&format!("Port {} ({en})", p.id), &format!("Anschluss {} ({de})", p.id)), utilisation: None, bound_check: checked.clone(), binding: None }
        })
        .collect();
    let axis = |name: (&str, &str), axis: usize| diagram_parts::axis(name.0, name.1, QuantityKind::Length, "m", AxisScale::Linear, Some((bounds.min[axis] - pad, bounds.max[axis] + pad)));
    let rows = object.spaces.iter().map(|s| s.bounds).collect::<Vec<_>>();
    let collect = |pick: &dyn Fn(&super::model::part_2::BoundingBox) -> f64| rows.iter().map(pick).collect::<Vec<f64>>();
    let table = vec![
        column("Minimum x", "Minimum x", "m", collect(&|b| b.min[0])),
        column("Maximum x", "Maximum x", "m", collect(&|b| b.max[0])),
        column("Minimum y", "Minimum y", "m", collect(&|b| b.min[1])),
        column("Maximum y", "Maximum y", "m", collect(&|b| b.max[1])),
        column("Minimum z", "Minimum z", "m", collect(&|b| b.min[2])),
        column("Maximum z", "Maximum z", "m", collect(&|b| b.max[2])),
    ];
    Diagram2d {
        id: format!("{key}:{id}"),
        title: loc(&format!("{} – {id}", names.0.0), &format!("{} – {id}", names.0.1)),
        description: loc(&format!("{} of the body primitives, space envelopes and ports of the geometry object (ISO 16757-2).{}", names.1.0, gap.0), &format!("{} der Grundkörper, Raumhüllen und Anschlüsse des Geometrieobjekts (ISO 16757-2).{}", names.1.1, gap.1)),
        axes: vec![axis(names.2, axes.0), axis(if axes.1 == 2 { ("Depth z", "Tiefe z") } else { ("Height y", "Höhe y") }, axes.1)],
        series,
        markers,
        annotations: Vec::new(),
        focus: Some(object_ref(id)),
        legend: true,
        table_twin: DataTable { columns: table },
    }
}

/// 📈️ The diagrams of every geometry object, or of the object `focus` names.
pub fn diagrams(document: &Iso16757Snapshot, report: &CheckReport, focus: Option<&str>) -> Vec<Diagram2d> {
    let (mut out, mut effort) = (Vec::new(), Effort::drawing());
    for (id, object) in document.geometry.objects.iter().filter(|(id, _)| focus.is_none_or(|f| base_id(f) == id.as_str())) {
        out.push(view(document, report, &mut effort, id, object, (0, 2), "plan", (("Plan view", "Grundriss"), ("Plan view", "Grundriss"), ("Width x", "Breite x"))));
        out.push(view(document, report, &mut effort, id, object, (0, 1), "elevation", (("Elevation", "Ansicht"), ("Elevation", "Ansicht"), ("Width x", "Breite x"))));
    }
    out
}

/// 🔭️ The front elevation of the geometry object `id` as the product preview draws it: the detailed body, or with `symbolic` the symbolic representation of the object (`None` when the object has none or is unknown); ports and spaces stay on both.
pub fn preview(document: &Iso16757Snapshot, report: &CheckReport, id: &str, symbolic: bool) -> Option<Diagram2d> {
    let object = document.geometry.objects.get(id)?;
    let (shown, key, names) = if symbolic {
        (GeometryObject { shape: Some(object.symbolic.clone()?), ..object.clone() }, "symbolic", (("Symbolic preview", "Sinnbild-Vorschau"), ("Symbolic elevation", "Sinnbild-Ansicht"), ("Width x", "Breite x")))
    } else {
        (object.clone(), "detailed", (("Detailed preview", "Detail-Vorschau"), ("Detailed elevation", "Detail-Ansicht"), ("Width x", "Breite x")))
    };
    Some(view(document, report, &mut Effort::drawing(), id, &shown, (0, 1), key, names))
}
