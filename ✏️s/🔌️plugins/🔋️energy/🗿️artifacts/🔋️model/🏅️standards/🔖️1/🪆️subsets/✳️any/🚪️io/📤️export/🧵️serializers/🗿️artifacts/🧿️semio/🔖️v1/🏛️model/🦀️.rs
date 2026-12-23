//! 🏛️ model -> `s.stdio.semio@v1/model`: metres, `z` up as authored. A zone is a space node plus one `thermalZone` element, a surface and a
//! window are elements whose geometry and boundary live in the `semio.energy` property set; a window fills its host's void.

use super::{class_tag, loss, openings, physics_losses, plain_model};
use crate::model::{OutsideBoundary, SurfaceClass};
use crate::snapshot::EnergyModelSnapshot;
use semio_framework_diagnostic::Diagnostic;
use semio_framework_value::ValueError;
use semio_s_artifact_stdio_semio_model_snapshot::schema::snapshot::{ElementClass, GeometryRef, ModelRelation, Property, PropertySet, PsetValue, RelationKind, SemioModelElement, SemioModelSnapshot, SpatialKind, SpatialNode};

/// 🏷️ The property set that carries energy data on a hub element.
pub const PSET: &str = "semio.energy";

/// 📐️ A ring as `x y z;x y z`.
pub fn ring_text(ring: &[[f64; 3]]) -> String {
    ring.iter().map(|[x, y, z]| format!("{x} {y} {z}")).collect::<Vec<_>>().join(";")
}

fn text(key: &str, value: impl Into<String>) -> Property {
    Property { key: key.into(), value: PsetValue::Text { value: value.into() } }
}

fn number(key: &str, value: f64) -> Property {
    Property { key: key.into(), value: PsetValue::Number { value } }
}

fn flag(key: &str, value: bool) -> Property {
    Property { key: key.into(), value: PsetValue::Boolean { value } }
}

fn node(id: &str, kind: SpatialKind, name: &str, parent: Option<&str>) -> SpatialNode {
    SpatialNode { id: id.into(), kind, name: name.into(), parent_id: parent.map(Into::into), placement: Default::default() }
}

fn element(id: String, class: ElementClass, spatial: String, properties: Vec<Property>) -> SemioModelElement {
    SemioModelElement { id, class, placement: Default::default(), geometry: GeometryRef::None, spatial_id: Some(spatial), psets: vec![PropertySet { name: PSET.into(), properties }] }
}

/// 🏛️ The building model of an energy model.
pub fn model_of(snapshot: &EnergyModelSnapshot) -> Result<(SemioModelSnapshot, Vec<Diagnostic>), ValueError> {
    let model = plain_model(snapshot)?;
    let mut diagnostics = physics_losses(&model);
    let mut hub = SemioModelSnapshot::default();
    hub.spatial.push(node("site", SpatialKind::Site, "", None));
    hub.spatial.push(node("building", SpatialKind::Building, &model.name, Some("site")));
    for zone in &model.zones {
        let space = format!("zone-{}", zone.id.0);
        hub.spatial.push(node(&space, SpatialKind::Space, &zone.name, Some("building")));
        hub.elements.push(element(
            format!("thermal-zone-{}", zone.id.0),
            ElementClass::Other { name: "thermalZone".into() },
            space,
            vec![number("volumeM3", zone.volume_m3), number("multiplier", f64::from(zone.multiplier)), flag("conditioned", zone.conditioned), flag("partOfTotalFloorArea", zone.part_of_total_floor_area)],
        ));
    }
    for space in &model.spaces {
        hub.spatial.push(node(&format!("space-{}", space.id.0), SpatialKind::Space, &space.name, Some(&format!("zone-{}", space.zone_id.0))));
        diagnostics.push(loss("energy.hub.space-area-dropped", format!("the floor area of space {:?} is not carried", space.name)));
    }
    for surface in &model.surfaces {
        let class = match surface.class {
            SurfaceClass::ExteriorWall | SurfaceClass::InteriorWall => ElementClass::Wall,
            SurfaceClass::Roof => ElementClass::Roof,
            SurfaceClass::Floor | SurfaceClass::Ceiling => ElementClass::Slab,
            other => ElementClass::Other { name: class_tag(other).into() },
        };
        let (boundary, neighbour) = match surface.outside_boundary_condition {
            OutsideBoundary::OutdoorAir => ("outdoorAir", None),
            OutsideBoundary::Ground => ("ground", None),
            OutsideBoundary::OtherSideTemperature => ("otherSideTemperature", None),
            OutsideBoundary::Adiabatic => ("adiabatic", None),
            OutsideBoundary::Interzone(id) => ("interzone", Some(id.0)),
        };
        let mut properties = vec![
            text("name", surface.name.clone()),
            text("class", class_tag(surface.class)),
            text("vertices", ring_text(&surface.vertices_m)),
            text("boundary", boundary),
            flag("sunExposed", surface.sun_exposed),
            flag("windExposed", surface.wind_exposed),
            number("multiplier", f64::from(surface.multiplier)),
        ];
        if let Some(id) = neighbour {
            properties.push(number("boundarySurface", f64::from(id)));
        }
        let space = format!("zone-{}", surface.zone_id.0);
        hub.elements.push(element(format!("surface-{}", surface.id.0), class, space.clone(), properties));
        for opening in openings(&model, surface, &mut diagnostics) {
            let window = opening.window;
            let id = format!("window-{}", window.id.0);
            hub.elements.push(element(
                id.clone(),
                ElementClass::Window,
                space.clone(),
                vec![
                    text("name", window.name.clone()),
                    text("vertices", ring_text(&opening.ring)),
                    number("areaM2", window.area_m2),
                    number("uValueWM2K", window.u_value_w_m2k),
                    number("shgc", window.shgc),
                    number("vlt", window.vlt),
                ],
            ));
            hub.relations.push(ModelRelation { id: format!("fills-{}", window.id.0), kind: RelationKind::FillsVoid, from: id, to: format!("surface-{}", surface.id.0) });
        }
    }
    if model.fenestrations.iter().any(|window| [window.frame_conductance_w_k, window.divider_conductance_w_k, window.overhang_depth_m, window.fin_depth_m].iter().any(|value| *value != 0.0) || window.glazing_construction_id.is_some()) {
        diagnostics.push(loss("energy.hub.window-optics-dropped", "frame, divider, shading fin and glazing stack data of windows are not carried"));
    }
    diagnostics.push(loss("energy.hub.geometry-as-properties", "surface geometry is carried as properties, not as linked brep or mesh geometry"));
    Ok((hub, diagnostics))
}
