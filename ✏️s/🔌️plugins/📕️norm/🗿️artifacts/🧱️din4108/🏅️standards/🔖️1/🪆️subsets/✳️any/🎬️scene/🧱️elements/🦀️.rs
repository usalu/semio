//! 🧱️ Elements: every envelope element as an upright layer section (a wall assembly whose layers carry their real thicknesses, interior first), every thermal zone as a floor plate and every thermal bridge as a line, with their labels, dimensions and clauses.

use super::kit::*;
use super::norm::design_case::InputChoice;
use super::layout::{Layout, Pose};
use super::scene::*;
use super::{checks, handles, model, SceneInput};

/// 🖼️ The layers up to which an element is drawn layer by layer: more would leave no readable hatch and no bound on the drawing.
pub const DRAWN_LAYERS: usize = 16;
const PANEL_HEIGHT_RATIO: f64 = 1.0;
const MIN_LAYER: f64 = 1e-3;
const PLATE_THICKNESS: f64 = 0.15;
const BRIDGE_SECTION: f64 = 0.12;
const LABEL_LIFT: f64 = 0.4;
const NO_LAYER_THICKNESS: f64 = 0.02;

/// 🎨️ The material role of a layer: its catalogue id and conductivity decide the colour family.
pub fn role_of(layer: &model::LayerDocument) -> MaterialRole {
    let id = layer.material_id.as_str();
    if id.contains("wood") || id.contains("timber") || id.contains("osb") {
        MaterialRole::Timber
    } else if id.contains("concrete") || id.contains("screed") {
        MaterialRole::Concrete
    } else if id.contains("brick") || id.contains("plaster") || id.contains("render") || id.contains("masonry") || id.contains("gypsum") {
        MaterialRole::Masonry
    } else if id.contains("glass") {
        MaterialRole::Glass
    } else if id.contains("steel") || id.contains("metal") {
        MaterialRole::Steel
    } else {
        MaterialRole::Neutral
    }
}

fn named(choices: &[InputChoice], value: &str) -> LocalizedCopy {
    let name = checks::choices::label(choices, value);
    loc(&name.en, &name.de)
}

/// 🏷️ The name of a catalogue material in both languages, its id when the catalogue does not know it.
pub fn material_name(id: &str) -> LocalizedCopy {
    named(checks::choices::MATERIAL, id)
}

pub(crate) fn layer_thickness(layer: &model::LayerDocument) -> f64 {
    layer.thickness_m.max(MIN_LAYER)
}

/// ✂️ The number of layers of an element that are drawn on their own; the remaining ones share one block.
pub(crate) fn drawn_layers(element: &model::EnvelopeElement) -> usize {
    if element.layers.len() > DRAWN_LAYERS { DRAWN_LAYERS - 1 } else { element.layers.len() }
}

/// 🌡️ The U-value of an element with its corrections ΔU_g, ΔU_f and ΔU_r in W/(m²·K), `None` for an element without layers or beyond the range of the model.
pub fn u_value_of(element: &model::EnvelopeElement) -> Option<f64> {
    (!element.layers.is_empty() && checks::section_combinations(&element.layers).is_some()).then(|| {
        let (r_si, r_se) = checks::surface_resistances_inclined(&element.kind, &element.adjacent, element.inclination_deg);
        checks::u_value(checks::total_resistance(&element.layers, r_si, r_se)) + element.delta_u_g + element.delta_u_f + element.delta_u_r
    })
}

fn wall_layers(element: &model::EnvelopeElement) -> Vec<WallLayer> {
    if element.layers.is_empty() {
        return vec![WallLayer { thickness: NO_LAYER_THICKNESS, role: MaterialRole::Neutral, label: loc("No layers", "Keine Schichten") }];
    }
    let (own, further) = element.layers.split_at(drawn_layers(element));
    let block = (!further.is_empty()).then(|| WallLayer { thickness: further.iter().map(layer_thickness).sum(), role: MaterialRole::Neutral, label: loc(&format!("{} further layers", further.len()), &format!("{} weitere Schichten", further.len())) });
    own.iter().map(|layer| WallLayer { thickness: layer_thickness(layer), role: role_of(layer), label: material_name(&layer.material_id) }).chain(block).collect()
}

fn counted(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

fn element(input: &SceneInput, layout: &Layout, bindings: &CheckBindings<'_>, out: &mut Out, element: &model::EnvelopeElement) {
    let Some(Pose { frame, length }) = layout.pose(&element.id).cloned() else { return };
    let height = length * PANEL_HEIGHT_RATIO;
    let layers = wall_layers(element);
    let drawn: f64 = layers.iter().map(|l| l.thickness).sum();
    let total: f64 = element.layers.iter().map(|layer| layer.thickness_m).sum();
    let count = element.layers.len();
    let end = along(&frame.origin, &frame.x, length);
    let binding = bindings.binding(&element.id);
    let u = u_value_of(element).map_or_else(|| ("n/a".to_owned(), "k. A.".to_owned()), |u| (format!("{u:.3}"), semio_s_plugin_norm_compliance::german_number(format_args!("{u:.3}"))));
    let kind = named(checks::choices::KIND, &element.kind);
    let name = loc(&format!("{} ({})", element.id, kind.en), &format!("{} ({})", element.id, kind.de));
    out.push(
        Spec {
            kind: EntityKind::Solid,
            id: element.id.clone(),
            collection: "elements",
            geometry: Geometry::Solid(SolidGeometry { shape: SolidShape::WallAssembly { path: Polyline3 { points: vec![frame.origin.clone(), end.clone()] }, height, layers, openings: Vec::new() } }),
            role: MaterialRole::Masonry,
            binding: binding.clone(),
            name: name.clone(),
            detail: loc(&format!("{}, {:.0} mm thick, U = {} W/(m²·K), area {:.1} m²", counted(count, "layer", "layers"), total * 1e3, u.0, element.area_m2), &format!("{}, {:.0} mm dick, U = {} W/(m²·K), Fläche {} m²", counted(count, "Schicht", "Schichten"), total * 1e3, u.1, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", element.area_m2)))),
            layer: LAYER_ELEMENTS,
            handles: handles::ids(input.document, layout, &element.id),
        },
        &[frame.origin.clone(), end, along(&along(&frame.origin, &frame.x, length), &frame.z, height)],
    );
    let entity = entity_ref(EntityKind::Solid, &element.id, "elements");
    let label_at = along(&along(&frame.origin, &frame.x, length / 2.0), &frame.z, height + LABEL_LIFT);
    out.annotate(Annotation::Label { id: format!("{}:label", element.id), anchor: label_at.clone(), text: name, tone: tone_of(&binding) }, &label_at);
    let from = along(&frame.origin, &frame.z, -LABEL_LIFT);
    out.annotate(Annotation::Dimension { id: format!("{}:thickness", element.id), from: from.clone(), to: along(&from, &frame.y, drawn), offset: Vec3::ZERO, value: Quantity::new(QuantityKind::Length, total), binding: None }, &from);
    if let Some(clause) = binding.as_ref().and_then(|b| bindings.clause(&b.check_id)) {
        out.annotate(Annotation::Clause { id: format!("{}:clause", element.id), anchor: entity, clause }, &label_at);
    }
}

fn zone(input: &SceneInput, layout: &Layout, bindings: &CheckBindings<'_>, out: &mut Out, zone: &model::ThermalZone) {
    let Some(Pose { frame, length }) = layout.pose(&zone.id).cloned() else { return };
    let binding = bindings.binding(&zone.id);
    let name = loc(&format!("Zone {}", zone.id), &format!("Zone {}", zone.id));
    let windows: f64 = zone.windows.iter().map(|w| w.area_m2).sum();
    let construction = named(checks::choices::HEAVINESS, &zone.heaviness);
    out.push(
        Spec {
            kind: EntityKind::Solid,
            id: zone.id.clone(),
            collection: "zones",
            geometry: Geometry::Solid(SolidGeometry { shape: projection_kit::vectors::solid::box_from_corner(&frame, v3(length, length, PLATE_THICKNESS)) }),
            role: MaterialRole::Concrete,
            binding: binding.clone(),
            name: name.clone(),
            detail: loc(&format!("floor area {:.1} m², {} of {windows:.1} m², {}", zone.floor_area_m2, counted(zone.windows.len(), "window", "windows"), construction.en), &format!("Grundfläche {} m², {} Fenster mit {} m², {}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", zone.floor_area_m2)), zone.windows.len(), semio_s_plugin_norm_compliance::german_number(format_args!("{windows:.1}")), construction.de)),
            layer: LAYER_ZONES,
            handles: handles::ids(input.document, layout, &zone.id),
        },
        &[frame.origin.clone(), along(&along(&frame.origin, &frame.x, length), &frame.y, length)],
    );
    let at = along(&along(&frame.origin, &frame.x, length / 2.0), &frame.z, PLATE_THICKNESS + LABEL_LIFT);
    out.annotate(Annotation::Label { id: format!("{}:label", zone.id), anchor: at.clone(), text: name, tone: tone_of(&binding) }, &at);
}

fn bridge(input: &SceneInput, layout: &Layout, bindings: &CheckBindings<'_>, out: &mut Out, bridge: &model::ThermalBridge) {
    let Some(Pose { frame, length }) = layout.pose(&bridge.id).cloned() else { return };
    let binding = bindings.binding(&bridge.id);
    let end = along(&frame.origin, &frame.x, length);
    let category = named(checks::choices::BB2, &bridge.bb2_type);
    let scale = if length == bridge.length_m { loc("", "") } else { loc(&format!(" (drawn {length:.0} m long)"), &format!(" (mit {length:.0} m gezeichnet)")) };
    let name = loc(&format!("Bridge {} ({})", bridge.id, category.en), &format!("Wärmebrücke {} ({})", bridge.id, category.de));
    out.push(
        Spec {
            kind: EntityKind::Member,
            id: bridge.id.clone(),
            collection: "thermalBridges",
            geometry: Geometry::Member(MemberGeometry {
                axis: polyline(&[frame.origin.clone(), end.clone()]),
                frame: frame.clone(),
                section: SectionShape::parametric(ProfileKind::Rect, &[("h", BRIDGE_SECTION), ("b", BRIDGE_SECTION)]),
                section_taper: None,
                start_offset: Vec2::ZERO,
                end_offset: Vec2::ZERO,
                start_release: EndRelease::Rigid,
                end_release: EndRelease::Rigid,
                stations: Vec::new(),
            }),
            role: MaterialRole::Steel,
            binding: binding.clone(),
            name: name.clone(),
            detail: loc(&format!("ψ = {:.3} W/(m·K), length {:.1} m{}", bridge.psi, bridge.length_m, scale.en), &format!("ψ = {} W/(m·K), Länge {} m{}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", bridge.psi)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", bridge.length_m)), scale.de)),
            layer: LAYER_BRIDGES,
            handles: handles::ids(input.document, layout, &bridge.id),
        },
        &[frame.origin.clone(), end],
    );
    let at = along(&along(&frame.origin, &frame.x, length / 2.0), &frame.z, LABEL_LIFT);
    out.annotate(Annotation::Label { id: format!("{}:label", bridge.id), anchor: at.clone(), text: name, tone: tone_of(&binding) }, &at);
}

pub(crate) fn project(input: &SceneInput, layout: &Layout, out: &mut Out) {
    let d = input.document;
    let bindings = CheckBindings::new(d, input.report);
    for row in &d.elements {
        if out.wants(&row.id) {
            element(input, layout, &bindings, out, row);
        }
    }
    for row in &d.zones {
        if out.wants(&row.id) {
            zone(input, layout, &bindings, out, row);
        }
    }
    for row in &d.thermal_bridges {
        if out.wants(&row.id) {
            bridge(input, layout, &bindings, out, row);
        }
    }
}
