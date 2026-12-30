//! 🧱️ Products: every catalogue product as the body its sheet describes (radiator panel, valve body, pump cylinder, generator cabinet) at the size of its parametric geometry, and every parametric geometry as a ghost body with its labelled connection points.

use super::kit::*;
use super::layout::{Layout, Pose, MOST_DRAWN};
use super::scene::*;
use super::checks::names::{connection_medium_name, fuel_type_name, pressure_class_name};
use super::{handles, model, SceneInput};

const LABEL_LIFT: f64 = 0.15;
const GHOST_OPACITY: f64 = 0.35;
const PORT_LABEL_LIFT: f64 = 0.05;
/// 📏️ The most connections the scene labels on one geometry, a bound of this program; the detail text of the geometry says when connections are left out.
pub(crate) const MOST_PORTS: usize = 50;

fn frame_at(origin: Vec3) -> Frame {
    Frame { origin, x: Vec3::X, y: Vec3::Y, z: Vec3::Z }
}

/// 🎨️ The material role of a product: its sheet decides the colour family.
pub fn role_of(product: &model::CatalogueProduct) -> MaterialRole {
    match &product.configuration.attributes {
        model::SheetAttributes::ValveHeating(_) | model::SheetAttributes::PumpHeating(_) => MaterialRole::Steel,
        model::SheetAttributes::HeatGenerator(_) => MaterialRole::Masonry,
        model::SheetAttributes::Radiator(_) | model::SheetAttributes::Generic(_) => MaterialRole::Neutral,
    }
}

fn name_of(product: &model::CatalogueProduct) -> LocalizedCopy {
    let en = model::text_in(&product.title, "en");
    let de = model::text_in(&product.title, "de");
    let article = &product.identity.article_number;
    loc(&format!("{} ({article})", if en.is_empty() { product.id.as_str() } else { en.as_str() }), &format!("{} ({article})", if de.is_empty() { product.id.as_str() } else { de.as_str() }))
}

/// 📝️ The one-line technical summary of a product, with the sheet figures that matter for its trade.
pub fn detail_of(product: &model::CatalogueProduct) -> LocalizedCopy {
    let sheet = product.sheet.0;
    match &product.configuration.attributes {
        model::SheetAttributes::ValveHeating(a) => {
            let class = pressure_class_name(&a.pressure_class);
            loc(&format!("Sheet {sheet}: control valve DN {}, kvs {:.2} m³/h, {}", a.dn, a.kvs_m3_h(), class.en), &format!("Blatt {sheet}: Stellventil DN {}, kvs {} m³/h, {}", a.dn, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", a.kvs_m3_h())), class.de))
        }
        model::SheetAttributes::Radiator(a) => loc(&format!("Sheet {sheet}: radiator {:.0} W at 75/65/20 °C, exponent n = {:.2}", a.standard_output_w, a.heat_exponent_n), &format!("Blatt {sheet}: Heizkörper {:.0} W bei 75/65/20 °C, Exponent n = {}", a.standard_output_w, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", a.heat_exponent_n)))),
        model::SheetAttributes::PumpHeating(a) => loc(&format!("Sheet {sheet}: pump DN {}, {:.2} m³/h at {:.1} m head, {:.0} W motor", a.dn_discharge, a.nominal_flow_m3_s * 3600.0, a.nominal_head_m, a.motor_power_w), &format!("Blatt {sheet}: Pumpe DN {}, {} m³/h bei {} m Förderhöhe, {:.0} W Motor", a.dn_discharge, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", a.nominal_flow_m3_s * 3600.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", a.nominal_head_m)), a.motor_power_w)),
        model::SheetAttributes::HeatGenerator(a) => {
            let fuel = fuel_type_name(&a.fuel_type);
            loc(&format!("Sheet {sheet}: heat generator {:.1} kW, {}, flow up to {:.0} °C", a.nominal_heat_output_w / 1000.0, fuel.en, a.flow_temp_max_c), &format!("Blatt {sheet}: Wärmeerzeuger {} kW, {}, Vorlauf bis {:.0} °C", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", a.nominal_heat_output_w / 1000.0)), fuel.de, a.flow_temp_max_c))
        }
        model::SheetAttributes::Generic(_) => loc(&format!("Sheet {sheet}: catalogue product"), &format!("Blatt {sheet}: Katalogprodukt")),
    }
}

fn product(input: &SceneInput, layout: &Layout, out: &mut Out, product: &model::CatalogueProduct, path: String, binding: Option<UtilisationBinding>) {
    let Some(Pose { min, size }) = layout.pose(&product.id).cloned() else { return };
    let pose = Pose { min, size };
    let centre = pose.base_centre();
    let name = name_of(product);
    let frame = frame_at(centre.clone());
    let shape = match &product.configuration.attributes {
        model::SheetAttributes::PumpHeating(_) => SolidShape::Cylinder { frame, radius: pose.size.x.min(pose.size.y) / 2.0, height: pose.size.z },
        _ => SolidShape::Box { frame, size: pose.size.clone() },
    };
    let top = v3(centre.x, centre.y, pose.size.z);
    out.push(
        Spec {
            kind: EntityKind::Solid,
            id: product.id.clone(),
            path: path.clone(),
            geometry: Geometry::Solid(SolidGeometry { shape }),
            role: role_of(product),
            binding: binding.clone(),
            name: name.clone(),
            detail: detail_of(product),
            layer: LAYER_PRODUCTS,
            handles: handles::ids(input.document, layout, &product.id, &path),
            opacity: 1.0,
        },
        &[pose.min.clone(), v3(pose.min.x + pose.size.x, pose.min.y + pose.size.y, pose.size.z)],
    );
    let entity = EntityRef::new(EntityKind::Solid, product.id.clone(), path);
    let label_at = along(&top, &Vec3::Z, LABEL_LIFT);
    out.annotate(Annotation::Label { id: format!("{}:label", product.id), anchor: label_at.clone(), text: name, tone: tone_of(&binding) }, &label_at);
    let from = pose.min.clone();
    let to = v3(pose.min.x + pose.size.x, pose.min.y, 0.0);
    out.annotate(Annotation::Dimension { id: format!("{}:width", product.id), from: from.clone(), to, offset: v3(0.0, -LABEL_LIFT, 0.0), value: Quantity::new(QuantityKind::Length, pose.size.x), binding: None }, &from);
    if let Some(clause) = binding.as_ref().and_then(|b| clause_of(input.report, &b.check_id)) {
        out.annotate(Annotation::Clause { id: format!("{}:clause", product.id), anchor: entity, clause }, &label_at);
    }
}

fn geometry(input: &SceneInput, layout: &Layout, out: &mut Out, key: &str, row: &model::ParametricGeometry, binding: Option<UtilisationBinding>) {
    let Some(pose) = layout.pose(key).cloned() else { return };
    let name = loc(&format!("Geometry {key}"), &format!("Geometrie {key}"));
    let centre = pose.base_centre();
    let scale = row.parameters.get("scale").copied().unwrap_or(1.0);
    let ports = row.connections.len();
    let (shown_en, shown_de) = if ports > MOST_PORTS { (format!("{ports} connections (first {MOST_PORTS} labelled)"), format!("{ports} Anschlüsse (erste {MOST_PORTS} beschriftet)")) } else if ports == 1 { ("1 connection".to_owned(), "1 Anschluss".to_owned()) } else { (format!("{ports} connections"), format!("{ports} Anschlüsse")) };
    out.push(
        Spec {
            kind: EntityKind::Solid,
            id: key.to_owned(),
            path: super::kit::geometry_path(key),
            geometry: Geometry::Solid(SolidGeometry { shape: SolidShape::Box { frame: frame_at(centre.clone()), size: pose.size.clone() } }),
            role: MaterialRole::Glass,
            binding: binding.clone(),
            name: name.clone(),
            detail: loc(&format!("{:.3} × {:.3} × {:.3} m, {shown_en}, scale {scale}", pose.size.x, pose.size.y, pose.size.z), &format!("{} × {} × {} m, {shown_de}, Maßstab {}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", pose.size.x)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", pose.size.y)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", pose.size.z)), semio_s_plugin_norm_compliance::german_number(scale))),
            layer: LAYER_GEOMETRY,
            handles: handles::ids(input.document, layout, key, &super::kit::geometry_path(key)),
            opacity: GHOST_OPACITY,
        },
        &[pose.min.clone(), v3(pose.min.x + pose.size.x, pose.min.y + pose.size.y, pose.size.z)],
    );
    let top = v3(centre.x, centre.y, pose.size.z);
    let label_at = along(&top, &Vec3::Z, LABEL_LIFT);
    out.annotate(Annotation::Label { id: format!("{key}:label"), anchor: label_at.clone(), text: name, tone: tone_of(&binding) }, &label_at);
    for connection in row.connections.iter().take(MOST_PORTS) {
        let at = v3(pose.min.x + (connection.position[0] - row.bbox.min_x) * scale, pose.min.y + (connection.position[1] - row.bbox.min_y) * scale, pose.min.z + (connection.position[2] - row.bbox.min_z) * scale + PORT_LABEL_LIFT);
        let diameter = connection.diameter_mm.map_or_else(String::new, |d| format!(" DN {d:.0}"));
        let medium = connection_medium_name(&connection.medium);
        out.annotate(Annotation::Label { id: format!("{key}:port:{}", connection.id), anchor: at.clone(), text: loc(&format!("{} {}{diameter}", connection.id, medium.en), &format!("{} {}{diameter}", connection.id, medium.de)), tone: Tone::Neutral }, &at);
    }
}

pub(crate) fn project(input: &SceneInput, layout: &Layout, out: &mut Out) {
    let d = input.document;
    let whole = out.is_whole().then(|| (bindings(d, input.report), d.catalog.product_paths()));
    let found = |id: &str| whole.as_ref().map_or_else(|| binding(d, input.report, &[id]), |(all, _)| all.get(id).cloned());
    for (index, row) in d.catalog.products.iter().enumerate().take(MOST_DRAWN) {
        if out.wants(&row.id) {
            let path = whole.as_ref().map_or_else(|| d.catalog.product_path(row), |(_, paths)| paths[index].clone());
            product(input, layout, out, row, path, found(&row.id));
        }
    }
    for (key, row) in d.geometry.iter().take(MOST_DRAWN) {
        if out.wants(key) {
            geometry(input, layout, out, key, row, found(key));
        }
    }
}
