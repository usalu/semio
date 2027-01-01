//! 🚪️ gbXML openings as windows or opaque doors.

use super::*;
use crate::model::Door;

pub(super) fn decode_opening(element: &Element, host: &RawSurface, surface_id: EntityId, assemblies: &mut Assemblies, context: &mut Context, model: &mut Model, length: f64) {
    let (_, wanted) = element.identity();
    context.audit(element, "Opening", &wanted, &["Name", "Description", "RectangularGeometry", "PlanarGeometry", "U-value", "SolarHeatGainCoeff", "Transmittance", "CADObjectId"]);
    let kind = element.attr("openingType").unwrap_or("FixedWindow");
    let window_type = element.attr("windowTypeIdRef").and_then(|id| assemblies.window_types.get(id).copied());
    let door = matches!(kind, "SlidingDoor" | "NonSlidingDoor");
    if !door && !matches!(kind, "FixedWindow" | "OperableWindow" | "FixedSkylight" | "OperableSkylight") {
        context.notice("gbxml.opening.skipped", "Opening", &wanted, format!("skipped, an opening of type \"{kind}\" has no counterpart; the surface stays closed"), format!("übersprungen, für eine Öffnung vom Typ \"{kind}\" gibt es keine Entsprechung; die Fläche bleibt geschlossen"));
        return;
    }
    let mut ring = ring_of(element, length);
    let surface_area = area(&ring);
    if ring.len() < 3 || !surface_area.is_finite() || surface_area < 1e-6 {
        context.notice("gbxml.opening.no-geometry", "Opening", &wanted, "skipped, it has no planar polygon with an area", "übersprungen, es hat kein ebenes Vieleck mit Fläche");
        return;
    }
    if door && window_type.is_some() {
        context.notice("gbxml.opening.door-as-window", "Opening", &wanted, "imported as a window using the stated glazing; the door type is not preserved", "als Fenster mit der angegebenen Verglasung importiert; der Türtyp bleibt nicht erhalten");
    }
    let host_normal = newell(&host.ring);
    if dot(newell(&ring), host_normal) < 0.0 {
        ring.reverse();
    }
    let length = host_normal[0].hypot(host_normal[1]).hypot(host_normal[2]);
    let (_, up) = surface_basis(host_normal.map(|component| component / length));
    let origin = host.ring[0];
    let extent = |points: &[Point], axis: Point| points.iter().map(|point| dot(shell::sub(*point, origin), axis)).fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| (low.min(value), high.max(value)));
    let (bottom, top) = extent(&ring, up);
    let (base, _) = extent(&host.ring, up);
    if door && window_type.is_none() {
        if element.child("SolarHeatGainCoeff").is_some() || element.child("Transmittance").is_some() {
            context.notice("gbxml.door.optics-dropped", "Opening", &wanted, "a door without a window type is opaque; its solar and visible values are not carried over", "eine Tür ohne Fenstertyp ist undurchsichtig; ihre Solar- und Lichtwerte werden nicht übernommen");
        }
        let Some(host_construction) = model.surfaces.iter().find(|surface| surface.id == surface_id).map(|surface| surface.construction_id) else { return };
        let construction_id = assemblies.door_construction(context, model, element, &wanted, host_construction);
        let id = EntityId(500_000 + model.doors.len() as u32);
        let name = context.names.unique("Opening", &wanted);
        model.doors.push(Door { id, name, surface_id, construction_id, area_m2: surface_area, height_m: top - bottom, sill_height_m: (bottom - base).max(0.0), vertices_m: ring });
        return;
    }
    let glazing = window_type.unwrap_or_else(|| match element.attr("constructionIdRef").and_then(|id| assemblies.construction_u.get(id)) {
        Some(u_value) if element.child("U-value").is_none() => {
            context.notice("gbxml.window.optics-assumed", "Opening", &wanted, "takes the U-value of its construction; solar heat gain coefficient and visible transmittance 0.6 are assumed", "übernimmt den U-Wert seines Aufbaus; g-Wert und Lichtdurchlass 0,6 werden angenommen");
            Glazing { u_value_w_m2k: *u_value, ..ASSUMED_GLAZING }
        }
        _ => context.glazing(element, "Opening", &wanted),
    });
    let id = EntityId(FENESTRATION_BASE + model.fenestrations.len() as u32);
    let name = context.names.unique("Opening", &wanted);
    model.fenestrations.push(Fenestration {
        id,
        name,
        surface_id,
        u_value_w_m2k: glazing.u_value_w_m2k,
        shgc: glazing.shgc,
        vlt: glazing.vlt,
        area_m2: surface_area,
        height_m: top - bottom,
        sill_height_m: (bottom - base).max(0.0),
        frame_conductance_w_k: 0.0,
        divider_conductance_w_k: 0.0,
        overhang_depth_m: 0.0,
        overhang_offset_m: 0.0,
        fin_depth_m: 0.0,
        fin_offset_m: 0.0,
        glazing_construction_id: None,
        vertices_m: ring,
    });
}

