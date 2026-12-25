//! 🚪️ `FenestrationSurface:Detailed` doors, and the two objects of an opening between two zones read as one.

use super::*;
use crate::model::Door;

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
    let area = if corners.len() == 4 { distance(corners[0], corners[1]) * distance(corners[1], corners[2]) } else { crate::geometry::surface_area_m2(corners) };
    (sill, height, area)
}

/// 🪞️ The lower-cased names of the second objects of paired openings, noticing links that name nothing and pairs whose sides differ.
pub(super) fn mirrored_openings(root: &Object, model: &Model, diagnostics: &mut Vec<Notice>) -> std::collections::BTreeSet<String> {
    let rows = objects(root, KIND);
    let mut skipped = std::collections::BTreeSet::new();
    for (index, (name, fields)) in rows.iter().enumerate() {
        let Some(peer_name) = text(fields, "outside_boundary_condition_object").filter(|peer| !peer.is_empty()) else { continue };
        let Some(peer) = rows.iter().position(|(candidate, _)| candidate.eq_ignore_ascii_case(peer_name)) else {
            diagnostics.push(notice("epjson.fenestration.boundary-object-ignored", KIND, name, format!("its boundary object \"{peer_name}\" is not in the file and is ignored"), format!("sein Randobjekt \"{peer_name}\" steht nicht in der Datei und wird ignoriert")));
            continue;
        };
        let suffixed = |name: &str| name.ends_with(crate::export::epjson::OTHER_SIDE_SUFFIX);
        let second = if suffixed(name) == suffixed(rows[peer].0) { index > peer } else { suffixed(name) };
        if !second {
            continue;
        }
        skipped.insert(name.to_lowercase());
        let layers = |fields: &Object| {
            let construction = model.constructions.iter().find(|construction| name_matches(&construction.name, text(fields, "construction_name")));
            construction.map(|construction| construction.layer_material_ids.clone())
        };
        let reversed = layers(rows[peer].1).map(|mut layers| {
            layers.reverse();
            layers
        });
        if layers(fields) != reversed || text(fields, "surface_type") != text(rows[peer].1, "surface_type") {
            diagnostics.push(notice("epjson.fenestration.sides-differ", KIND, name, format!("differs from its other side \"{}\", which alone is kept", rows[peer].0), format!("weicht von der Gegenseite \"{}\" ab, die allein übernommen wird", rows[peer].0)));
        }
    }
    skipped
}

/// 🧱️ Whether an opening is left out: the second object of a pair, or one on a surface whose partner already carries openings.
pub(super) fn left_out(name: &str, mirrored: &std::collections::BTreeSet<String>, host: &Surface, model: &Model, diagnostics: &mut Vec<Notice>) -> bool {
    if mirrored.contains(&name.to_lowercase()) {
        return true;
    }
    let OutsideBoundary::Interzone(partner) = host.outside_boundary_condition else { return false };
    let taken = model.fenestrations.iter().any(|window| window.surface_id == partner) || model.doors.iter().any(|door| door.surface_id == partner);
    if taken {
        diagnostics.push(notice("epjson.fenestration.other-side", KIND, name, "skipped, the other side of its wall already carries the openings", "übersprungen, die Gegenseite der Wand trägt bereits die Öffnungen"));
    }
    taken
}

/// 🚪️ Takes a `Door`, or a `GlassDoor` with a layered construction, as a [`Door`]; `false` leaves the object to the window path.
pub(super) fn decode_door(name: &str, fields: &Object, host: &Surface, corners: &[[f64; 3]], model: &mut Model, diagnostics: &mut Vec<Notice>) -> bool {
    let surface_type = text(fields, "surface_type").unwrap_or("Window");
    let opaque = surface_type.eq_ignore_ascii_case("Door");
    if !opaque && !surface_type.eq_ignore_ascii_case("GlassDoor") {
        return false;
    }
    let construction = model.constructions.iter().find(|construction| name_matches(&construction.name, text(fields, "construction_name"))).map(|construction| construction.id);
    let Some(construction_id) = construction else {
        if opaque {
            diagnostics.push(notice("epjson.door.unknown-construction", KIND, name, "skipped, its construction is not an imported layered construction", "übersprungen, ihr Aufbau ist kein übernommener Schichtaufbau"));
        }
        return opaque;
    };
    if corners.len() < 3 {
        diagnostics.push(notice("epjson.fenestration.degenerate", KIND, name, "skipped, it has fewer than three corners", "übersprungen, es hat weniger als drei Ecken"));
        return true;
    }
    let (sill_height_m, height_m, area_m2) = extent_on_host(host, corners);
    let id = EntityId(DOOR_BASE + model.doors.len() as u32);
    model.doors.push(Door { id, name: name.to_string(), surface_id: host.id, construction_id, area_m2, height_m, sill_height_m, vertices_m: corners.to_vec() });
    true
}
