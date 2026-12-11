//! 📚️ VDI 3805 sheet selector: Part 1 and the sheets (Blätter) 2 to 100 of the registry in order, each with its status, domain, edition and the number of catalogue products; a row selects the first product of its sheet for the attributes, matrix, curve and model, the editor adds a product to the catalogue.

use super::super::projection::{self, SheetRow};
use super::super::{Context, DOMAIN, SHEETS};
use semio_plugin::{BuiltNode, UiAssemblyResult, UiValue};
use semio_s_plugin_norm_app_surface::handcrafted_panels::{action_row, info_row, pick_row, picked_ids, Panel};
use semio_s_plugin_norm_app_surface::{chrome, ui_value_text};
use semio_ui_locale::Locale;

fn count(locale: Locale, number: usize, en: &str, de: &str) -> String {
    format!("{number} {}", chrome(en, de, locale))
}

fn detail(row: &SheetRow, locale: Locale) -> String {
    let mut parts = vec![row.status.to_owned(), row.domains.clone()];
    if let Some(edition) = &row.edition {
        parts.push(format!("{} {edition}", chrome("edition", "Ausgabe", locale)));
    }
    if let Some(draft) = &row.related_draft {
        parts.push(format!("{}: {draft}", chrome("Related draft", "Zugehöriger Entwurf", locale)));
    }
    parts.push(if row.products == 1 { count(locale, 1, "product", "Produkt") } else { count(locale, row.products, "products", "Produkte") });
    parts.join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheet_detail_distinguishes_project_and_related_draft() {
        for locale in [Locale::En, Locale::De] {
            let mut row = SheetRow { id: 34, title: String::new(), status: projection::status_term(semio_s_artifact_norm_vdi3805_model::SchemaStatus::Project, locale), domains: String::new(), edition: None, related_draft: None, products: 0, first_product: None };
            let project = detail(&row, locale);
            assert!(!project.contains("edition") && !project.contains("Ausgabe"));
            row.edition = Some("2011-11".into());
            row.related_draft = Some("2022-11".into());
            let published = detail(&row, locale);
            assert!(published.contains("2011-11") && published.contains("2022-11"));
            assert!(published.contains(chrome("Related draft", "Zugehöriger Entwurf", locale)));
        }
    }
}

fn summary(rows: &[SheetRow], focus: &projection::Focus, locale: Locale) -> String {
    let held = rows.iter().filter(|row| row.products > 0).count();
    let products: usize = rows.iter().map(|row| row.products).sum();
    let selected = focus.sheet.and_then(|id| rows.iter().find(|row| row.id == id)).map_or_else(|| "–".to_owned(), |row| row.title.clone());
    if locale == Locale::De {
        format!("{} Blätter, davon {held} mit Katalogprodukten, {products} Produkte. Gewähltes Blatt: {selected}.", rows.len())
    } else {
        format!("{} sheets, {held} of them with catalogue products, {products} products. Selected sheet: {selected}.", rows.len())
    }
}

fn row_of(ns: &str, row: &SheetRow, focus: &projection::Focus, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    match &row.first_product {
        Some(product) => pick_row(semio_s_artifact_norm_vdi3805_scene::PRODUCTS, product, &row.title, Some(detail(row, locale)), focus.sheet == Some(row.id)),
        None => info_row(&format!("{ns}.sheet.{}", row.id), &row.title, Some(detail(row, locale))),
    }
}

/// 📚️ The body of the sheet selector.
pub fn render(context: &Context<'_, '_>) -> UiAssemblyResult<BuiltNode> {
    let ns = context.surface.body_key(SHEETS);
    let locale = context.locale;
    let rows = projection::sheet_rows(context.document, locale);
    let focus = projection::focus(context.document, &picked_ids(context.picked));
    let mut panel = Panel::new(&ns, context.windows, context.surface.controller(), DOMAIN)?.fixed(&format!("{ns}.text"), &chrome("Text alternative", "Textalternative", locale), true, vec![info_row(&format!("{ns}.text.summary"), &summary(&rows, &focus, locale), None)?])?;
    if context.surface.editable() {
        let add = action_row(context.surface.controller(), &format!("{ns}.edit.add-product"), &chrome("Add a product to the catalogue", "Produkt zum Katalog hinzufügen", locale), None, "insertItem", vec![("path", ui_value_text("catalog.products")?), ("index", UiValue::Number(context.document.catalog.products.len() as f64))])?;
        panel = panel.fixed(&format!("{ns}.edit"), &chrome("Edit catalogue", "Katalog bearbeiten", locale), true, vec![add])?;
    }
    panel
        .windowed(&format!("{ns}.list"), &chrome("Sheets of VDI 3805 (Blätter)", "Blätter der VDI 3805", locale), true, &rows, &chrome("The registry holds no sheet.", "Das Verzeichnis enthält kein Blatt.", locale), |row| row_of(&ns, row, &focus, locale))?
        .windowed(&format!("{ns}.table"), &chrome("Table of the sheets", "Tabelle der Blätter", locale), false, &rows, &chrome("No rows.", "Keine Zeilen.", locale), |row| info_row(&format!("{ns}.table.{}", row.id), &row.title, Some(detail(row, locale))))?
        .build()
}
