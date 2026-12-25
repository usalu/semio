//! 🚪️ gbXML `Opening` as a window or a door: an opaque door keeps its own construction, a door with a window type is read as a window.

use super::*;
use crate::model::Door;

/// 🔢️ First [`EntityId`] of the imported doors.
const DOOR_BASE: u32 = 500_000;

/// 📐️ The kept ring of an opening with its height, sill and area on its host.
struct Shape {
    ring: Vec<Point>,
    height_m: f64,
    sill_m: f64,
    area_m2: f64,
}

/// 🪟️ One opening of the host surface `surface_id`; between two spaces it is read once, on the first side.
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
    let Some(shape) = shape_of(element, host, &wanted, context, length) else { return };
    if door && window_type.is_none() {
        if element.child("SolarHeatGainCoeff").is_some() || element.child("Transmittance").is_some() {
            context.notice("gbxml.door.optics-dropped", "Opening", &wanted, "a door without a window type is opaque; its solar and visible values are not carried over", "eine Tür ohne Fenstertyp ist undurchsichtig; ihre Solar- und Lichtwerte werden nicht übernommen");
        }
        let Some(host_construction) = model.surfaces.iter().find(|surface| surface.id == surface_id).map(|surface| surface.construction_id) else { return };
        let construction_id = assemblies.door_construction(context, model, element, &wanted, host_construction);
        let id = EntityId(DOOR_BASE + model.doors.len() as u32);
        let name = context.names.unique("Opening", &wanted);
        model.doors.push(Door { id, name, surface_id, construction_id, area_m2: shape.area_m2, height_m: shape.height_m, sill_height_m: shape.sill_m, vertices_m: shape.ring });
        return;
    }
    if door {
        context.notice("gbxml.door.read-as-window", "Opening", &wanted, "a door with a window type is read as a window; the window type states no glass layers", "eine Tür mit Fenstertyp wird als Fenster gelesen; der Fenstertyp nennt keine Glasschichten");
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
        area_m2: shape.area_m2,
        height_m: shape.height_m,
        sill_height_m: shape.sill_m,
        frame_conductance_w_k: 0.0,
        divider_conductance_w_k: 0.0,
        overhang_depth_m: 0.0,
        overhang_offset_m: 0.0,
        fin_depth_m: 0.0,
        fin_offset_m: 0.0,
        glazing_construction_id: None,
        vertices_m: shape.ring,
    });
}

/// 📐️ The ring wound like its host, replaced by a rectangle of the same height and area above four corners.
fn shape_of(element: &Element, host: &RawSurface, wanted: &str, context: &mut Context, length: f64) -> Option<Shape> {
    let mut ring = ring_of(element, length);
    if ring.len() < 3 || area(&ring) < 1e-6 {
        context.notice("gbxml.opening.no-geometry", "Opening", wanted, "skipped, it has no planar polygon with an area", "übersprungen, es hat kein ebenes Vieleck mit Fläche");
        return None;
    }
    let host_normal = newell(&host.ring);
    if dot(newell(&ring), host_normal) < 0.0 {
        ring.reverse();
    }
    let magnitude = dot(host_normal, host_normal).sqrt();
    let (side, up) = surface_basis([host_normal[0] / magnitude, host_normal[1] / magnitude, host_normal[2] / magnitude]);
    let extent = |points: &[Point], axis: Point| points.iter().map(|point| dot(*point, axis)).fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| (low.min(value), high.max(value)));
    let (bottom, top) = extent(&ring, up);
    let area_m2 = area(&ring);
    if ring.len() > 4 {
        let (left, right) = extent(&ring, side);
        let width = area_m2 / (top - bottom).max(1e-6);
        let anchor = ring[0];
        let at = |across: f64, along: f64| {
            let (a, b) = (across - dot(anchor, side), along - dot(anchor, up));
            [anchor[0] + side[0] * a + up[0] * b, anchor[1] + side[1] * a + up[1] * b, anchor[2] + side[2] * a + up[2] * b]
        };
        let middle = (left + right) / 2.0;
        let mut rectangle = vec![at(middle - width / 2.0, bottom), at(middle + width / 2.0, bottom), at(middle + width / 2.0, top), at(middle - width / 2.0, top)];
        if dot(newell(&rectangle), host_normal) < 0.0 {
            rectangle.reverse();
        }
        context.notice("gbxml.opening.rectangle", "Opening", wanted, format!("its {} corners are replaced by a rectangle of the same height and area", ring.len()), format!("seine {} Ecken werden durch ein Rechteck gleicher Höhe und Fläche ersetzt", ring.len()));
        ring = rectangle;
    }
    let (base, _) = extent(&host.ring, up);
    Some(Shape { ring, height_m: top - bottom, sill_m: (bottom - base).max(0.0), area_m2 })
}
