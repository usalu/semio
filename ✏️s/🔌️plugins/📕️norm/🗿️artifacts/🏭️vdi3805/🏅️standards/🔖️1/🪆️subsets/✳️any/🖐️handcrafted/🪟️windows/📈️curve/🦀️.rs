//! 📈️ VDI 3805 performance curve: the characteristic curves (Kennlinien) of the selected product drawn as diagrams, the pump curve Q–H with its nominal operating point, the radiator heat output over the excess temperature or the valve pressure drop, each with its text alternative and table twin; the editor writes the point values of a catalogue curve through `setField`.

use super::super::projection;
use super::super::{Context, CURVE, DOMAIN};
use semio_plugin::{BuiltNode, UiAssemblyResult};
use semio_s_plugin_norm_app_surface::handcrafted_panels::{info_row, number_input_row, number_text, picked_ids, stack, Panel};
use semio_s_plugin_norm_app_surface::{chrome, render_diagrams, render_text, DiagramsWindowSpec};
use semio_s_plugin_norm_structural_scene::Diagram2d;

/// 📈️ The diagrams of the product `id`: its characteristic curves and its computed performance curve, without the catalogue overview.
pub fn diagrams_of(context: &Context<'_, '_>, id: &str) -> Vec<Diagram2d> {
    semio_s_artifact_norm_vdi3805_scene::diagrams(context.document, context.report, Some(id)).into_iter().filter(|diagram| !diagram.id.starts_with("utilisation:")).collect()
}

fn point_rows(context: &Context<'_, '_>, product_id: &str, ns: &str) -> UiAssemblyResult<Vec<BuiltNode>> {
    let locale = context.locale;
    let Some(product) = projection::product(context.document, product_id) else { return Ok(Vec::new()) };
    let mut rows = Vec::new();
    for curve in projection::curves_of(context.document, product).into_iter().filter(|curve| projection::selector_safe(&curve.id)) {
        for (index, point) in curve.points.iter().enumerate() {
            let label = format!("{}: {} {} ({} {}) [{}]", curve.id, chrome("Point", "Punkt", locale), index + 1, number_text(point.x, locale), curve.x_unit.symbol, curve.y_unit.symbol);
            rows.push(number_input_row(context.surface.controller(), &format!("{ns}.{}.{index}", curve.id), &label, point.y, &format!("curves[id={}].points[{index}].y", curve.id))?);
        }
    }
    Ok(rows)
}

/// 📈️ The body of the performance curve.
pub fn render(context: &Context<'_, '_>) -> UiAssemblyResult<BuiltNode> {
    let locale = context.locale;
    let focus = projection::focus(context.document, &picked_ids(context.picked));
    let Some(product) = focus.product.as_deref().and_then(|id| projection::product(context.document, id)) else {
        return render_text(chrome("The catalogue holds no product yet.", "Der Katalog enthält noch kein Produkt.", locale));
    };
    let body_key = context.surface.body_key(CURVE);
    let diagrams = diagrams_of(context, &product.id);
    let spec = DiagramsWindowSpec { controller_id: context.surface.editable().then(|| context.surface.controller()), ..DiagramsWindowSpec::default() };
    let drawing = if diagrams.is_empty() { render_text(chrome("The selected product has no performance curve.", "Das gewählte Produkt hat keine Kennlinie.", locale))? } else { render_diagrams(&body_key, &diagrams, &spec, context.windows, locale)? };
    let ns = format!("{body_key}.performance");
    let lines = projection::performance_lines(context.document, product, locale);
    let heading = format!("{} · {}", chrome("Characteristic curves", "Kennlinien", locale), product.id);
    let mut panel = Panel::new(&ns, context.windows, context.surface.controller(), DOMAIN)?.fixed(&format!("{ns}.text"), &format!("{} — {heading}", chrome("Text alternative", "Textalternative", locale)), true, lines.iter().enumerate().map(|(index, line)| info_row(&format!("{ns}.text.{index}"), line, None)).collect::<UiAssemblyResult<Vec<_>>>()?)?;
    if context.surface.editable() && projection::selector_safe(&product.id) {
        let rows = point_rows(context, &product.id, &format!("{ns}.edit"))?;
        if !rows.is_empty() {
            panel = panel.fixed(&format!("{ns}.edit"), &chrome("Curve points", "Kennlinienpunkte", locale), true, rows)?;
        }
    }
    stack(vec![drawing, panel.build()?])
}
