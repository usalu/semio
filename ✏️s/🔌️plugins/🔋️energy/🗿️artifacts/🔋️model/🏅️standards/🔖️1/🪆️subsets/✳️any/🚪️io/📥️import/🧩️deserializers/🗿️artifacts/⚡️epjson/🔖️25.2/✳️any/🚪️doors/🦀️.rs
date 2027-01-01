//! 🚪️ `FenestrationSurface:Detailed` doors, and the two objects of an opening between two zones read as one.

use super::*;
use crate::model::Door;
use std::collections::{BTreeMap, BTreeSet};

const KIND: &str = "FenestrationSurface:Detailed";
/// 🔢️ First minted [`EntityId`] of the doors.
const DOOR_BASE: u32 = 9_000;

/// 📐️ Sill, height and area of the corners of an opening on its host.
pub(super) fn extent_on_host(host: &Surface, corners: &[[f64; 3]]) -> (f64, f64, f64) {
    let (sill, height) = match surface_normal(&host.vertices_m) {
        Some(normal) => {
            let (_, up) = surface_basis(normal);
            let along = |point: [f64; 3]| point[0] * up[0] + point[1] * up[1] + point[2] * up[2];
            let base = host.vertices_m.iter().map(|vertex| along(*vertex)).fold(f64::INFINITY, f64::min);
            let lowest = corners.iter().map(|corner| along(*corner)).fold(f64::INFINITY, f64::min);
            let highest = corners.iter().map(|corner| along(*corner)).fold(f64::NEG_INFINITY, f64::max);
            (lowest - base, highest - lowest)
        }
        None => (0.0, 0.0),
    };
    let area = aperture_area(corners);
    (sill, height, area)
}

/// 🔠️ Indexes the first matching row by the same ASCII folding used by EnergyPlus references.
pub(super) fn first_named<T>(rows: &[T], name: impl Fn(&T) -> &str) -> BTreeMap<String, usize> {
    let mut names = BTreeMap::new();
    for (index, row) in rows.iter().enumerate() {
        names.entry(name(row).to_ascii_lowercase()).or_insert(index);
    }
    names
}

pub(super) fn named(index: &BTreeMap<String, usize>, name: Option<&str>) -> Option<usize> {
    index.get(&name?.to_ascii_lowercase()).copied()
}

fn same_boundary(a: &[[f64; 3]], b: &[[f64; 3]]) -> bool {
    if a.len() != b.len() || a.len() < 3 {
        return false;
    }
    let close = |a: &[f64; 3], b: &[f64; 3]| (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2]) < 1e-6;
    for start in 0..b.len() {
        if close(&a[0], &b[start]) &&
            (a.iter().zip(b.iter().cycle().skip(start)).all(|(a, b)| close(a, b)) ||
             a.iter().zip(b.iter().rev().cycle().skip(b.len() - 1 - start)).all(|(a, b)| close(a, b))) {
            return true;
        }
    }
    false
}

fn peer(fields: &Object) -> Option<&str> {
    text(fields, "outside_boundary_condition_object").filter(|peer| !peer.is_empty())
}

/// 🪞️ Identifies the second objects of reciprocal openings and reports differences between their boundaries.
pub(super) fn mirrored_openings(rows: &[(&str, &Object)], hosts: &BTreeMap<String, usize>, model: &Model, glazing: &[(String, f64, f64, f64)], geometry: &Geometry, diagnostics: &mut Vec<Notice>) -> BTreeSet<String> {
    let mut skipped = BTreeSet::new();
    if !rows.iter().any(|(_, fields)| peer(fields).is_some()) {
        return skipped;
    }
    let openings = first_named(rows, |(name, _)| name);
    let zones: BTreeMap<_, _> = model.zones.iter().map(|zone| (zone.id.0, zone.name.as_str())).collect();
    let constructions = first_named(&model.constructions, |row| &row.name);
    let glazing_names = first_named(glazing, |(name, _, _, _)| name);

    let host_of = |fields: &Object| named(hosts, text(fields, "building_surface_name")).map(|index| &model.surfaces[index]);
    let layers = |fields: &Object| named(&constructions, text(fields, "construction_name"))
        .map(|index| model.constructions[index].layer_material_ids.as_slice());
    let optics = |fields: &Object| named(&glazing_names, text(fields, "construction_name")).map(|index| {
        let (_, u, shgc, vlt) = &glazing[index];
        (*u, *shgc, *vlt)
    });
    let world = |fields: &Object, host: &Surface| {
        let zone = zones.get(&host.zone_id.0).copied().unwrap_or_default();
        geometry.world(zone, aperture_corners(fields))
    };
    for &(name, fields) in rows {
        let Some(peer_name) = peer(fields) else { continue };
        let Some(other) = named(&openings, Some(peer_name)) else {
            diagnostics.push(notice("epjson.fenestration.boundary-object-ignored", KIND, name, format!("its boundary object \"{peer_name}\" is not in the file and is ignored"), format!("sein Randobjekt \"{peer_name}\" steht nicht in der Datei und wird ignoriert")));
            continue;
        };
        let (other_name, other_fields) = rows[other];
        let reciprocal = peer(other_fields).is_some_and(|back| back.eq_ignore_ascii_case(name));
        let pair = host_of(fields).zip(host_of(other_fields))
            .filter(|(host, other)| reciprocal && host.outside_boundary_condition == OutsideBoundary::Interzone(other.id));
        let Some((host, other_host)) = pair else {
            diagnostics.push(notice("epjson.fenestration.boundary-object-ignored", KIND, name, "its boundary object is not a reciprocal opening on the other side of its host", "sein Randobjekt ist keine gegenseitige Öffnung auf der anderen Seite der Trägerfläche"));
            continue;
        };
        if host.id.0 <= other_host.id.0 {
            continue;
        }
        skipped.insert(name.to_ascii_lowercase());
        let same_layers = match (layers(fields), layers(other_fields)) {
            (Some(a), Some(b)) => a.iter().eq(b.iter().rev()),
            (None, None) => true,
            _ => false,
        };
        let same_type = text(fields, "surface_type").unwrap_or("Window")
            .eq_ignore_ascii_case(text(other_fields, "surface_type").unwrap_or("Window"));
        if !same_boundary(&world(fields, host), &world(other_fields, other_host))
            || !same_layers || optics(fields) != optics(other_fields) || !same_type {
            diagnostics.push(notice("epjson.fenestration.sides-differ", KIND, name, format!("differs from its other side \"{other_name}\", which alone is kept"), format!("weicht von der Gegenseite \"{other_name}\" ab, die allein übernommen wird")));
        }
    }
    skipped
}

/// 🧱️ Whether an opening is left out: the second object of a pair, or one on a surface whose partner already carries openings.
pub(super) fn left_out(name: &str, mirrored: &BTreeSet<String>, host: &Surface, occupied: &BTreeSet<u32>, diagnostics: &mut Vec<Notice>) -> bool {
    if mirrored.contains(&name.to_ascii_lowercase()) {
        return true;
    }
    let OutsideBoundary::Interzone(partner) = host.outside_boundary_condition else { return false };
    let taken = occupied.contains(&partner.0);
    if taken {
        diagnostics.push(notice("epjson.fenestration.other-side", KIND, name, "skipped, the other side of its wall already carries the openings", "übersprungen, die Gegenseite der Wand trägt bereits die Öffnungen"));
    }
    taken
}

/// 🚪️ Takes a `Door`, or a `GlassDoor` with a layered construction, as a [`Door`]; `false` leaves the object to the window path.
pub(super) fn decode_door(name: &str, fields: &Object, host: &Surface, corners: &[[f64; 3]], stack: Option<usize>, model: &mut Model, diagnostics: &mut Vec<Notice>) -> bool {
    let surface_type = text(fields, "surface_type").unwrap_or("Window");
    let opaque = surface_type.eq_ignore_ascii_case("Door");
    if !opaque && !surface_type.eq_ignore_ascii_case("GlassDoor") {
        return false;
    }
    let Some(construction) = stack.and_then(|index| model.constructions.get(index)) else {
        if opaque {
            diagnostics.push(notice("epjson.door.unknown-construction", KIND, name, "skipped, its construction is not an imported layered construction", "übersprungen, ihr Aufbau ist kein übernommener Schichtaufbau"));
        }
        return opaque;
    };
    let construction_id = construction.id;
    let valid = model.door_construction_is_valid(construction);
    let glazed = construction.layer_material_ids.iter().any(|id| model.glazing_materials.iter().any(|pane| pane.id == *id));
    if !valid || glazed == opaque {
        diagnostics.push(notice("epjson.door.invalid-construction", KIND, name, "skipped, its construction does not match the door type or has unsupported layers", "übersprungen, ihr Aufbau passt nicht zum Türtyp oder hat nicht unterstützte Schichten"));
        return true;
    }
    if corners.len() < 3 {
        diagnostics.push(notice("epjson.fenestration.degenerate", KIND, name, "skipped, it has fewer than three corners", "übersprungen, es hat weniger als drei Ecken"));
        return true;
    }
    let (sill_height_m, height_m, area_m2) = extent_on_host(host, corners);
    let id = EntityId(DOOR_BASE + model.doors.len() as u32);
    model.doors.push(Door { id, name: name.to_string(), surface_id: host.id, construction_id, area_m2, height_m, sill_height_m, vertices_m: corners.to_vec() });
    true
}
