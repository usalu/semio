//! 🧮️ VDI 3805 variant matrix: the variants (products) of the selected product family side by side, one row per variant and one column per attribute of the sheet, each with its worst check status as glyph and word; a row selects the variant, the editor adds a variant and removes the selected one.

use super::super::projection::{self, Cell, Family, Focus};
use super::sheets::insert_row;
use super::super::{Context, DOMAIN, MATRIX};
use semio_plugin::{BuiltNode, UiAssemblyResult, UiValue};
use semio_s_artifact_norm_vdi3805_model::text_in;
use semio_s_plugin_norm_app_surface::handcrafted_panels::{action_row, info_row, pick_row, status_word, Panel};
use semio_s_plugin_norm_app_surface::{chrome, ui_value_text};
use semio_ui_locale::Locale;

fn family_title(family: &Family, locale: Locale) -> String {
    format!("{} {} · {} {}", chrome("Product family", "Produktfamilie", locale), family.group, chrome("Sheet", "Blatt", locale), family.sheet)
}

fn variants(locale: Locale, family: &Family) -> String {
    projection::counted(locale, family.members.len(), ("variant", "variants"), ("Variante", "Varianten"))
}

fn variant_cells(context: &Context<'_, '_>, id: &str) -> Vec<Cell> {
    projection::product(context.document, id).map(projection::product_cells).unwrap_or_default()
}

fn variant_detail(context: &Context<'_, '_>, id: &str) -> String {
    let locale = context.locale;
    let values = variant_cells(context, id).iter().map(|cell| format!("{}: {}", cell.shown_label(locale), cell.shown(locale))).collect::<Vec<_>>().join(" · ");
    let status = projection::worst_status(context.report, id).map_or_else(|| "–".to_owned(), |status| status_word(status, locale));
    format!("{values} · {status}")
}

fn variant_label(context: &Context<'_, '_>, id: &str) -> String {
    let title = projection::product(context.document, id).map(|product| text_in(&product.title, if context.locale == Locale::De { "de" } else { "en" })).unwrap_or_default();
    if title.is_empty() { id.to_owned() } else { format!("{id} · {title}") }
}

fn summary(context: &Context<'_, '_>, families: &[Family], family: Option<&Family>, focus: &Focus) -> String {
    let locale = context.locale;
    let offered = projection::counted(locale, families.len(), ("product family", "product families"), ("Produktfamilie", "Produktfamilien"));
    match family {
        Some(family) => format!("{offered}. {}: {}.", family_title(family, locale), variants(locale, family)),
        None => format!("{offered}. {}", projection::no_product_text(focus, locale)),
    }
}

fn header(context: &Context<'_, '_>, family: &Family) -> String {
    let locale = context.locale;
    let columns = family.members.first().map(|id| variant_cells(context, id)).unwrap_or_default().iter().map(|cell| cell.shown_label(locale)).collect::<Vec<_>>().join(" · ");
    format!("{} · {columns} · {}", chrome("Variant", "Variante", locale), chrome("Status", "Status", locale))
}

fn edit_rows(context: &Context<'_, '_>, focus: &Focus, ns: &str) -> UiAssemblyResult<Vec<BuiltNode>> {
    let locale = context.locale;
    let controller = context.surface.controller();
    let mut rows = Vec::new();
    if focus.sheet.is_none_or(projection::admits_products) {
        rows.push(insert_row(context, &format!("{ns}.add-variant"), &chrome("Add variant", "Variante hinzufügen", locale), focus.sheet)?);
    }
    if let Some(product) = focus.product.as_deref().and_then(|id| projection::product(context.document, id)) {
        let id = &product.id;
        rows.push(action_row(controller, &format!("{ns}.remove-variant"), &format!("{}: {id}", chrome("Remove variant", "Variante entfernen", locale)), None, "removeItem", vec![("path", ui_value_text(context.document.catalog.product_path(product))?), ("index", UiValue::Number(0.0))])?);
    }
    Ok(rows)
}

/// 🧮️ The body of the variant matrix.
pub fn render(context: &Context<'_, '_>) -> UiAssemblyResult<BuiltNode> {
    let ns = context.surface.body_key(MATRIX);
    let locale = context.locale;
    let focus = projection::focus(context.document, context.picked);
    let families = projection::families(context.document);
    let family = focus.product.as_deref().and_then(|id| projection::family_of(context.document, id));
    let heading = chrome("Text alternative", "Textalternative", locale);
    let mut panel = Panel::new(&ns, context.windows, context.surface.controller(), DOMAIN)?.fixed(&format!("{ns}.text"), &heading, true, vec![info_row(&format!("{ns}.text.summary"), &summary(context, &families, family.as_ref(), &focus), None)?])?;
    if context.surface.editable() {
        let rows = edit_rows(context, &focus, &format!("{ns}.edit"))?;
        if !rows.is_empty() {
            panel = panel.fixed(&format!("{ns}.edit"), &chrome("Edit variants", "Varianten bearbeiten", locale), true, rows)?;
        }
    }
    panel = panel.windowed(&format!("{ns}.families"), &chrome("Product families", "Produktfamilien", locale), true, &families, &chrome("No product families.", "Keine Produktfamilien.", locale), |entry| {
        let selected = family.as_ref() == Some(entry);
        let first = entry.members.first().map_or("", String::as_str);
        pick_row(semio_s_artifact_norm_vdi3805_scene::PRODUCTS, first, &family_title(entry, locale), Some(variants(locale, entry)), selected)
    })?;
    let members = family.as_ref().map(|family| family.members.clone()).unwrap_or_default();
    let columns = family.as_ref().map(|family| header(context, family));
    if let Some(columns) = columns {
        panel = panel.fixed(&format!("{ns}.columns"), &chrome("Columns of the sheet", "Spalten des Blattes", locale), true, vec![info_row(&format!("{ns}.columns.header"), &columns, None)?])?;
    }
    panel
        .windowed(&format!("{ns}.matrix"), &chrome("Variant matrix", "Variantenmatrix", locale), true, &members, &chrome("No variants.", "Keine Varianten.", locale), |id| pick_row(semio_s_artifact_norm_vdi3805_scene::PRODUCTS, id, &variant_label(context, id), Some(variant_detail(context, id)), focus.product.as_deref() == Some(id.as_str())))?
        .windowed(&format!("{ns}.table"), &chrome("Table of the variants", "Tabelle der Varianten", locale), false, &members, &chrome("No rows.", "Keine Zeilen.", locale), |id| info_row(&format!("{ns}.table.{id}"), &variant_label(context, id), Some(variant_detail(context, id))))?
        .build()
}
