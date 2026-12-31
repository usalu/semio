//! 🚪️ EnergyPlus door objects and reciprocal objects for one-sided interzone openings.
//!
//! @see https://bigladdersoftware.com/epx/docs/25-2/input-output-reference/group-thermal-zone-description-geometry.html#fenestrationsurfacedetailed

use super::*;
use crate::report::notice;
use semio_framework_diagnostic::notice::Notice;
use std::collections::{HashMap, HashSet};

const KIND: &str = "FenestrationSurface:Detailed";
const LAYER_KEYS: [&str; 10] = ["outside_layer", "layer_2", "layer_3", "layer_4", "layer_5", "layer_6", "layer_7", "layer_8", "layer_9", "layer_10"];
const OTHER_SIDE_SUFFIX: &str = " (other side)";

/// 🪞️ Writes physical doors alongside windows and pairs each interzone record with its other side.
pub(super) fn encode_openings(model: &Model, document: &mut Object, mut openings: Vec<(String, Value)>, surfaces: &HashMap<EntityId, &Surface>, diagnostics: &mut Vec<Notice>) {
    if openings.is_empty() && model.doors.is_empty() {
        return;
    }
    let mut names: HashSet<_> = openings.iter().map(|(name, _)| name.to_lowercase()).collect();
    let mut hosted = HashMap::<_, (usize, usize)>::new();
    for window in &model.fenestrations {
        let counts = hosted.entry(window.surface_id).or_default();
        counts.0 += 1;
        counts.1 += 1;
    }
    for door in &model.doors {
        hosted.entry(door.surface_id).or_default().1 += 1;
    }
    let constructions: HashMap<_, _> = model.constructions.iter().map(|construction| (construction.id, construction)).collect();
    let glazing_layers: HashSet<_> = model.glazing_materials.iter().map(|layer| layer.id).collect();
    let emitted_hosts = emitted_names(document, "BuildingSurface:Detailed");
    let emitted_constructions = emitted_names(document, "Construction");
    for door in &model.doors {
        let name = entity_name("Door", door.id, &door.name);
        let counts = hosted.get_mut(&door.surface_id).expect("all door hosts are counted");
        let (index, count) = *counts;
        counts.0 += 1;
        let host = surfaces.get(&door.surface_id).copied();
        let construction = constructions.get(&door.construction_id).copied();
        let (Some(host), Some(construction)) = (host, construction) else {
            diagnostics.push(notice("epjson.door.reference-unsupported", KIND, &name, "not written, its host or construction is missing", "nicht geschrieben, ihre Trägerfläche oder ihr Aufbau fehlt"));
            continue;
        };
        let host_name = entity_name("Surface", host.id, &host.name);
        let construction_name = entity_name("Construction", construction.id, &construction.name);
        if !emitted_hosts.contains(&host_name) || !emitted_constructions.contains(&construction_name) {
            diagnostics.push(notice("epjson.door.reference-unsupported", KIND, &name, "not written, its host or construction could not be written", "nicht geschrieben, ihre Trägerfläche oder ihr Aufbau konnte nicht geschrieben werden"));
            continue;
        }
        if !door.has_valid_properties() {
            diagnostics.push(notice("epjson.door.geometry-unsupported", KIND, &name, "not written, its area, height or sill is invalid", "nicht geschrieben, ihre Fläche, Höhe oder Schwelle ist ungültig"));
            continue;
        }
        let mut ring = if door.vertices_m.is_empty() {
            crate::precompute::place_aperture(&host.vertices_m, &[], door.area_m2, door.height_m, door.sill_height_m, index, count)
        } else {
            door.vertices_m.clone()
        };
        let Some((triangles, split)) = opening_partition(host, &mut ring) else {
            diagnostics.push(notice("epjson.door.geometry-unsupported", KIND, &name, "not written, its polygon is not a simple planar ring on its host", "nicht geschrieben, das Polygon ist kein einfaches ebenes Polygon auf der Trägerfläche"));
            continue;
        };
        if !crate::thermal_geometry::ContainmentCheck::contains(&host.vertices_m, &ring) {
            diagnostics.push(notice("epjson.door.geometry-unsupported", KIND, &name, "not written, its polygon extends outside its host", "nicht geschrieben, ihr Polygon liegt teilweise außerhalb der Trägerfläche"));
            continue;
        }
        let surface_type = if construction.layer_material_ids.iter().any(|id| glazing_layers.contains(id)) { "GlassDoor" } else { "Door" };
        if split {
            for (part, triangle) in triangles.iter().enumerate() {
                let piece = triangle.map(|index| ring[index]);
                let name = unused_name(&mut names, format!("{name} Triangle {}", part + 1));
                openings.push(entry(name, opening_fields(surface_type, &construction_name, &host_name, &piece)));
            }
        } else {
            let name = unused_name(&mut names, name);
            openings.push(entry(name, opening_fields(surface_type, &construction_name, &host_name, &ring)));
        }
    }
    mirror_openings(document, &mut openings, surfaces, &emitted_hosts, &mut names, diagnostics);
    if !openings.is_empty() {
        document.insert(KIND, Value::Object(Object::from_iter(openings)));
    }
}

fn emitted_names(document: &Object, kind: &str) -> HashSet<String> {
    document.get(kind).and_then(Value::as_object).map_or_else(HashSet::new, |group| group.iter().map(|(name, _)| name.to_string()).collect())
}

fn unused_name(names: &mut HashSet<String>, mut name: String) -> String {
    while !names.insert(name.to_lowercase()) { name.push('_'); }
    name
}

fn opening_fields(surface_type: &str, construction: &str, host: &str, ring: &[Vec3]) -> Vec<(String, Value)> {
    let mut fields = vec![field("surface_type", surface_type), field("construction_name", construction), field("building_surface_name", host)];
    if ring.len() == 3 { fields.push(field("number_of_vertices", 3i64)); }
    fields.extend(upper_left_first(ring).iter().enumerate().flat_map(|(corner, vertex)| {
        ["x", "y", "z"].into_iter().zip(*vertex).map(move |(axis, value)| field(&format!("vertex_{}_{axis}_coordinate", corner + 1), value))
    }));
    fields
}

fn ring_of(fields: &Object) -> Vec<Vec3> {
    let coordinate = |corner: usize, axis: &str| fields.get(&format!("vertex_{corner}_{axis}_coordinate")).and_then(Value::as_f64);
    (1..=4).map_while(|corner| Some([coordinate(corner, "x")?, coordinate(corner, "y")?, coordinate(corner, "z")?])).collect()
}

fn label<'a>(fields: &'a Object, key: &str) -> &'a str {
    fields.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn mirror_openings(document: &mut Object, openings: &mut Vec<(String, Value)>, surfaces: &HashMap<EntityId, &Surface>, emitted_hosts: &HashSet<String>, names: &mut HashSet<String>, diagnostics: &mut Vec<Notice>) {
    let by_name: HashMap<_, _> = surfaces.values().map(|surface| (entity_name("Surface", surface.id, &surface.name), *surface)).collect();
    let occupied: HashSet<_> = openings.iter().filter_map(|(_, fields)| {
        by_name.get(label(fields.as_object()?, "building_surface_name")).map(|surface| surface.id)
    }).collect();
    let mut reversals = HashMap::new();
    let mut partners = Vec::new();
    for (name, value) in openings.iter_mut() {
        let Value::Object(fields) = value else { continue };
        let Some(host) = by_name.get(label(fields, "building_surface_name")) else { continue };
        let OutsideBoundary::Interzone(partner_id) = host.outside_boundary_condition else { continue };
        let Some(partner) = surfaces.get(&partner_id).filter(|partner| {
            partner.outside_boundary_condition == OutsideBoundary::Interzone(host.id) && !occupied.contains(&partner_id)
        }) else {
            diagnostics.push(notice("epjson.opening.pair-unsupported", KIND, name, "an interior opening requires an empty reciprocal host surface", "eine Innenöffnung benötigt eine leere zugehörige Trägerfläche auf der Gegenseite"));
            continue;
        };
        let partner_name = entity_name("Surface", partner.id, &partner.name);
        if !emitted_hosts.contains(&partner_name) {
            diagnostics.push(notice("epjson.opening.pair-unsupported", KIND, name, "its reciprocal host surface could not be written", "ihre Trägerfläche auf der Gegenseite konnte nicht geschrieben werden"));
            continue;
        }
        let mut ring = ring_of(fields);
        if !crate::thermal_geometry::polygon_lies_on_plane(&ring, &partner.vertices_m, 1e-6)
            || !crate::thermal_geometry::ContainmentCheck::contains(&partner.vertices_m, &ring)
        {
            diagnostics.push(notice("epjson.opening.pair-unsupported", KIND, name, "its polygon does not fit the reciprocal host surface", "ihr Polygon passt nicht in die Trägerfläche auf der Gegenseite"));
            continue;
        }
        ring.reverse();
        let other = unused_name(names, format!("{name}{OTHER_SIDE_SUFFIX}"));
        let construction = label(fields, "construction_name");
        let construction = reversals.entry(construction.to_string()).or_insert_with(|| reversed_construction(document, construction));
        let mut mirrored = opening_fields(label(fields, "surface_type"), construction, &partner_name, &ring);
        mirrored.push(field("outside_boundary_condition_object", name.clone()));
        fields.insert("outside_boundary_condition_object", Value::from(other.clone()));
        partners.push(entry(other, mirrored));
    }
    openings.append(&mut partners);
}

fn reversed_construction(document: &mut Object, name: &str) -> String {
    let Some(Value::Object(constructions)) = document.get_mut("Construction") else { return name.to_string() };
    let layers = |value: &Value| value.as_object().map_or_else(Vec::new, |fields| {
        LAYER_KEYS.iter().filter_map(|key| fields.get(key).and_then(Value::as_str).map(str::to_string)).collect::<Vec<_>>()
    });
    let Some(mut wanted) = constructions.get(name).map(layers) else { return name.to_string() };
    if wanted.iter().eq(wanted.iter().rev()) {
        return name.to_string();
    }
    wanted.reverse();
    if let Some((found, _)) = constructions.iter().find(|(_, value)| layers(value) == wanted) {
        return found.to_string();
    }
    let mut reversed = format!("{name} (reversed)");
    while constructions.contains_key(&reversed) { reversed.push('_'); }
    constructions.insert(reversed.clone(), Value::Object(Object::from_iter(LAYER_KEYS.iter().zip(wanted).map(|(key, layer)| field(key, layer)))));
    reversed
}
