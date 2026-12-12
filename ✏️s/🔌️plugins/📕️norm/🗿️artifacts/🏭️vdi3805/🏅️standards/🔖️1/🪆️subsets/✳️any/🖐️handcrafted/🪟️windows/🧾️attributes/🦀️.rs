//! 🧾️ VDI 3805 sheet attributes: the identity of the selected variant and the mandatory attributes (Blattmerkmale) its sheet lists, in the order of the sheet and with their units; the editor writes every attribute through `setField` at its value path.

use super::super::projection::{self, Cell, Raw};
use super::super::{Context, ATTRIBUTES, DOMAIN};
use semio_plugin::{BuiltNode, UiAssemblyResult};
use semio_s_artifact_norm_vdi3805_model::{text_in, CatalogueProduct};
use semio_s_plugin_norm_app_surface::handcrafted_panels::{info_row, number_input_row, picked_ids, text_input_row, Panel};
use semio_s_plugin_norm_app_surface::chrome;
use semio_ui_locale::Locale;

fn identity_rows(context: &Context<'_, '_>, product: &CatalogueProduct, ns: &str) -> UiAssemblyResult<Vec<BuiltNode>> {
    let locale = context.locale;
    let title = text_in(&product.title, if locale == Locale::De { "de" } else { "en" });
    let family = projection::family_of(context.document, &product.id).map_or(0, |family| family.members.len());
    let mut rows = vec![
        info_row(&format!("{ns}.variant"), &format!("{}: {}", chrome("Variant", "Variante", locale), product.id), Some(title))?,
        info_row(&format!("{ns}.sheet"), &format!("{}: {}", chrome("Sheet", "Blatt", locale), product.sheet.0), None)?,
        info_row(&format!("{ns}.family"), &format!("{}: {}", chrome("Product family", "Produktfamilie", locale), product.identity.product_group), Some(format!("{} {}", family, chrome("variants", "Varianten", locale))))?,
        info_row(&format!("{ns}.article"), &format!("{}: {}", chrome("Article number", "Artikelnummer", locale), product.identity.article_number), Some(format!("{}: {}", chrome("Manufacturer", "Hersteller", locale), product.identity.manufacturer_code)))?,
    ];
    if let Some(geometry) = &product.configuration.geometry_ref {
        rows.push(info_row(&format!("{ns}.geometry"), &format!("{}: {geometry}", chrome("Geometry", "Geometrie", locale)), None)?);
    }
    let curves = projection::curve_ids(context.document, product);
    if !curves.is_empty() {
        rows.push(info_row(&format!("{ns}.curves"), &format!("{}: {}", chrome("Characteristic curves", "Kennlinien", locale), curves.join(", ")), None)?);
    }
    Ok(rows)
}

fn edit_row(context: &Context<'_, '_>, product_id: &str, cell: &Cell, ns: &str) -> UiAssemblyResult<BuiltNode> {
    let path = projection::attribute_path(product_id, &cell.key);
    let label = cell.stored_label(context.locale);
    let id = format!("{ns}.{}", cell.key.replace(['[', ']', '.'], "-"));
    match &cell.raw {
        Raw::Number(value) => number_input_row(context.surface.controller(), &id, &label, *value, &path),
        Raw::Text(text) => text_input_row(context.surface.controller(), &id, &label, text, &path),
    }
}

/// 🧾️ The body of the sheet attributes.
pub fn render(context: &Context<'_, '_>) -> UiAssemblyResult<BuiltNode> {
    let ns = context.surface.body_key(ATTRIBUTES);
    let locale = context.locale;
    let focus = projection::focus(context.document, &picked_ids(context.picked));
    let Some(product) = focus.product.as_deref().and_then(|id| projection::product(context.document, id)) else {
        return Panel::new(&ns, context.windows, context.surface.controller(), DOMAIN)?.fixed(&format!("{ns}.empty"), &chrome("Sheet attributes", "Blattmerkmale", locale), true, vec![info_row(&format!("{ns}.empty.hint"), &chrome("The catalogue holds no product yet.", "Der Katalog enthält noch kein Produkt.", locale), None)?])?.build();
    };
    let cells = projection::product_cells(product);
    let mut panel = Panel::new(&ns, context.windows, context.surface.controller(), DOMAIN)?.fixed(&format!("{ns}.identity"), &chrome("Identity", "Kennung", locale), true, identity_rows(context, product, &format!("{ns}.identity"))?)?;
    panel = panel.windowed(&format!("{ns}.list"), &chrome("Attributes of the sheet", "Merkmale des Blattes", locale), true, &cells, &chrome("This sheet lists no attributes.", "Dieses Blatt nennt keine Merkmale.", locale), |cell| info_row(&format!("{ns}.attribute.{}", cell.key.replace(['[', ']', '.'], "-")), &cell.shown_label(locale), Some(cell.shown(locale))))?;
    if context.surface.editable() && projection::selector_safe(&product.id) {
        let rows = cells.iter().map(|cell| edit_row(context, &product.id, cell, &format!("{ns}.edit"))).collect::<UiAssemblyResult<Vec<_>>>()?;
        panel = panel.fixed(&format!("{ns}.edit"), &chrome("Edit attributes", "Merkmale bearbeiten", locale), true, rows)?;
    }
    panel.build()
}
