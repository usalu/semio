//! 🖼️ A preview computed in a construction plane's frame, moved into the world the viewport draws.
//! @see [`super::work_plane::WorkPlane`]

use super::display::{PreviewAnnotation, ViewportPreview};
use super::{parse_vec3, vec3_json};
use super::work_plane::WorkPlane;
use semio_framework_value::DslValue;

/// 📦️ The twelve edges of a `box-preview` item as segments: a tilted box has no corner-pair form.
fn box_segments(item: &DslValue, plane: &WorkPlane) -> Vec<DslValue> {
    let (Some(a), Some(b)) = (item.get("cornerA").and_then(parse_vec3), item.get("cornerB").and_then(parse_vec3)) else { return Vec::new() };
    let height = item.get("height").and_then(DslValue::as_f64).unwrap_or(0.0);
    let (sine, cosine) = item.get("yaw").and_then(DslValue::as_f64).unwrap_or(0.0).sin_cos();
    let (width, depth) = (b[0] - a[0], b[1] - a[1]);
    let corner = |at: usize| {
        let (x, y) = ([0.0, width, width, 0.0][at % 4], [0.0, 0.0, depth, depth][at % 4]);
        plane.to_world([a[0] + x * cosine - y * sine, a[1] + x * sine + y * cosine, a[2] + if at < 4 { 0.0 } else { height }])
    };
    let tone = item.get("tone").cloned();
    let role = item.get("role").cloned().unwrap_or(DslValue::Null);
    (0..4)
        .flat_map(|at| [(at, (at + 1) % 4), (at + 4, (at + 1) % 4 + 4), (at, at + 4)])
        .map(|(from, to)| {
            let mut fields = vec![("kind".to_string(), DslValue::String("segment".into())), ("role".to_string(), role.clone()), ("from".to_string(), vec3_json(corner(from))), ("to".to_string(), vec3_json(corner(to)))];
            fields.extend(tone.clone().map(|tone| ("tone".to_string(), tone)));
            DslValue::Object(fields)
        })
        .collect()
}

fn item_to_world(item: DslValue, plane: &WorkPlane) -> Vec<DslValue> {
    if item.get("kind").and_then(DslValue::as_str) == Some("box-preview") {
        return box_segments(&item, plane);
    }
    let DslValue::Object(mut fields) = item else { return vec![item] };
    let point = |value: &DslValue| parse_vec3(value).map(|point| vec3_json(plane.to_world(point)));
    for (key, value) in &mut fields {
        let moved = match key.as_str() {
            "position" | "from" | "to" | "origin" | "center" => point(value),
            "axis" | "normal" | "direction" => parse_vec3(value).map(|vector| vec3_json(plane.vector_to_world(vector))),
            "points" => value.as_array().map(|points| DslValue::Array(points.iter().map(|entry| point(entry).unwrap_or_else(|| entry.clone())).collect())),
            _ => None,
        };
        if let Some(moved) = moved {
            *value = moved;
        }
    }
    vec![DslValue::Object(fields)]
}

/// 🌍️ `preview` in world terms; the ground plane leaves it as it is.
pub fn preview_to_world(mut preview: ViewportPreview, plane: &WorkPlane) -> ViewportPreview {
    if plane.is_ground() {
        return preview;
    }
    preview.items = preview.items.into_iter().flat_map(|item| item_to_world(item, plane)).collect();
    for annotation in &mut preview.annotations {
        match annotation {
            PreviewAnnotation::Label { anchor, .. } => *anchor = plane.to_world(*anchor),
            PreviewAnnotation::Snap { position, .. } => *position = plane.to_world(*position),
            PreviewAnnotation::Dimension { from, to, offset, .. } => {
                (*from, *to, *offset) = (plane.to_world(*from), plane.to_world(*to), plane.vector_to_world(*offset));
            }
            PreviewAnnotation::Angle { vertex, direction_a, direction_b, .. } => {
                (*vertex, *direction_a, *direction_b) = (plane.to_world(*vertex), plane.vector_to_world(*direction_a), plane.vector_to_world(*direction_b));
            }
        }
    }
    preview
}
