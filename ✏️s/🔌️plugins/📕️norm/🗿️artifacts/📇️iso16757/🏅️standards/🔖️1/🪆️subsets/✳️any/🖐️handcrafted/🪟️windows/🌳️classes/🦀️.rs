//! 🌳️ ISO 16757 class hierarchy browser: product groups, classes, series and products of the catalogue as one reading-order tree; a row selects the entity for the sheet, preview and ports, the editor adds the hierarchy edits (add class, remove class, rename product, use the class as the selection request).

use super::super::projection::{self, Entry, Kind};
use super::super::{info_row, pick_row, Context, DOMAIN};
use semio_plugin::{BuiltNode, UiAssemblyResult, UiValue};
use semio_s_plugin_norm_app_surface::handcrafted_panels::{action_row, text_input_row, Panel};
use semio_s_plugin_norm_app_surface::{chrome, ui_value_text};

fn indent(depth: usize) -> String {
    if depth <= 1 { String::new() } else { format!("{}└ ", "\u{2003}".repeat(depth - 2)) }
}

fn summary(context: &Context<'_, '_>, entries: &[Entry], focus: &projection::Focus) -> String {
    let count = |kind: Kind| entries.iter().filter(|entry| entry.kind == kind).count();
    let selected = focus.product.as_deref().and_then(|id| entries.iter().find(|entry| entry.id == id)).map_or_else(|| "–".to_owned(), |entry| entry.name.clone());
    let (g, c, s, p) = (count(Kind::Group), count(Kind::Class), count(Kind::Series), count(Kind::Product));
    let counts = [
        (g, ("product group", "Produktgruppe"), ("product groups", "Produktgruppen")),
        (c, ("product class", "Produktklasse"), ("product classes", "Produktklassen")),
        (s, ("series", "Serie"), ("series", "Serien")),
        (p, ("product", "Produkt"), ("products", "Produkte")),
    ];
    format!("{}. {}: {selected}.", counts.map(|(number, one, many)| projection::counted(number, one, many, context.locale)).join(", "), chrome("Selected product", "Gewähltes Produkt", context.locale))
}

fn entry_row(entry: &Entry, context: &Context<'_, '_>, focus: &projection::Focus) -> UiAssemblyResult<BuiltNode> {
    let selected = focus.product.as_deref() == Some(entry.id.as_str()) || focus.class.as_deref() == Some(entry.id.as_str());
    let level = chrome("level", "Ebene", context.locale);
    let description = format!("{}, {level} {}. {}", entry.kind.term(context.locale), entry.depth + 1, entry.detail);
    pick_row(entry.kind.collection(), &entry.id, &format!("{}{}", indent(entry.depth), entry.name), Some(description), selected)
}

fn edit_rows(context: &Context<'_, '_>, focus: &projection::Focus, ns: &str) -> UiAssemblyResult<Vec<BuiltNode>> {
    let controller = context.surface.controller();
    let locale = context.locale;
    let catalogue = &context.document.catalogue;
    let mut rows = Vec::new();
    if let Some(product) = focus.product.as_deref().and_then(|id| catalogue.products.iter().find(|product| product.id == id)).filter(|product| projection::selector_safe(&product.id)) {
        let (shown, field) = projection::shown_name(&product.names, locale);
        let label = format!("{}: {}", chrome("Rename product", "Produkt umbenennen", locale), product.id);
        rows.push(text_input_row(controller, &format!("{ns}.rename"), &label, shown, &format!("catalogue.products[id={}].names.{field}", product.id))?);
    }
    if let Some(class) = focus.class.as_deref().filter(|id| projection::selector_safe(id)) {
        let at = |text: &str| -> UiAssemblyResult<UiValue> { ui_value_text(text) };
        if context.document.selection.class_id != class {
            rows.push(action_row(controller, &format!("{ns}.use-class"), &format!("{}: {class}", chrome("Use class as selection request", "Klasse als Auswahlauftrag verwenden", locale)), None, "setField", vec![("path", at("selection.classId")?), ("value", at(class)?)])?);
        }
        rows.push(action_row(controller, &format!("{ns}.remove-class"), &format!("{}: {class}", chrome("Remove product class", "Produktklasse entfernen", locale)), None, "removeItem", vec![("path", at(&format!("catalogue.productClasses[id={class}]"))?), ("index", UiValue::Number(0.0))])?);
    }
    rows.push(action_row(controller, &format!("{ns}.add-class"), &chrome("Add product class", "Produktklasse hinzufügen", locale), None, "insertItem", vec![("path", ui_value_text("catalogue.productClasses")?), ("index", UiValue::Number(catalogue.product_classes.len() as f64))])?);
    Ok(rows)
}

/// 🌳️ The body of the class hierarchy browser.
pub fn render(context: &Context<'_, '_>) -> UiAssemblyResult<BuiltNode> {
    let ns = context.surface.body_key(super::super::CLASSES);
    let locale = context.locale;
    let entries = projection::hierarchy(context.document, locale);
    let focus = projection::focus_from_picks(context.document, context.picked);
    let heading = chrome("Text alternative", "Textalternative", locale);
    let mut panel = Panel::new(&ns, context.windows, context.surface.controller(), DOMAIN)?.fixed(&format!("{ns}.text"), &heading, true, vec![info_row(&format!("{ns}.text.summary"), &summary(context, &entries, &focus), None)?])?;
    let manufacturer = &context.document.catalogue.manufacturer;
    let rows = if context.surface.editable() {
        vec![
            text_input_row(context.surface.controller(), &format!("{ns}.manufacturer.id"), &chrome("Manufacturer ID", "Hersteller-ID", locale), &manufacturer.id, "catalogue.manufacturer.id")?,
            text_input_row(context.surface.controller(), &format!("{ns}.manufacturer.name"), &chrome("Manufacturer name", "Herstellername", locale), &manufacturer.names.preferred.text, "catalogue.manufacturer.names.preferred.text")?,
        ]
    } else {
        vec![
            info_row(&format!("{ns}.manufacturer.id"), &chrome("Manufacturer ID", "Hersteller-ID", locale), Some(manufacturer.id.clone()))?,
            info_row(&format!("{ns}.manufacturer.name"), &chrome("Manufacturer name", "Herstellername", locale), Some(manufacturer.names.preferred.text.clone()))?,
        ]
    };
    panel = panel.fixed(&format!("{ns}.manufacturer"), &chrome("Manufacturer", "Hersteller", locale), true, rows)?;
    if context.surface.editable() {
        panel = panel.fixed(&format!("{ns}.edit"), &chrome("Edit hierarchy", "Hierarchie bearbeiten", locale), true, edit_rows(context, &focus, &format!("{ns}.edit"))?)?;
    }
    panel
        .windowed(&format!("{ns}.tree"), &chrome("Groups, classes, series and products", "Gruppen, Klassen, Serien und Produkte", locale), true, &entries, &chrome("No product classes yet.", "Noch keine Produktklassen.", locale), |entry| entry_row(entry, context, &focus))?
        .windowed(&format!("{ns}.table"), &chrome("Table of the hierarchy", "Tabelle der Hierarchie", locale), false, &entries, &chrome("No rows.", "Keine Zeilen.", locale), |entry| info_row(&format!("{ns}.table.{}.{}", entry.kind.collection(), entry.id), &format!("{} · {}", entry.kind.term(locale), entry.name), Some(format!("{} · {}", entry.id, entry.detail))))?
        .build()
}
