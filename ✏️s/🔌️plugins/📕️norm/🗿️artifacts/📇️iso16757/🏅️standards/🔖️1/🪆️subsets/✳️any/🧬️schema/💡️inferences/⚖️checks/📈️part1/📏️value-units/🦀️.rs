//! 📏️ ISO 16757-1 entries and units of catalogue values: a value that is not entered stays open under its field name; a quantity or range whose factor to SI is not greater than 0 cannot be converted and fails under its field name.

use super::*;

/// 📚️ Every catalogue value of the document with the path it is edited at.
fn located_values(doc: &Iso16757Snapshot) -> Vec<(String, &CatalogueValue)> {
    let catalogue = &doc.catalogue;
    let mut values: Vec<(String, &CatalogueValue)> = Vec::new();
    for series in &catalogue.product_series {
        values.extend(series.shared_property_values.iter().map(|(id, value)| (format!("catalogue.productSeries[id={}].sharedPropertyValues.{id}", series.id), value)));
    }
    for product in &catalogue.products {
        let base = format!("catalogue.products[id={}]", product.id);
        for (domain, entry) in product.parameter_domains.iter().enumerate() {
            values.extend(entry.allowed_values.iter().enumerate().map(|(index, value)| (format!("{base}.parameterDomains[{domain}].allowedValues[{index}]"), value)));
            values.extend(entry.default_value.iter().map(|value| (format!("{base}.parameterDomains[{domain}].defaultValue"), value)));
        }
        values.extend(product.static_properties.iter().enumerate().map(|(index, property)| (format!("{base}.staticProperties[{index}].value"), &property.value)));
        for variant in &product.variants {
            let base = format!("{base}.variants[id={}]", variant.id);
            values.extend(variant.parameter_values.iter().map(|(id, value)| (format!("{base}.parameterValues.{id}"), value)));
            values.extend(variant.property_values.iter().enumerate().map(|(index, property)| (format!("{base}.propertyValues[{index}].value"), &property.value)));
        }
    }
    values.extend(doc.selection.constraints.iter().enumerate().map(|(index, constraint)| (format!("selection.constraints[{index}].value"), &constraint.value)));
    values.extend(doc.part_number_inputs.iter().map(|(id, value)| (format!("partNumberInputs.{id}"), value)));
    values
}

/// 📏️ Reports each value that is not entered and each factor to SI outside its schema bound, also inside lists.
pub(super) fn check_value_units(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    let mut pending = located_values(doc);
    pending.reverse();
    while let Some((path, value)) = pending.pop() {
        let nested = matches!(value, CatalogueValue::List { items } if !items.is_empty());
        if !nested && value_missing(value) {
            let field = subject(&path, path.clone(), "Catalogue value", "Katalogwert");
            report.push(open(format!("iso16757.1.6.valueEntry.{path}"), "1", "9.1", copy("Entry of a catalogue value", "Eingabe eines Katalogwerts"), &[field]));
        }
        let unit = match value {
            CatalogueValue::Quantity { unit, .. } | CatalogueValue::Range { unit: Some(unit), .. } => unit,
            CatalogueValue::List { items } => {
                pending.extend(items.iter().enumerate().rev().map(|(index, item)| (format!("{path}.items[{index}]"), item)));
                continue;
            }
            _ => continue,
        };
        if unit.si_factor.is_finite() && unit.si_factor > 0.0 {
            continue;
        }
        let field = subject(&path, format!("{path}.unit.siFactor"), "Factor to SI", "Umrechnungsfaktor zur SI-Einheit");
        report.push(fail(
            format!("iso16757.1.6.valueUnit.{path}"),
            "1",
            "9.1",
            field.clone(),
            copy("Factor to SI of a catalogue value", "Umrechnungsfaktor zur SI-Einheit eines Katalogwerts"),
            copy(
                format!("The factor to SI of unit '{}' is {}; it must be greater than 0.", unit.symbol, unit.si_factor),
                format!("Der Umrechnungsfaktor zur SI-Einheit der Einheit '{}' ist {}; er muss größer als 0 sein.", unit.symbol, semio_s_plugin_norm_compliance::german_number(unit.si_factor)),
            ),
            vec![Remedy {
                target: field,
                current: q_dim(unit.si_factor),
                required: q_dim(1.0),
                bound: RemedyBound::OneOf,
                options: Vec::new(),
                action: copy("Enter a factor to SI greater than 0.", "Einen Umrechnungsfaktor zur SI-Einheit größer als 0 eingeben."),
                applicable: false,
            }],
        ));
    }
}
