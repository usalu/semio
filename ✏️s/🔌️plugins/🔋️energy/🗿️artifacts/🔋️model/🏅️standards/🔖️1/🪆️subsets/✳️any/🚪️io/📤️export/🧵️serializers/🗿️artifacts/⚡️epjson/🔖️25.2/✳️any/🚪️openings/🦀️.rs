//! 🚪️ Doors as `FenestrationSurface:Detailed`, and for every opening between two zones the second object EnergyPlus demands on the partner surface.
//!
//! @see https://bigladdersoftware.com/epx/docs/25-2/input-output-reference/group-thermal-zone-description-geometry.html#fenestrationsurfacedetailed

use super::*;
use crate::report::notice;
use semio_framework_diagnostic::notice::Notice;

const KIND: &str = "FenestrationSurface:Detailed";
const LAYER_KEYS: [&str; 10] = ["outside_layer", "layer_2", "layer_3", "layer_4", "layer_5", "layer_6", "layer_7", "layer_8", "layer_9", "layer_10"];
/// 🪞️ Name suffix of the object written on the partner surface, which the import collapses again.
pub const OTHER_SIDE_SUFFIX: &str = " (other side)";

/// 🚪️ Adds the doors and the partner openings to a document whose surfaces and windows are written.
pub(super) fn encode_openings(model: &Model, document: &mut Object, diagnostics: &mut Vec<Notice>) {
    let mut openings = group(document, KIND);
    encode_doors(model, &mut openings, diagnostics);
    mirror_openings(model, document, &mut openings);
    if !openings.is_empty() {
        document.insert(KIND, Value::Object(Object::from_iter(openings)));
    }
}

fn group(document: &Object, kind: &str) -> Vec<(String, Value)> {
    document.get(kind).and_then(Value::as_object).map_or_else(Vec::new, |objects| objects.iter().map(|(name, value)| (name.to_string(), value.clone())).collect())
}

fn encode_doors(model: &Model, openings: &mut Vec<(String, Value)>, diagnostics: &mut Vec<Notice>) {
    for door in &model.doors {
        let name = entity_name("Door", door.id, &door.name);
        let Some(host) = model.surfaces.iter().find(|surface| surface.id == door.surface_id) else {
            diagnostics.push(notice("epjson.door.dangling-host", KIND, &name, "not written, its host surface is missing", "nicht geschrieben, die Trägerfläche fehlt"));
            continue;
        };
        let Some(construction) = model.constructions.iter().find(|construction| construction.id == door.construction_id) else {
            diagnostics.push(notice("epjson.door.dangling-construction", KIND, &name, "not written, its construction is missing", "nicht geschrieben, ihr Aufbau fehlt"));
            continue;
        };
        let windows = model.fenestrations.iter().filter(|window| window.surface_id == host.id).count();
        let doors: Vec<EntityId> = model.doors.iter().filter(|other| other.surface_id == host.id).map(|other| other.id).collect();
        let index = windows + doors.iter().position(|other| *other == door.id).unwrap_or(0);
        let ring = if !door.vertices_m.is_empty() {
            door.vertices_m.clone()
        } else if door.area_m2 > 0.0 && door.height_m > 0.0 {
            crate::precompute::place_aperture(&host.vertices_m, &[], door.area_m2, door.height_m, door.sill_height_m, index, windows + doors.len())
        } else {
            Vec::new()
        };
        if ring.len() < 3 {
            diagnostics.push(notice("epjson.door.undetermined-geometry", KIND, &name, "not written, no rectangle fits the host surface and area", "nicht geschrieben, aus Trägerfläche und Fläche ergibt sich kein Rechteck"));
            continue;
        }
        let mut fields = vec![
            field("surface_type", if model.door_is_glazed(door) { "GlassDoor" } else { "Door" }),
            field("construction_name", entity_name("Construction", construction.id, &construction.name)),
            field("building_surface_name", entity_name("Surface", host.id, &host.name)),
        ];
        if ring.len() != 4 {
            fields.push(field("number_of_vertices", ring.len() as f64));
            diagnostics.push(notice("epjson.door.non-rectangular", KIND, &name, format!("has {} corners; EnergyPlus accepts at most four and will refuse it", ring.len()), format!("hat {} Ecken; EnergyPlus erlaubt höchstens vier und wird das Objekt ablehnen", ring.len())));
        }
        fields.extend(corner_fields(&upper_left_first(&ring)));
        openings.push(entry(name, fields));
    }
}

fn corner_fields(ring: &[Vec3]) -> Vec<(String, Value)> {
    ring.iter()
        .enumerate()
        .flat_map(|(corner, vertex)| ["x", "y", "z"].iter().zip(vertex).map(move |(axis, value)| field(&format!("vertex_{}_{axis}_coordinate", corner + 1), *value)))
        .collect()
}

fn ring_of(fields: &Object) -> Vec<Vec3> {
    let coordinate = |corner: usize, axis: &str| fields.get(&format!("vertex_{corner}_{axis}_coordinate")).and_then(Value::as_f64);
    (1..).map_while(|corner| Some([coordinate(corner, "x")?, coordinate(corner, "y")?, coordinate(corner, "z")?])).collect()
}

fn mirror_openings(model: &Model, document: &mut Object, openings: &mut Vec<(String, Value)>) {
    let mut partners = Vec::new();
    for (name, value) in openings.iter_mut() {
        let Value::Object(fields) = value else { continue };
        let host_name = fields.get("building_surface_name").and_then(Value::as_str).unwrap_or_default().to_string();
        let Some(host) = model.surfaces.iter().find(|surface| entity_name("Surface", surface.id, &surface.name) == host_name) else { continue };
        let OutsideBoundary::Interzone(partner) = host.outside_boundary_condition else { continue };
        let Some(partner) = model.surfaces.iter().find(|surface| surface.id == partner) else { continue };
        let other = format!("{name}{OTHER_SIDE_SUFFIX}");
        let construction = fields.get("construction_name").and_then(Value::as_str).unwrap_or_default().to_string();
        let mut ring = ring_of(fields);
        ring.reverse();
        let mut mirrored = vec![
            field("surface_type", fields.get("surface_type").and_then(Value::as_str).unwrap_or("Window")),
            field("construction_name", reversed_construction(document, &construction)),
            field("building_surface_name", entity_name("Surface", partner.id, &partner.name)),
            field("outside_boundary_condition_object", name.clone()),
        ];
        if ring.len() != 4 {
            mirrored.push(field("number_of_vertices", ring.len() as f64));
        }
        mirrored.extend(corner_fields(&upper_left_first(&ring)));
        fields.insert("outside_boundary_condition_object", Value::from(other.clone()));
        partners.push(entry(other, mirrored));
    }
    openings.append(&mut partners);
}

/// 🔁️ The name of the construction with the layers of `name` in reverse order, added to the document when none exists.
fn reversed_construction(document: &mut Object, name: &str) -> String {
    let mut constructions = group(document, "Construction");
    let layers = |value: &Value| value.as_object().map_or_else(Vec::new, |fields| LAYER_KEYS.iter().filter_map(|key| fields.get(key).and_then(Value::as_str).map(str::to_string)).collect::<Vec<_>>());
    let Some(mut wanted) = constructions.iter().find(|(candidate, _)| candidate == name).map(|(_, value)| layers(value)) else { return name.to_string() };
    let symmetric = wanted.iter().eq(wanted.iter().rev());
    if symmetric {
        return name.to_string();
    }
    wanted.reverse();
    if let Some((found, _)) = constructions.iter().find(|(_, value)| layers(value) == wanted) {
        return found.clone();
    }
    let reversed = format!("{name} (reversed)");
    constructions.push(entry(reversed.clone(), LAYER_KEYS.iter().zip(wanted).map(|(key, layer)| field(key, layer))));
    document.insert("Construction", Value::Object(Object::from_iter(constructions)));
    reversed
}
