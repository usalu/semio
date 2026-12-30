//! 🪨️ EN 1997 soil profile log: the layers of the ground model as a column of hatched strata (hatch and word name the soil type, colour is never the only cue) with the groundwater level as a draggable marker, and one editable group per layer (soil type, depths, γ, γ′, φ′, c′, c_u) with insert and remove of layers.

use super::*;
use semio_s_artifact_norm_en1997_model::{SoilLayer, SoilType};
use semio_s_plugin_norm_app_surface::{named_entries, render_signature_window, SignatureEntry, SignatureGroup, SignatureSection};
use semio_s_plugin_norm_structural_scene::projection_kit::diagram_parts::{axis, column, stroke};
use semio_s_plugin_norm_structural_scene::projection_kit::loc;
use semio_s_plugin_norm_structural_scene::{Affine, Diagram2d, QuantityKind, AxisRef, AxisScale, DataTable, Dash, FieldBinding, Fill, Hatch, Marker, MarkerShape, Quantise, Series, Tone, Vec2};

/// 🏷️ English and German name of a soil type.
pub fn soil_name(soil: SoilType) -> (&'static str, &'static str) {
    match soil {
        SoilType::Sand => ("Sand", "Sand"),
        SoilType::Gravel => ("Gravel", "Kies"),
        SoilType::Clay => ("Clay", "Ton"),
        SoilType::Silt => ("Silt", "Schluff"),
        SoilType::Fill => ("Fill", "Auffüllung"),
    }
}

fn soil_style(soil: SoilType) -> (Tone, Hatch) {
    match soil {
        SoilType::Sand => (Tone::Warning, Hatch::Dots),
        SoilType::Gravel => (Tone::Neutral, Hatch::CrossDiagonal),
        SoilType::Clay => (Tone::Info, Hatch::Horizontal),
        SoilType::Silt => (Tone::Info, Hatch::Diagonal),
        SoilType::Fill => (Tone::Neutral, Hatch::Vertical),
    }
}

/// 📐️ The path of a field of the layer `id`.
pub fn layer_path(id: &str, field: &str) -> String {
    format!("layers[id={id}].{field}")
}

fn kn_m3(value: f64) -> f64 {
    value / 1000.0
}

/// 📈️ The soil profile log: one polygon per layer from its top to its bottom depth, hatched while the hatched thickness fits one column (every layer of a profile without overlaps), so the hatching stays bounded however many layers overlap, the groundwater line and its marker, whose binding writes `groundwaterLevel`; `None` while the model has no layer.
pub fn diagram(document: &En1997Snapshot) -> Option<Diagram2d> {
    let layers = &document.layers;
    if layers.is_empty() {
        return None;
    }
    let deepest = layers.iter().map(|layer| layer.depth_bottom).fold(document.groundwater_level, f64::max).max(1.0);
    let mut hatched = 0.0;
    let mut series: Vec<Series> = layers
        .iter()
        .map(|layer: &SoilLayer| {
            let (en, de) = soil_name(layer.soil_type);
            let (tone, hatch) = soil_style(layer.soil_type);
            hatched += (layer.depth_bottom - layer.depth_top).abs();
            Series::Polygon {
                id: format!("layer:{}", layer.id),
                label: loc(&format!("{} · {en}", layer.id), &format!("{} · {de}", layer.id)),
                ring: vec![Vec2::new(0.0, -layer.depth_top), Vec2::new(1.0, -layer.depth_top), Vec2::new(1.0, -layer.depth_bottom), Vec2::new(0.0, -layer.depth_bottom)],
                fill: Fill { tone, opacity: 0.5 },
                hatch: (hatched <= deepest + 1e-9).then_some(hatch),
            }
        })
        .collect();
    series.push(Series::Limit { id: "groundwater".into(), label: loc("Groundwater level", "Grundwasserstand"), axis: AxisRef::Y, value: -document.groundwater_level, style: stroke(Tone::Info, 2.0, Dash::Dashed) });
    let mut binding = FieldBinding::new("groundwaterLevel", Affine { base: 0.0, k: -1.0 }, "m");
    binding.quantise = Some(Quantise::Round { step: 0.05 });
    let level = format!("{:.2} m", document.groundwater_level);
    let marker = Marker { id: "reference:groundwater".into(), at: Vec2::new(1.0, -document.groundwater_level), shape: MarkerShape::Triangle, tone: Tone::Info, label: loc(&format!("Groundwater level {level} below ground"), &format!("Grundwasserstand {} m unter Gelände", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", document.groundwater_level)))), utilisation: None, bound_check: None, binding: Some(binding) };
    let values = |value: fn(&SoilLayer) -> f64| layers.iter().map(value).collect::<Vec<f64>>();
    Some(Diagram2d {
        id: "soil-profile:log".into(),
        title: loc("Soil profile log", "Baugrundprofil"),
        description: loc("Strata of the ground model from the ground surface down, hatched by soil type, with the groundwater level; the groundwater marker writes the groundwater level.", "Schichten des Baugrundmodells von der Geländeoberkante nach unten, nach Bodenart schraffiert, mit dem Grundwasserstand; der Grundwassermarker schreibt den Grundwasserstand."),
        axes: vec![axis("Soil column", "Bodensäule", QuantityKind::Dimensionless, "1", AxisScale::Linear, Some((0.0, 1.0))), axis("Elevation", "Höhe", QuantityKind::Length, "m", AxisScale::Linear, Some((-deepest * 1.05, 0.0)))],
        series,
        markers: vec![marker],
        annotations: Vec::new(),
        focus: None,
        legend: true,
        table_twin: DataTable {
            columns: vec![
                column("Top of layer", "Schichtoberkante", "m", values(|l| l.depth_top)),
                column("Bottom of layer", "Schichtunterkante", "m", values(|l| l.depth_bottom)),
                column("Unit weight γ", "Wichte γ", "kN/m³", values(|l| kn_m3(l.gamma))),
                column("Friction angle φ′", "Reibungswinkel φ′", "°", values(|l| l.phi_prime_deg)),
                column("Effective cohesion c′", "Effektive Kohäsion c′", "kPa", values(|l| kn_m3(l.cohesion_effective))),
                column("Undrained strength c_u", "Undränierte Scherfestigkeit c_u", "kPa", values(|l| kn_m3(l.cohesion_undrained))),
            ],
        },
    })
}

/// 📝️ The text alternative of the drawing: what the strata and the groundwater level say, the first layers in words and how many more the list holds.
pub fn alternative(cx: &Cx<'_>) -> String {
    let d = cx.document;
    let number = |value: f64, precision: u16| semio_s_plugin_norm_app_surface::format_number(value, precision, cx.locale);
    let layers = named_entries(d.layers.len(), "; ", ("in the list below", "in der Liste unten"), cx.locale, |index| {
        let l = &d.layers[index];
        let (en, de) = soil_name(l.soil_type);
        format!("{} {}: {}–{} m, γ {} kN/m³, φ′ {}°, c′ {} kPa", cx.say(en, de), l.id, number(l.depth_top, 1), number(l.depth_bottom, 1), number(kn_m3(l.gamma), 1), number(l.phi_prime_deg, 1), number(kn_m3(l.cohesion_effective), 1))
    });
    let head = cx.say(&format!("{} layers down to {} m investigation depth, groundwater {} m below ground.", d.layers.len(), number(d.investigation_depth, 1), number(d.groundwater_level, 2)), &format!("{} Schichten bis {} m Erkundungstiefe, Grundwasser {} m unter Gelände.", d.layers.len(), number(d.investigation_depth, 1), number(d.groundwater_level, 2)));
    if layers.is_empty() { cx.say("The ground model has no layer yet; add the first layer.", "Das Baugrundmodell hat noch keine Schicht; die erste Schicht hinzufügen.") } else { format!("{head} {layers}") }
}

fn layer_entry<'e>(cx: &Cx<'_>, sig: &SignatureContext<'_>, base: &str, index: usize, layer: &SoilLayer) -> SignatureEntry<'e> {
    let (en, de) = soil_name(layer.soil_type);
    let number = |value: f64| semio_s_plugin_norm_app_surface::format_number(value, 1, cx.locale);
    SignatureEntry {
        id: format!("{base}.layer.{}", layer.id),
        title: format!("{} · {} · {}–{} m", layer.id, cx.say(en, de), number(layer.depth_top), number(layer.depth_bottom)),
        open: index == 0,
        values: Some((format!("{base}.twin.{}", layer.id), cx.say("Characteristic values", "Charakteristische Werte"), vec![format!("γ {} kN/m³", number(kn_m3(layer.gamma))), format!("γ′ {} kN/m³", number(kn_m3(layer.gamma_prime))), format!("φ′ {}°", number(layer.phi_prime_deg)), format!("c′ {} kPa", number(kn_m3(layer.cohesion_effective))), format!("c_u {} kPa", number(kn_m3(layer.cohesion_undrained)))])),
        paths: held_paths(sig, &format!("layers[id={}]", layer.id), &["soilType", "depthTop", "depthBottom", "gamma", "gammaPrime", "phiPrimeDeg", "cohesionEffective", "cohesionUndrained"]),
        remove: Some(("layers", index, ("Remove layer", "Schicht entfernen"))),
    }
}

/// 🪟️ The soil profile window: the drawing, its text alternative and table twin, the ground model rows (category, groundwater, investigation depth) and every layer as an editable entry of a scrolling list.
pub fn render(cx: &Cx<'_>, tree: &DslValue, body_key: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sig = cx.signature(tree, windows);
    let model_paths: Vec<String> = ["geotechnicalCategory", "groundwaterLevel", "investigationDepth"].iter().map(|path| (*path).to_owned()).collect();
    let layers = &cx.document.layers;
    let model = SignatureGroup { key: format!("{body_key}.model"), title: cx.say("Ground model (EN 1997-1, 2.4.3 and 3.2)", "Baugrundmodell (EN 1997-1, 2.4.3 und 3.2)"), rows: signature_field_rows(body_key, &sig, &model_paths)? };
    let title = cx.say(&format!("Layers ({})", layers.len()), &format!("Schichten ({})", layers.len()));
    let sections = vec![model.into(), SignatureSection::entries(sig, body_key, format!("{body_key}.layers"), title, layers.len(), Some(("layers".to_owned(), ("Add layer", "Schicht hinzufügen"))), move |index| layer_entry(cx, &sig, body_key, index, &layers[index]).build(body_key, &sig))];
    let drawings: Vec<_> = diagram(cx.document).into_iter().collect();
    render_signature_window(body_key, &cx.say("Soil profile log", "Baugrundprofil"), &alternative(cx), sections, &drawings, cx.controller, windows, cx.locale)
}
