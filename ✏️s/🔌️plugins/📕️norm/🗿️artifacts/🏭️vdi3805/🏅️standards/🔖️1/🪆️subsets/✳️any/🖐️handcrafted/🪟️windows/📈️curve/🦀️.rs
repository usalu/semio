//! 📈️ VDI 3805 performance curve: the characteristic curves (Kennlinien) of the selected product drawn as diagrams, the pump curve Q–H with its nominal operating point, the radiator heat output over the excess temperature or the valve pressure drop, each with its text alternative and table twin; the editor writes the point values of a catalogue curve through `setField`.

use super::super::projection;
use super::super::{Context, CURVE, DOMAIN};
use semio_plugin::{BuiltNode, UiAssemblyResult};
use semio_s_artifact_norm_vdi3805_model::{addressable_id, CharacteristicCurve};
use semio_s_artifact_norm_vdi3805_scene::names::unit_sign;
use semio_s_plugin_norm_app_surface::handcrafted_panels::{info_row, number_input_row, number_text, stack, Panel};
use semio_s_plugin_norm_app_surface::{chrome, render_diagrams, render_text, DiagramsWindowSpec};
use semio_s_plugin_norm_structural_scene::Diagram2d;

/// 📋️ The lines of the text alternative that always stand in the window; a longer text arrives in parts.
const MOST_FIXED_LINES: usize = 8;

/// 📈️ The diagrams of the product `id`: its characteristic curves and its computed performance curve, without the catalogue overview.
pub fn diagrams_of(context: &Context<'_, '_>, id: &str) -> Vec<Diagram2d> {
    semio_s_artifact_norm_vdi3805_scene::diagrams(context.document, context.report, Some(id)).into_iter().filter(|diagram| !diagram.id.starts_with("utilisation:")).collect()
}

fn point_row(context: &Context<'_, '_>, curve: &CharacteristicCurve, index: usize, ns: &str) -> UiAssemblyResult<BuiltNode> {
    let locale = context.locale;
    let point = &curve.points[index];
    let label = format!("{}: {} {} ({} {}) [{}]", curve.id, chrome("Point", "Punkt", locale), index + 1, number_text(point.x, locale), unit_sign(&curve.x_unit.symbol), unit_sign(&curve.y_unit.symbol));
    number_input_row(context.surface.controller(), &format!("{ns}.{}.{index}", curve.id), &label, point.y, &format!("curves[id={}].points[{index}].y", curve.id))
}

/// 📈️ The body of the performance curve.
pub fn render(context: &Context<'_, '_>) -> UiAssemblyResult<BuiltNode> {
    let locale = context.locale;
    let focus = projection::focus(context.document, context.picked);
    let Some(product) = focus.product.as_deref().and_then(|id| projection::product(context.document, id)) else {
        return render_text(projection::no_product_text(&focus, locale));
    };
    let body_key = context.surface.body_key(CURVE);
    let diagrams = diagrams_of(context, &product.id);
    let spec = DiagramsWindowSpec { controller_id: context.surface.editable().then(|| context.surface.controller()), ..DiagramsWindowSpec::default() };
    let drawing = if diagrams.is_empty() { render_text(chrome("The selected product has no performance curve.", "Das gewählte Produkt hat keine Kennlinie.", locale))? } else { render_diagrams(&body_key, &diagrams, &spec, context.windows, locale)? };
    let ns = format!("{body_key}.performance");
    let lines = projection::performance_lines(context.document, product, locale);
    let heading = format!("{} · {}", chrome("Characteristic curves", "Kennlinien", locale), product.id);
    let (text, title) = (format!("{ns}.text"), format!("{} — {heading}", chrome("Text alternative", "Textalternative", locale)));
    let numbered: Vec<_> = lines.iter().enumerate().collect();
    let line_row = |(index, line): &(usize, &String)| info_row(&format!("{text}.{index}"), line, None);
    let panel = Panel::new(&ns, context.windows, context.surface.controller(), DOMAIN)?;
    let mut panel = if numbered.len() > MOST_FIXED_LINES { panel.windowed(&text, &title, true, &numbered, "–", line_row)? } else { panel.fixed(&text, &title, true, numbered.iter().map(line_row).collect::<UiAssemblyResult<Vec<_>>>()?)? };
    if context.surface.editable() {
        let points: Vec<_> = projection::curves_of(context.document, product).into_iter().filter(|curve| addressable_id(&curve.id)).flat_map(|curve| (0..curve.points.len()).map(move |index| (curve, index))).collect();
        if !points.is_empty() {
            panel = panel.windowed(&format!("{ns}.edit"), &chrome("Curve points", "Kennlinienpunkte", locale), true, &points, &chrome("No curve points.", "Keine Kennlinienpunkte.", locale), |(curve, index)| point_row(context, curve, *index, &format!("{ns}.edit")))?;
        }
    }
    stack(vec![drawing, panel.build()?])
}
