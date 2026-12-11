//! 📐️ ISO 16757 product geometry: the geometry object of the selected product (ISO 16757-2) as the model carries it, the detailed and the symbolic elevation with ports and spaces, then in words and rows the representations with extent and volume, the construction tree with its translations and rotations, the placed primitives with their dimensions, the placement in the world, spaces and surfaces, connection points, parameter bindings and the geometry checks as glyph and word; a text alternative states it all and a table twin lists every row. Lengths are metres, angles degrees, volumes cubic metres. The editor adds the primitive dimensions of the body as number inputs.

use super::super::projection;
use super::super::{Context, GEOMETRY};
use semio_plugin::{BuiltNode, UiAssemblyResult};
use semio_s_artifact_norm_iso16757_model::part_2::solid::{self, Shape};
use semio_s_artifact_norm_iso16757_model::part_2::{BooleanOperator, BoundingBox, GeometryNode, GeometryObject, SpaceKind};
use semio_s_artifact_norm_iso16757_scene::diagrams::preview;
use semio_s_artifact_norm_iso16757_scene::Layout;
use semio_s_plugin_norm_app_surface::handcrafted_panels::{info_row, number_input_row, number_text, status_word, Panel};
use semio_s_plugin_norm_app_surface::{chrome, render_diagrams, render_text, DiagramsWindowSpec};
use semio_s_plugin_norm_compliance::CheckStatus;
use semio_s_plugin_norm_structural_scene::projection_kit::placements_of;
use semio_s_plugin_norm_structural_scene::Diagram2d;
use semio_ui_locale::Locale;

const SECTIONS: [(&str, &str, &str, bool); 7] = [
    ("representations", "Representations", "Darstellungen", true),
    ("tree", "Construction tree", "Konstruktionsbaum", false),
    ("primitives", "Placed body primitives", "Platzierte Grundkörper", true),
    ("placement", "Placement", "Platzierung", true),
    ("spaces", "Spaces and surfaces", "Räume und Flächen", false),
    ("ports", "Connection points", "Anschlusspunkte", false),
    ("bindings", "Parameter bindings", "Parameterbindungen", false),
];

/// 🧾️ One line of the geometry of an object: the section it belongs to, its name and its value with unit.
struct Fact {
    section: &'static str,
    label: String,
    value: String,
}

fn fact(section: &'static str, label: impl Into<String>, value: impl Into<String>) -> Fact {
    Fact { section, label: label.into(), value: value.into() }
}

/// 🔭️ The detailed and, where the object has one, the symbolic elevation of the geometry object `id`.
pub fn previews(context: &Context<'_, '_>, id: &str) -> Vec<Diagram2d> {
    [false, true].into_iter().filter_map(|symbolic| preview(context.document, context.report, id, symbolic)).collect()
}

/// 🧭️ A point or vector as `(x; y; z)` in the notation of `locale`.
fn triple(values: [f64; 3], locale: Locale) -> String {
    format!("({})", values.iter().map(|value| number_text(*value, locale)).collect::<Vec<_>>().join("; "))
}

/// 📏️ The dimensions of a primitive by their names.
fn size_text(shape: Shape, locale: Locale) -> String {
    let n = |value: f64| number_text(value, locale);
    match shape {
        Shape::Box([width, height, depth]) => format!("{} {} · {} {} · {} {} m", chrome("width", "Breite", locale), n(width), chrome("height", "Höhe", locale), n(height), chrome("depth", "Tiefe", locale), n(depth)),
        Shape::Cylinder(radius, height) => format!("{} {} · {} {} m", chrome("radius", "Radius", locale), n(radius), chrome("height", "Höhe", locale), n(height)),
        Shape::Sphere(radius) => format!("{} {} m", chrome("radius", "Radius", locale), n(radius)),
    }
}

/// 📦️ A box as its corners and its volume.
fn bounds_text(bounds: BoundingBox, locale: Locale) -> String {
    format!("{} → {} m · {} m³", triple(bounds.min, locale), triple(bounds.max, locale), number_text(bounds.volume_m3(), locale))
}

/// 🏷️ The name of a space classification (ISO 16757-2 §5.3).
fn space_word(kind: SpaceKind, locale: Locale) -> String {
    match kind {
        SpaceKind::Overall => chrome("Overall space", "Gesamtraum", locale),
        SpaceKind::Operation => chrome("Operation space", "Bedienraum", locale),
        SpaceKind::Access => chrome("Access space", "Zugangsraum", locale),
        SpaceKind::PlacementTransportation => chrome("Placement and transport space", "Aufstell- und Transportraum", locale),
        SpaceKind::Installation => chrome("Installation space", "Einbauraum", locale),
    }
}

/// ➕️ The name of a Boolean operator.
fn operator_word(operator: BooleanOperator, locale: Locale) -> String {
    match operator {
        BooleanOperator::Union => chrome("union", "Vereinigung", locale),
        BooleanOperator::Intersection => chrome("intersection", "Durchschnitt", locale),
        BooleanOperator::Difference => chrome("difference", "Differenz", locale),
    }
}

/// 🌳️ The nodes of a construction tree, one line each, nested nodes marked by their depth.
fn outline(node: &GeometryNode, scope: &str, depth: usize, locale: Locale, out: &mut Vec<Fact>) {
    let pad = "· ".repeat(depth);
    let n = |value: f64| number_text(value, locale);
    match node {
        GeometryNode::Primitive { kind, parameters } => out.push(fact("tree", format!("{scope} {pad}{}: {}", chrome("Body primitive", "Grundkörper", locale), projection::shape_word(kind, locale)), format!("{} m", parameters.iter().map(|(name, value)| format!("{} {}", projection::dimension_word(&name.to_string(), locale), n(*value))).collect::<Vec<_>>().join(" · ")))),
        GeometryNode::Transform { translation, rotation_deg, child } => {
            out.push(fact("tree", format!("{scope} {pad}{}", chrome("Transform", "Transformation", locale)), format!("{} {} m · {} {} °", chrome("translation", "Verschiebung", locale), triple(*translation, locale), chrome("rotation", "Drehung", locale), triple(*rotation_deg, locale))));
            outline(child, scope, depth + 1, locale, out);
        }
        GeometryNode::Boolean { operator, children } => {
            out.push(fact("tree", format!("{scope} {pad}{}", chrome("Boolean operation", "Boolesche Operation", locale)), operator_word(*operator, locale)));
            children.iter().for_each(|child| outline(child, scope, depth + 1, locale, out));
        }
        GeometryNode::Reference { geometry_id } => out.push(fact("tree", format!("{scope} {pad}{}", chrome("Reference", "Verweis", locale)), geometry_id.clone())),
    }
}

/// 🔬️ The representations the object carries: count, extent and volume of the detailed body and of the symbolic one, the construction tree of each and the units.
fn representations(context: &Context<'_, '_>, object: &GeometryObject, out: &mut Vec<Fact>) {
    let locale = context.locale;
    let catalogue = &context.document.geometry;
    let n = |value: f64| number_text(value, locale);
    out.push(fact("representations", chrome("Units", "Einheiten", locale), chrome("lengths in metres, angles in degrees, volumes in cubic metres", "Längen in Metern, Winkel in Grad, Volumen in Kubikmetern", locale)));
    for (en, de, scope_en, scope_de, node) in [("Detailed body", "Detailkörper", "Detailed", "Detail", object.shape.as_ref()), ("Symbolic representation", "Sinnbild", "Symbolic", "Sinnbild", object.symbolic.as_ref())] {
        let Some(node) = node else {
            out.push(fact("representations", chrome(en, de, locale), chrome("not defined", "nicht definiert", locale)));
            continue;
        };
        let count = solid::placed_primitives(node, catalogue).map_or(0, |found| found.len());
        let extent = solid::bounding_box(node, catalogue).map_or_else(|_| "–".to_owned(), |b| format!("{} × {} × {} m", n(b.max[0] - b.min[0]), n(b.max[1] - b.min[1]), n(b.max[2] - b.min[2])));
        let volume = solid::solid_volume(node, catalogue).map_or_else(|_| "–".to_owned(), |v| format!("{} m³", n(v.volume_m3)));
        out.push(fact("representations", chrome(en, de, locale), format!("{count} {} · {} {extent} · {} {volume}", chrome("body primitives", "Grundkörper", locale), chrome("extent", "Ausdehnung", locale), chrome("volume", "Volumen", locale))));
        outline(node, &chrome(scope_en, scope_de, locale), 0, locale, out);
    }
}

/// 📍️ The placed primitives of the detailed body with their dimensions and origin, and the pose of the object: persisted placement or the default row layout.
fn placement(context: &Context<'_, '_>, id: &str, object: &GeometryObject, out: &mut Vec<Fact>) {
    let locale = context.locale;
    let catalogue = &context.document.geometry;
    let n = |value: f64| number_text(value, locale);
    let found = object.shape.as_ref().and_then(|node| solid::placed_primitives(node, catalogue).ok()).unwrap_or_default();
    for (index, leaf) in found.iter().enumerate() {
        out.push(fact("primitives", format!("{} {} ({})", chrome("Body primitive", "Grundkörper", locale), index + 1, projection::shape_word(leaf.shape.kind(), locale)), format!("{} · {} {} m", size_text(leaf.shape, locale), chrome("origin", "Ursprung", locale), triple(leaf.origin, locale))));
    }
    let placements = placements_of(context.document);
    let pose = Layout::of(context.document, &placements).pose(id).map_or_else(|| "–".to_owned(), |pose| format!("{} m", triple([pose.origin.x, pose.origin.y, pose.origin.z], locale)));
    let source = match placements.iter().find(|placed| placed.entity_id == id) {
        Some(placed) => format!("{} · {} {} °", chrome("persisted placement", "gespeicherte Platzierung", locale), chrome("yaw", "Gierwinkel", locale), n(placed.yaw.to_degrees())),
        None => chrome("default row layout", "Standardreihung", locale),
    };
    out.push(fact("placement", chrome("Object origin in the world", "Objektursprung in der Welt", locale), pose));
    out.push(fact("placement", chrome("Source", "Herkunft", locale), source));
    out.push(fact("placement", chrome("Frame", "Bezugssystem", locale), chrome("object space x width, y height, z depth; world Z up", "Objektraum x Breite, y Höhe, z Tiefe; Welt Z oben", locale)));
}

/// 🧱️ Spaces, surfaces, connection points and parameter bindings of the object.
fn parts(context: &Context<'_, '_>, id: &str, object: &GeometryObject, out: &mut Vec<Fact>) {
    let locale = context.locale;
    out.extend(object.spaces.iter().map(|space| fact("spaces", format!("{} · {}", space_word(space.kind, locale), space.id), bounds_text(space.bounds, locale))));
    out.extend(object.surfaces.iter().map(|surface| fact("spaces", format!("{} {} · {}", chrome("Surface", "Fläche", locale), surface.id, surface.purpose), bounds_text(surface.bounds, locale))));
    out.extend(projection::port_rows(context.document, id).into_iter().map(|port| fact("ports", format!("{} · {} ({})", port.id, projection::medium_word(&port.medium, locale), projection::port_type_word(&port.port_type, locale)), format!("{} {} m · {} {}", chrome("at", "bei", locale), triple(port.position, locale), chrome("facing", "gerichtet", locale), projection::facing(port.direction)))));
    out.extend(object.parameter_bindings.iter().map(|(parameter, binding)| fact("bindings", parameter.to_string(), binding.to_string())));
}

/// 🚦️ The checks that name the object `id` or one of its parts.
fn own<'r>(context: &'r Context<'_, '_>, id: &str) -> impl Iterator<Item = &'r semio_s_plugin_norm_compliance::CheckResult> {
    let base = format!("geometry.objects.{id}");
    context.report.checks.iter().filter(move |check| check.subject.path.strip_prefix(&base).is_some_and(|rest| rest.is_empty() || rest.starts_with(['.', '['])))
}

/// 🚦️ The checks of the object with the result and supporting explanation.
fn verdicts(context: &Context<'_, '_>, id: &str) -> Vec<Fact> {
    let locale = context.locale;
    own(context, id).map(|check| {
        let explanation = check.explanation.resolve(&locale);
        let value = if check.limit.value > 0.0 {
            format!("{} % · {explanation}", number_text(check.utilization * 100.0, locale))
        } else {
            explanation.to_string()
        };
        fact("checks", format!("{} · {}", status_word(check.status, locale), check.title.resolve(&locale)), value)
    }).collect()
}

/// 🗣️ The text alternative: the representations, the counts of the parts and the verdict of the checks as glyph and word.
fn sentence(context: &Context<'_, '_>, id: &str, object: &GeometryObject, facts: &[Fact]) -> String {
    let locale = context.locale;
    let reps = facts.iter().filter(|line| line.section == "representations").skip(1).map(|line| format!("{}: {}", line.label, line.value)).collect::<Vec<_>>().join(". ");
    let verdict = [CheckStatus::Pass, CheckStatus::Warning, CheckStatus::Fail, CheckStatus::UnverifiedBasis].map(|status| format!("{} {}", own(context, id).filter(|check| check.status == status).count(), status_word(status, locale))).join(", ");
    format!("{id}. {reps}. {} {} · {} {} · {} {}. {verdict}.", object.spaces.len(), chrome("spaces", "Räume", locale), object.surfaces.len(), chrome("surfaces", "Flächen", locale), object.ports.len(), chrome("connection points", "Anschlusspunkte", locale))
}

fn geometry_input_rows(context: &Context<'_, '_>, id: &str, ns: &str, field: &str, node: Option<&GeometryNode>) -> UiAssemblyResult<Vec<BuiltNode>> {
    let locale = context.locale;
    if !projection::selector_safe(id) {
        return Ok(Vec::new());
    }
    let controller = context.surface.controller();
    let path = format!("geometry.objects.{id}.{field}");
    let mut rows = Vec::new();
    match node {
        Some(GeometryNode::Primitive { kind, parameters }) => {
            rows.push(info_row(&format!("{ns}.kind"), &projection::shape_word(kind, locale), None)?);
            for (name, value) in parameters.iter().filter(|(name, _)| projection::selector_safe(name)) {
                let label = format!("{} [m]", projection::dimension_word(name, locale));
                rows.push(number_input_row(controller, &format!("{ns}.{name}"), &label, *value, &format!("{path}.parameters.{name}"))?);
            }
        }
        Some(GeometryNode::Transform { translation, rotation_deg, .. }) if field == "symbolic" => {
            for (key, values, en, de, unit) in [
                ("translation", translation, "Translation", "Verschiebung", "m"),
                ("rotationDeg", rotation_deg, "Rotation", "Drehung", "°"),
            ] {
                for (index, axis) in ["X", "Y", "Z"].into_iter().enumerate() {
                    let label = format!("{} {axis} [{unit}]", chrome(en, de, locale));
                    rows.push(number_input_row(controller, &format!("{ns}.{key}.{axis}"), &label, values[index], &format!("{path}.{key}[{index}]"))?);
                }
            }
        }
        _ => {}
    }
    Ok(rows)
}

/// 📐️ The body of the geometry window.
pub fn render(context: &Context<'_, '_>) -> UiAssemblyResult<BuiltNode> {
    let locale = context.locale;
    let focus = projection::focus_from_picks(context.document, context.picked);
    let Some(geometry) = focus.product.as_deref().and_then(|product| projection::geometry_of(context.document, product)) else {
        return render_text(chrome("The selected product has no geometry object.", "Das gewählte Produkt hat kein Geometrieobjekt.", locale));
    };
    let Some(object) = context.document.geometry.objects.get(geometry.as_str()) else {
        return render_text(chrome("The selected product has no geometry object.", "Das gewählte Produkt hat kein Geometrieobjekt.", locale));
    };
    let body_key = context.surface.body_key(GEOMETRY);
    let drawing = render_diagrams(&body_key, &previews(context, &geometry), &DiagramsWindowSpec::default(), context.windows, locale)?;
    let mut facts = Vec::new();
    representations(context, object, &mut facts);
    placement(context, &geometry, object, &mut facts);
    parts(context, &geometry, object, &mut facts);
    facts.extend(verdicts(context, &geometry));
    let text = sentence(context, &geometry, object, &facts);
    let empty = chrome("None.", "Keine.", locale);
    let mut panel = Panel::new(&body_key, context.windows, context.surface.controller(), super::super::DOMAIN)?.fixed(&format!("{body_key}.text"), &chrome("Text alternative", "Textalternative", locale), true, vec![info_row(&format!("{body_key}.text.summary"), &text, None)?])?;
    if context.surface.editable() {
        for (field, node, key, en, de) in [
            ("shape", object.shape.as_ref(), "dimensions", "Body dimensions", "Körpermaße"),
            ("symbolic", object.symbolic.as_ref(), "symbol-inputs", "Symbol dimensions and placement", "Maße und Platzierung des Sinnbilds"),
        ] {
            let ns = format!("{body_key}.{key}");
            let rows = geometry_input_rows(context, &geometry, &ns, field, node)?;
            if !rows.is_empty() {
                panel = panel.fixed(&ns, &chrome(en, de, locale), true, rows)?;
            }
        }
    }
    let sections = SECTIONS.into_iter().map(|(section, en, de, open)| (section, chrome(en, de, locale), open)).chain([("checks", chrome("Geometry checks", "Geometrieprüfungen", locale), true)]);
    for (section, title, open) in sections {
        let lines: Vec<(usize, &Fact)> = facts.iter().enumerate().filter(|(_, line)| line.section == section).collect();
        panel = panel.windowed(&format!("{body_key}.{section}"), &title, open, &lines, &empty, |(index, line)| info_row(&format!("{body_key}.{section}.{index}"), &line.label, Some(line.value.clone())))?;
    }
    let all: Vec<(usize, &Fact)> = facts.iter().enumerate().collect();
    let table = panel.windowed(&format!("{body_key}.table"), &chrome("Table of the geometry", "Tabelle der Geometrie", locale), false, &all, &chrome("No rows.", "Keine Zeilen.", locale), |(index, line)| info_row(&format!("{body_key}.table.{index}"), &format!("{} · {}", line.label, line.value), None))?.build()?;
    semio_s_plugin_norm_app_surface::handcrafted_panels::stack(vec![drawing, table])
}
