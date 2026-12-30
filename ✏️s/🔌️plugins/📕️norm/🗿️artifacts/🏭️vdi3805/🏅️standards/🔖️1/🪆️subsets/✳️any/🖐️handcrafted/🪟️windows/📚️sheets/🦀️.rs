//! 📚️ VDI 3805 sheet selector: Part 1 and the sheets (Blätter) 2 to 100 of the registry in order, each with its status, domain, edition and the number of catalogue products; a row selects its sheet for the attributes, matrix, curve and model, through its first product where it holds one; the editor adds a product to the selected sheet.

use super::super::projection::{self, SheetRow};
use super::super::{Context, DOMAIN, SHEETS};
use semio_plugin::{BuiltNode, UiAssemblyResult, UiValue};
use semio_s_artifact_norm_vdi3805_model::EditionProfileChoice;
use semio_s_plugin_norm_app_surface::handcrafted_panels::{action_row, info_row, pick_row, Panel};
use semio_s_plugin_norm_app_surface::{action_args_map, chrome, ui_value_text};
use semio_ui_locale::Locale;

fn products(locale: Locale, number: usize) -> String {
    projection::counted(locale, number, ("product", "products"), ("Produkt", "Produkte"))
}

fn detail(row: &SheetRow, locale: Locale) -> String {
    let mut parts = vec![row.status.to_owned(), row.domains.clone()];
    if let Some(edition) = &row.edition {
        parts.push(format!("{} {edition}", chrome("edition", "Ausgabe", locale)));
    }
    if let Some(draft) = &row.related_draft {
        parts.push(format!("{}: {draft}", chrome("Related draft", "Zugehöriger Entwurf", locale)));
    }
    parts.push(products(locale, row.products));
    parts.join(" · ")
}

fn summary(rows: &[SheetRow], focus: &projection::Focus, locale: Locale) -> String {
    let held = rows.iter().filter(|row| row.products > 0).count();
    let products = products(locale, rows.iter().map(|row| row.products).sum());
    let selected = focus.sheet.and_then(|id| rows.iter().find(|row| row.id == id)).map_or_else(|| "–".to_owned(), |row| row.title.clone());
    if locale == Locale::De {
        format!("{} Blätter, davon {held} mit Katalogprodukten, {products}. Gewähltes Blatt: {selected}.", rows.len())
    } else {
        format!("{} sheets, {held} of them with catalogue products, {products}. Selected sheet: {selected}.", rows.len())
    }
}

/// 📄️ The row of a sheet: it selects the first product of the sheet, or the sheet itself while it holds none.
pub fn row_of(row: &SheetRow, focus: &projection::Focus, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let id = projection::sheet_id(row.id);
    let (collection, id) = row.first_product.as_ref().map_or((projection::SHEET, &id), |product| (semio_s_artifact_norm_vdi3805_scene::PRODUCTS, product));
    pick_row(collection, id, &row.title, Some(detail(row, locale)), focus.sheet == Some(row.id))
}

/// ➕️ The action `label` that adds a product to `sheet`, or to the catalogue while no sheet is selected.
pub fn insert_row(context: &Context<'_, '_>, id: &str, label: &str, sheet: Option<u16>) -> UiAssemblyResult<BuiltNode> {
    let mut args = vec![("path", ui_value_text("catalog.products")?), ("index", UiValue::Number(context.document.catalog.products.len() as f64))];
    if let Some(sheet) = sheet {
        args.push(("value", action_args_map(vec![("sheet", UiValue::Number(f64::from(sheet)))])?));
    }
    action_row(context.surface.controller(), id, label, None, "insertItem", args)
}

/// ➕️ The insertion that names the sheet it adds a product to.
pub fn add_product_row(context: &Context<'_, '_>, id: &str, sheet: Option<&SheetRow>) -> UiAssemblyResult<BuiltNode> {
    let locale = context.locale;
    let label = match sheet {
        Some(row) => chrome(&format!("Add a product: {}", row.title), &format!("Produkt hinzufügen: {}", row.title), locale),
        None => chrome("Add a product to the catalogue", "Produkt zum Katalog hinzufügen", locale),
    };
    insert_row(context, id, &label, sheet.map(|row| row.id))
}

/// 🗓️ The edition profile the selected sheet is checked against, and the choices that set or clear it.
fn edition_rows(context: &Context<'_, '_>, ns: &str, sheet: u16) -> UiAssemblyResult<Vec<BuiltNode>> {
    let locale = context.locale;
    let held = context.document.edition_profile.get(&sheet.to_string()).copied();
    let name = |choice: Option<EditionProfileChoice>| match choice {
        Some(EditionProfileChoice::Current) => chrome("current edition", "aktuelle Ausgabe", locale),
        Some(EditionProfileChoice::Legacy) => chrome("previous edition", "vorherige Ausgabe", locale),
        None => chrome("not chosen", "nicht gewählt", locale),
    };
    let mut rows = vec![info_row(&format!("{ns}.edition"), &format!("{} {sheet}: {}", chrome("Edition of sheet", "Ausgabe von Blatt", locale), name(held)), None)?];
    for (token, choice, label) in [
        ("current", Some(EditionProfileChoice::Current), chrome("Check against the current edition", "Gegen die aktuelle Ausgabe prüfen", locale)),
        ("legacy", Some(EditionProfileChoice::Legacy), chrome("Check against the previous edition", "Gegen die vorherige Ausgabe prüfen", locale)),
        ("", None, chrome("Clear the edition choice", "Ausgabenwahl aufheben", locale)),
    ] {
        if choice != held {
            let id = format!("{ns}.edition.{}", if token.is_empty() { "clear" } else { token });
            rows.push(action_row(context.surface.controller(), &id, &label, None, "setField", vec![("path", ui_value_text(&format!("editionProfile.{sheet}"))?), ("value", ui_value_text(token)?)])?);
        }
    }
    Ok(rows)
}

/// 📚️ The body of the sheet selector.
pub fn render(context: &Context<'_, '_>) -> UiAssemblyResult<BuiltNode> {
    let ns = context.surface.body_key(SHEETS);
    let locale = context.locale;
    let rows = projection::sheet_rows(context.document, locale);
    let focus = projection::focus(context.document, context.picked);
    let mut panel = Panel::new(&ns, context.windows, context.surface.controller(), DOMAIN)?.fixed(&format!("{ns}.text"), &chrome("Text alternative", "Textalternative", locale), true, vec![info_row(&format!("{ns}.text.summary"), &summary(&rows, &focus, locale), None)?])?;
    if context.surface.editable() {
        let selected = rows.iter().find(|row| focus.sheet == Some(row.id));
        if selected.is_none_or(|row| row.admits_products) {
            let add = add_product_row(context, &format!("{ns}.edit.add-product"), selected)?;
            panel = panel.fixed(&format!("{ns}.edit"), &chrome("Edit catalogue", "Katalog bearbeiten", locale), true, vec![add])?;
        }
        if let Some(sheet) = focus.sheet {
            panel = panel.fixed(&format!("{ns}.editions"), &chrome("Edition profile", "Ausgabenprofil", locale), true, edition_rows(context, &ns, sheet)?)?;
        }
    }
    panel
        .windowed(&format!("{ns}.list"), &chrome("Sheets of VDI 3805 (Blätter)", "Blätter der VDI 3805", locale), true, &rows, &chrome("The registry holds no sheet.", "Das Verzeichnis enthält kein Blatt.", locale), |row| row_of(row, &focus, locale))?
        .windowed(&format!("{ns}.table"), &chrome("Table of the sheets", "Tabelle der Blätter", locale), false, &rows, &chrome("No rows.", "Keine Zeilen.", locale), |row| info_row(&format!("{ns}.table.{}", row.id), &row.title, Some(detail(row, locale))))?
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheet_detail_distinguishes_project_and_related_draft() {
        for locale in [Locale::En, Locale::De] {
            let mut row = SheetRow { id: 34, title: String::new(), status: projection::status_term(semio_s_artifact_norm_vdi3805_model::SchemaStatus::Project, locale), domains: String::new(), edition: None, related_draft: None, products: 0, first_product: None, admits_products: true };
            let project = detail(&row, locale);
            assert!(!project.contains("edition") && !project.contains("Ausgabe"));
            row.edition = Some("2011-11".into());
            row.related_draft = Some("2022-11".into());
            let published = detail(&row, locale);
            assert!(published.contains("2011-11") && published.contains("2022-11"));
            assert!(published.contains(&chrome("Related draft", "Zugehöriger Entwurf", locale)));
        }
    }
}
