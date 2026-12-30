//! 🧾️ ISO 16757 property sheet: the properties of the selected product as the class of its series names them (required first), with kind, unit and the value of every variant; the editor renames the product and sets the selection request of the catalogue.

use super::super::projection::{self, PropertyRow};
use super::super::{info_row, pick_row, Context, DOMAIN, SHEET};
use semio_plugin::{BuiltNode, UiAssemblyResult, UiValue};
use semio_s_plugin_norm_app_surface::handcrafted_panels::{action_row, text_input_row, Panel};
use semio_s_plugin_norm_app_surface::{chrome, ui_value_text};

fn property_label(row: &PropertyRow, context: &Context<'_, '_>) -> String {
    let unit = if row.unit.is_empty() { String::new() } else { format!(" [{}]", row.unit) };
    format!("{}{unit}", row.name)
}

fn property_description(row: &PropertyRow, context: &Context<'_, '_>) -> String {
    let requirement = if row.required { chrome("required", "Pflicht", context.locale) } else { chrome("optional", "optional", context.locale) };
    let values = row.values.iter().map(|(variant, value)| format!("{variant}: {value}")).collect::<Vec<_>>().join(" · ");
    format!("{requirement}, {} · {values}", if row.kind.is_empty() { "–" } else { row.kind })
}

fn product_rows(context: &Context<'_, '_>, product_id: &str, ns: &str) -> UiAssemblyResult<Vec<BuiltNode>> {
    let catalogue = &context.document.catalogue;
    let locale = context.locale;
    let Some(product) = catalogue.products.iter().find(|product| product.id == product_id) else { return Ok(Vec::new()) };
    let series = catalogue.product_series.iter().find(|series| series.id == product.series_id);
    let class = series.and_then(|series| catalogue.product_classes.iter().find(|class| class.id == series.class_id));
    let name = projection::name_of(&product.names, locale);
    let mut rows = vec![info_row(&format!("{ns}.product"), &format!("{}: {name}", chrome("Product", "Produkt", locale)), Some(format!("{} · {}", product.id, projection::counted(product.variants.len(), ("variant", "Variante"), ("variants", "Varianten"), locale))))?];
    rows.push(info_row(&format!("{ns}.series"), &format!("{}: {}", chrome("Series", "Serie", locale), series.map_or_else(|| "–".to_owned(), |series| projection::name_of(&series.names, locale))), None)?);
    rows.push(info_row(&format!("{ns}.class"), &format!("{}: {}", chrome("Product class", "Produktklasse", locale), class.map_or_else(|| "–".to_owned(), |class| projection::name_of(&class.names, locale))), None)?);
    if context.surface.editable() && projection::selector_safe(&product.id) {
        let (shown, field) = projection::shown_name(&product.names, locale);
        rows.push(text_input_row(context.surface.controller(), &format!("{ns}.rename"), &chrome("Name of the product", "Name des Produkts", locale), shown, &format!("catalogue.products[id={}].names.{field}", product.id))?);
    }
    if let Some(evidence) = product.type5.as_ref() {
        rows.push(info_row(&format!("{ns}.type5"), &chrome("Type 5 geometry ID", "Typ-5-Geometrie-ID", locale), Some(evidence.geometry_id.clone()))?);
    }
    Ok(rows)
}

fn selection_rows(context: &Context<'_, '_>, product_id: &str, ns: &str) -> UiAssemblyResult<Vec<BuiltNode>> {
    let catalogue = &context.document.catalogue;
    let locale = context.locale;
    let request = &context.document.selection;
    let mut rows = vec![info_row(&format!("{ns}.current"), &format!("{}: {} · {}: {}", chrome("Class", "Klasse", locale), if request.class_id.is_empty() { "–" } else { &request.class_id }, chrome("Series", "Serie", locale), request.series_id.as_deref().unwrap_or("–")), Some(projection::counted(request.constraints.len(), ("condition", "Bedingung"), ("conditions", "Bedingungen"), locale)))?];
    let series = catalogue.products.iter().find(|product| product.id == product_id).and_then(|product| catalogue.product_series.iter().find(|series| series.id == product.series_id));
    if let Some(series) = series.filter(|series| context.surface.editable() && projection::selector_safe(&series.id)) {
        let text = |text: &str| -> UiAssemblyResult<UiValue> { ui_value_text(text) };
        if request.class_id != series.class_id {
            rows.push(action_row(context.surface.controller(), &format!("{ns}.use-class"), &format!("{}: {}", chrome("Select this class", "Diese Klasse wählen", locale), series.class_id), None, "setField", vec![("path", text("selection.classId")?), ("value", text(&series.class_id)?)])?);
        }
        if request.series_id.as_deref() != Some(series.id.as_str()) {
            rows.push(action_row(context.surface.controller(), &format!("{ns}.use-series"), &format!("{}: {}", chrome("Select this series", "Diese Serie wählen", locale), series.id), None, "setField", vec![("path", text("selection.seriesId")?), ("value", text(&series.id)?)])?);
        }
    }
    Ok(rows)
}

/// 🧾️ The body of the property sheet.
pub fn render(context: &Context<'_, '_>) -> UiAssemblyResult<BuiltNode> {
    let ns = context.surface.body_key(SHEET);
    let locale = context.locale;
    let focus = projection::focus_from_picks(context.document, context.picked);
    let Some(product_id) = focus.product else {
        return Panel::new(&ns, context.windows, context.surface.controller(), DOMAIN)?.fixed(&format!("{ns}.empty"), &chrome("Property sheet", "Merkmalsblatt", locale), true, vec![info_row(&format!("{ns}.empty.hint"), &chrome("The catalogue holds no product yet.", "Der Katalog enthält noch kein Produkt.", locale), None)?])?.build();
    };
    let rows = projection::property_rows(context.document, &product_id, locale);
    let header = format!("{} · {} · {} · {}", chrome("Property", "Merkmal", locale), chrome("Unit", "Einheit", locale), chrome("Requirement and kind", "Anforderung und Art", locale), chrome("Value per variant", "Wert je Variante", locale));
    let mut panel = Panel::new(&ns, context.windows, context.surface.controller(), DOMAIN)?.fixed(&format!("{ns}.product-section"), &chrome("Product", "Produkt", locale), true, product_rows(context, &product_id, &format!("{ns}.product-section"))?)?;
    panel = panel.fixed(&format!("{ns}.selection"), &chrome("Selection request", "Auswahlauftrag", locale), true, selection_rows(context, &product_id, &format!("{ns}.selection"))?)?;
    let constraints: Vec<_> = context.document.selection.constraints.iter().enumerate().collect();
    panel = panel.windowed(&format!("{ns}.constraints"), &chrome("Selection conditions", "Auswahlbedingungen", locale), true, &constraints, &chrome("No conditions", "Keine Bedingungen", locale), |(index, condition)| {
        use semio_s_artifact_norm_iso16757_model::part_1::ConstraintOperator;
        let operator = match condition.operator {
            ConstraintOperator::Equal => chrome("equals", "gleich", locale),
            ConstraintOperator::NotEqual => chrome("does not equal", "ungleich", locale),
            ConstraintOperator::LessThan => chrome("less than", "kleiner als", locale),
            ConstraintOperator::GreaterThan => chrome("greater than", "größer als", locale),
            ConstraintOperator::InRange => chrome("in range", "im Bereich", locale),
        };
        let key = format!("{ns}.constraint.{index}");
        let value = projection::value_text(&condition.value, locale);
        if context.surface.editable() && !condition.id.is_empty() && context.document.selection.constraints.iter().filter(|row| row.id == condition.id).take(2).count() == 1 {
            let action = chrome("Remove condition", "Bedingung entfernen", locale);
            let label = format!("{action} · {} · {operator} {value}", condition.property_id);
            action_row(context.surface.controller(), &key, &label, Some(condition.id.clone()), "removeItem", vec![
                ("path", ui_value_text(&format!("selection.constraints[id={}]", condition.id))?),
                ("index", UiValue::Number(0.0)),
            ])
        } else {
            info_row(&key, &condition.property_id, Some(format!("{operator} {value}")))
        }
    })?;
    if let Some(product) = context.document.catalogue.products.iter().find(|product| product.id == product_id).filter(|product| !product.variants.is_empty()) {
        let collection = projection::type5_variant_collection(&product.id);
        let selected = projection::picked_type5_variant(context.document, context.picked).map(|(_, variant)| variant.id.as_str());
        panel = panel.fixed(&format!("{ns}.type5-target"), &chrome("Type 5 target", "Ziel des Typ-5-Nachweises", locale), true, vec![
            pick_row("products", &product.id, &chrome("Product evidence", "Produktnachweis", locale), None, selected.is_none())?,
        ])?;
        panel = panel.windowed(&format!("{ns}.variants"), &chrome("Variant evidence", "Variantennachweise", locale), false, &product.variants, &chrome("No variants", "Keine Varianten", locale), |variant| {
            let geometry = variant.type5.as_ref().map(|evidence| evidence.geometry_id.clone());
            pick_row(&collection, &variant.id, &variant.id, geometry, selected == Some(variant.id.as_str()))
        })?;
    }
    panel
        .windowed(&format!("{ns}.properties"), &header, true, &rows, &chrome("This class names no properties.", "Diese Klasse nennt keine Merkmale.", locale), |row| info_row(&format!("{ns}.property.{}", row.id), &property_label(row, context), Some(property_description(row, context))))?
        .build()
}
