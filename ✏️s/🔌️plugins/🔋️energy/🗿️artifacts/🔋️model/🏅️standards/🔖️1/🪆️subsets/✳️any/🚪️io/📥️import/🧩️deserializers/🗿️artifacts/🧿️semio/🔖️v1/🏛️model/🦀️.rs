//! 🏛️ `s.stdio.semio@v1/model` -> model: top level spaces become zones, elements with a `semio.energy` outline become surfaces and windows.

use super::{area, gaps, surface, window, zone, EntityIds};
use crate::export::semio::{building::PSET, class_of_tag, loss, newell};
use crate::model::{EntityId, Model, OutsideBoundary, Space, SurfaceClass};
use crate::snapshot::EnergyModelSnapshot;
use semio_framework_diagnostic::Diagnostic;
use semio_framework_value::ValueError;
use semio_s_artifact_stdio_semio_model_snapshot::schema::snapshot::{ElementClass, PsetValue, RelationKind, SemioModelElement, SemioModelSnapshot, SpatialKind};
use std::collections::BTreeMap;

fn value<'a>(element: &'a SemioModelElement, key: &str) -> Option<&'a PsetValue> {
    element.psets.iter().filter(|set| set.name == PSET).flat_map(|set| &set.properties).find(|property| property.key == key).map(|property| &property.value)
}

fn text<'a>(element: &'a SemioModelElement, key: &str) -> Option<&'a str> {
    match value(element, key)? {
        PsetValue::Text { value } => Some(value),
        _ => None,
    }
}

fn number(element: &SemioModelElement, key: &str) -> Option<f64> {
    match value(element, key)? {
        PsetValue::Number { value } => Some(*value),
        _ => None,
    }
}

fn flag(element: &SemioModelElement, key: &str) -> Option<bool> {
    match value(element, key)? {
        PsetValue::Boolean { value } => Some(*value),
        _ => None,
    }
}

/// 📐️ The ring written as `x y z;x y z`, or none when it is not at least three finite points.
pub fn parse_ring(text: &str) -> Option<Vec<[f64; 3]>> {
    let ring = text
        .split(';')
        .map(|point| {
            let values: Vec<f64> = point.split(' ').map(|part| part.parse::<f64>().ok().filter(|value| value.is_finite())).collect::<Option<_>>()?;
            <[f64; 3]>::try_from(values).ok()
        })
        .collect::<Option<Vec<_>>>()?;
    (ring.len() >= 3).then_some(ring)
}

fn trailing(id: &str) -> Option<u32> {
    id.rsplit_once('-')?.1.parse().ok()
}

fn class_from(element: &SemioModelElement, ring: &[[f64; 3]], diagnostics: &mut Vec<Diagnostic>) -> SurfaceClass {
    if let Some(class) = text(element, "class").and_then(class_of_tag) {
        return class;
    }
    diagnostics.push(loss("energy.import.class-derived", format!("element {:?} states no energy class; it is read from the element class and tilt", element.id)));
    match element.class {
        ElementClass::Wall => SurfaceClass::ExteriorWall,
        ElementClass::Roof => SurfaceClass::Roof,
        ElementClass::Slab => SurfaceClass::Floor,
        _ => super::mesh::class_by_tilt(newell(ring)),
    }
}

/// 🏛️ The energy model a building model states.
pub fn energy_of(hub: &SemioModelSnapshot) -> Result<(EnergyModelSnapshot, Vec<Diagnostic>), ValueError> {
    let mut model = Model::default();
    let mut diagnostics = Vec::new();
    model.name = hub.spatial.iter().find(|node| node.kind == SpatialKind::Building).map(|node| node.name.clone()).unwrap_or_default();
    let is_space = |id: &str| hub.spatial.iter().any(|node| node.id == id && node.kind == SpatialKind::Space);
    let (mut zone_ids, mut surface_ids, mut window_ids, mut space_ids) = (EntityIds::default(), EntityIds::default(), EntityIds::default(), EntityIds::default());
    let mut zones: BTreeMap<&str, EntityId> = BTreeMap::new();
    for node in hub.spatial.iter().filter(|node| node.kind == SpatialKind::Space && !node.parent_id.as_deref().is_some_and(is_space)) {
        let id = zone_ids.take(trailing(&node.id));
        zones.insert(&node.id, id);
        let mut entry = zone(id, node.name.clone());
        let attributes = hub.elements.iter().find(|element| element.spatial_id.as_deref() == Some(&node.id) && element.class == ElementClass::Other { name: "thermalZone".into() });
        match attributes {
            Some(element) => {
                entry.volume_m3 = number(element, "volumeM3").unwrap_or(0.0);
                entry.multiplier = number(element, "multiplier").map_or(1, |value| value as u32);
                entry.conditioned = flag(element, "conditioned").unwrap_or(false);
                entry.part_of_total_floor_area = flag(element, "partOfTotalFloorArea").unwrap_or(true);
            }
            None => diagnostics.push(loss("energy.import.zone-attributes-missing", format!("zone {:?} states no volume or conditioning", node.name))),
        }
        model.zones.push(entry);
    }
    for node in hub.spatial.iter().filter(|node| node.kind == SpatialKind::Space) {
        if let Some(parent) = node.parent_id.as_deref().and_then(|parent| zones.get(parent)) {
            model.spaces.push(Space { id: space_ids.take(trailing(&node.id)), name: node.name.clone(), zone_id: *parent, floor_area_m2: 0.0 });
            diagnostics.push(loss("energy.import.space-area-missing", format!("space {:?} states no floor area", node.name)));
        }
    }
    let zone_of = |spatial: Option<&str>| {
        let spatial = spatial?;
        zones.get(spatial).or_else(|| hub.spatial.iter().find(|node| node.id == spatial)?.parent_id.as_deref().and_then(|parent| zones.get(parent))).copied()
    };
    let mut hosts: BTreeMap<&str, EntityId> = BTreeMap::new();
    let mut boundaries = Vec::new();
    let mut skipped = 0usize;
    for element in hub.elements.iter().filter(|element| element.class != ElementClass::Window && element.class != ElementClass::Other { name: "thermalZone".into() }) {
        let (Some(ring), Some(zone)) = (text(element, "vertices").and_then(parse_ring), zone_of(element.spatial_id.as_deref())) else {
            skipped += 1;
            continue;
        };
        let class = class_from(element, &ring, &mut diagnostics);
        let id = surface_ids.take(trailing(&element.id));
        hosts.insert(&element.id, id);
        let mut entry = surface(id, text(element, "name").unwrap_or(&element.id).to_string(), zone, class, ring);
        match text(element, "boundary") {
            Some("ground") => entry.outside_boundary_condition = OutsideBoundary::Ground,
            Some("otherSideTemperature") => entry.outside_boundary_condition = OutsideBoundary::OtherSideTemperature,
            Some("adiabatic") => entry.outside_boundary_condition = OutsideBoundary::Adiabatic,
            Some("interzone") => boundaries.push((model.surfaces.len(), number(element, "boundarySurface").map(|value| value as u32))),
            Some("outdoorAir") => {}
            _ => diagnostics.push(loss("energy.import.boundary-missing", format!("surface {:?} states no boundary condition; outdoor air is assumed", element.id))),
        }
        entry.sun_exposed = flag(element, "sunExposed").unwrap_or(false);
        entry.wind_exposed = flag(element, "windExposed").unwrap_or(false);
        entry.multiplier = number(element, "multiplier").map_or(1, |value| value as u32);
        model.surfaces.push(entry);
    }
    for (index, neighbour) in boundaries {
        match neighbour.filter(|id| model.surfaces.iter().any(|surface| surface.id.0 == *id)) {
            Some(id) => model.surfaces[index].outside_boundary_condition = OutsideBoundary::Interzone(EntityId(id)),
            None => diagnostics.push(loss("energy.import.neighbour-missing", "an interzone surface names no existing neighbour; outdoor air is assumed")),
        }
    }
    for element in hub.elements.iter().filter(|element| element.class == ElementClass::Window) {
        let host = hub.relations.iter().find(|relation| relation.kind == RelationKind::FillsVoid && relation.from == element.id).and_then(|relation| hosts.get(relation.to.as_str()));
        let (Some(ring), Some(host)) = (text(element, "vertices").and_then(parse_ring), host) else {
            skipped += 1;
            continue;
        };
        let mut entry = window(window_ids.take(trailing(&element.id)), text(element, "name").unwrap_or(&element.id).to_string(), *host, ring);
        entry.area_m2 = number(element, "areaM2").unwrap_or_else(|| area(&entry.vertices_m));
        match (number(element, "uValueWM2K"), number(element, "shgc"), number(element, "vlt")) {
            (Some(u), Some(shgc), Some(vlt)) => (entry.u_value_w_m2k, entry.shgc, entry.vlt) = (u, shgc, vlt),
            _ => diagnostics.push(loss("energy.import.window-optics-missing", format!("window {:?} states no U value, SHGC or VLT", element.id))),
        }
        model.fenestrations.push(entry);
    }
    if skipped > 0 {
        diagnostics.push(loss("energy.import.elements-skipped", format!("{skipped} elements state no energy outline, zone or host and are not imported")));
    }
    diagnostics.extend(gaps(&model));
    Ok((EnergyModelSnapshot::from_model(&model)?, diagnostics))
}
