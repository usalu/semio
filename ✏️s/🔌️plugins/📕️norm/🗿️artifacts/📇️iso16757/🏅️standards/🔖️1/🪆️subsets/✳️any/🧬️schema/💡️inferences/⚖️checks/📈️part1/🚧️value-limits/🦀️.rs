//! 🚧️ ISO 16757-1 property values against the limits and allowed values of their dictionary property, compared in the unit of the dictionary.

use super::*;
use semio_s_artifact_norm_iso16757_model::part_4::{DictionaryProperty, ValueConstraint};
use semio_s_artifact_norm_iso16757_model::DimensionSignature;
use semio_s_plugin_norm_compliance::{german_number, CheckResult};

/// 🎯️ Relative round-off of a converted number.
const ROUND_OFF: f64 = 1e-9;
/// 🚧️ The largest factor between two units our model converts, and its inverse the smallest.
const MAX_UNIT_FACTOR: f64 = 1e30;

/// 📍️ One recorded property value: its scope in the row id, its place in both languages, its owner, definition and path.
pub(super) struct Recorded<'a> {
    pub scope: String,
    pub place: LocalizedCopy,
    pub owner: SubjectRef,
    pub definition_id: &'a str,
    pub path: String,
    pub value: &'a CatalogueValue,
}

/// 📚️ The property values of every series, product and variant. A property that one owner records again, or a variant id that another product uses too, adds its path to the scope, so every row keeps an id of its own.
pub(super) fn recorded_values(catalogue: &Catalogue) -> Vec<Recorded<'_>> {
    let mut found = Vec::new();
    for series in &catalogue.product_series {
        let base = format!("catalogue.productSeries[id={}]", series.id);
        found.extend(series.shared_property_values.iter().map(|(id, value)| Recorded {
            scope: format!("series:{}", series.id),
            place: copy(format!("series '{}'", series.id), format!("Serie '{}'", series.id)),
            owner: subject(&series.id, base.clone(), &series.names.preferred.text, &series.names.preferred.text),
            definition_id: id,
            path: format!("{base}.sharedPropertyValues.{id}"),
            value,
        }));
    }
    for product in &catalogue.products {
        let base = format!("catalogue.products[id={}]", product.id);
        let owner = subject(&product.id, base.clone(), &product.names.preferred.text, &product.names.preferred.text);
        found.extend(product.static_properties.iter().enumerate().map(|(index, entry)| Recorded {
            scope: format!("product:{}", product.id),
            place: copy(format!("product '{}'", product.id), format!("Produkt '{}'", product.id)),
            owner: owner.clone(),
            definition_id: &entry.definition_id,
            path: format!("{base}.staticProperties[{index}].value"),
            value: &entry.value,
        }));
        for variant in &product.variants {
            found.extend(variant.property_values.iter().enumerate().map(|(index, entry)| Recorded {
                scope: format!("variant:{}", variant.id),
                place: copy(format!("variant '{}'", variant.id), format!("Variante '{}'", variant.id)),
                owner: owner.clone(),
                definition_id: &entry.definition_id,
                path: format!("{base}.variants[id={}].propertyValues[{index}].value", variant.id),
                value: &entry.value,
            }));
        }
    }
    let mut recorded = std::collections::HashMap::<(String, &str), usize>::new();
    for entry in &found {
        *recorded.entry((entry.scope.clone(), entry.definition_id)).or_default() += 1;
    }
    for entry in &mut found {
        if recorded[&(entry.scope.clone(), entry.definition_id)] > 1 {
            entry.scope = format!("{}@{}", entry.scope, entry.path);
        }
    }
    found
}

fn leaves<'a>(path: &str, value: &'a CatalogueValue) -> Vec<(String, &'a CatalogueValue)> {
    let (mut found, mut pending) = (Vec::new(), vec![(path.to_owned(), value)]);
    while let Some((path, value)) = pending.pop() {
        match value {
            CatalogueValue::List { items } => pending.extend(items.iter().enumerate().rev().map(|(index, item)| (format!("{path}.items[{index}]"), item))),
            _ => found.push((path, value)),
        }
    }
    found
}

/// 🔁️ What a number of `value` is multiplied with to stand in the unit of the dictionary; nothing if the units cannot be converted.
fn factor(value: &CatalogueValue, definition: &PropertyDefinition, dictionary: &DictionaryProperty) -> Option<f64> {
    let unit = match value {
        CatalogueValue::Quantity { unit, .. } | CatalogueValue::Range { unit: Some(unit), .. } => Some(unit),
        CatalogueValue::Decimal { .. } | CatalogueValue::Integer { .. } | CatalogueValue::Range { .. } => definition.unit.as_ref(),
        _ => None,
    };
    let (Some(own), Some(common)) = (unit, dictionary.unit.as_ref()) else { return Some(1.0) };
    if own == common {
        return Some(1.0);
    }
    let measured = [own, common].iter().all(|unit| unit.si_factor.is_finite() && unit.si_factor > 0.0);
    let scales = own.dimension == DimensionSignature::TEMPERATURE && own.symbol.trim() != common.symbol.trim();
    (own.dimension == common.dimension && measured && !scales).then(|| own.si_factor / common.si_factor).filter(|factor| (MAX_UNIT_FACTOR.recip()..=MAX_UNIT_FACTOR).contains(factor))
}

fn tidy(number: f64) -> f64 {
    format!("{number:.11e}").parse().unwrap_or(number)
}

fn text(value: &CatalogueValue) -> Option<&str> {
    match value {
        CatalogueValue::Text { value } | CatalogueValue::Identifier { value } | CatalogueValue::Enumeration { value } | CatalogueValue::Controlled { value, .. } => Some(value),
        _ => None,
    }
}

/// ⚖️ The rows of one value that breaks a limit, each kind of limit once, or the open row of units that cannot be compared.
pub(super) fn limit_rows(at: &Recorded<'_>, definition: &PropertyDefinition, dictionary: &DictionaryProperty) -> Result<Vec<CheckResult>, CheckResult> {
    let (mut rows, mut reported) = (Vec::new(), BTreeSet::new());
    let limited = |constraint: &&ValueConstraint| constraint.min.is_some() || constraint.max.is_some() || constraint.allowed_values.iter().any(|value| !value.trim().is_empty());
    let bound = |pick: fn(&ValueConstraint) -> Option<f64>, strict: fn(f64, f64) -> f64| dictionary.value_constraints.iter().filter_map(pick).reduce(strict);
    let (lowest, highest) = (bound(|constraint| constraint.min, f64::max), bound(|constraint| constraint.max, f64::min));
    let fits = |value: &CatalogueValue, option: &str| {
        let number = option.trim().parse::<f64>().ok().filter(|number| number.is_finite());
        let writable = match value {
            CatalogueValue::Integer { .. } => number.is_some_and(|number| number.fract() == 0.0),
            CatalogueValue::Decimal { .. } | CatalogueValue::Quantity { .. } => number.is_some(),
            _ => true,
        };
        writable && number.is_none_or(|number| lowest.is_none_or(|low| number >= low) && highest.is_none_or(|high| number <= high))
            && dictionary.value_constraints.iter().all(|constraint| constraint.allowed_values.iter().all(|value| value.trim().is_empty()) || constraint.allowed_values.iter().any(|value| value == option))
    };
    for constraint in dictionary.value_constraints.iter().filter(limited) {
        for (path, value) in leaves(&at.path, at.value) {
            let Some(factor) = factor(value, definition, dictionary) else {
                let field = subject(&definition.id, format!("catalogue.propertyDefinitions[id={}].unit", definition.id), "Unit that converts to the unit of the dictionary", "Einheit, die sich in die Einheit des Wörterbuchs umrechnen lässt");
                return Err(open(format!("iso16757.1.5.3.values.{}.{}", at.scope, at.definition_id), "1", "9.1", copy("Property value conformance", "Eigenschaftswert-Konformität"), &[field]));
            };
            let converted = |number: f64| if factor == 1.0 { number } else { tidy(number * factor) };
            let entry = |tail: &str| subject(&at.owner.entity_id, format!("{path}.{tail}"), format!("Value of property '{}'", at.definition_id), format!("Wert der Eigenschaft '{}'", at.definition_id));
            let ends = match value {
                CatalogueValue::Range { min, max, .. } => Some([("min", *min), ("max", *max)]),
                _ => value_as_f64(value).map(|number| [("value", number); 2]),
            };
            if let Some([low, high]) = ends {
                for (kind, (tail, entered), limit) in [("min", low, constraint.min), ("max", high, constraint.max)] {
                    let Some(limit) = limit else { continue };
                    let (number, slack) = (converted(entered), if factor == 1.0 { 0.0 } else { limit.abs() * ROUND_OFF });
                    let below = kind == "min";
                    if (if below { number >= limit - slack } else { number <= limit + slack }) || !reported.insert(kind) {
                        continue;
                    }
                    let strictest = if below { lowest } else { highest }.unwrap_or(limit);
                    let required = if factor == 1.0 { strictest } else { tidy(strictest / factor) };
                    let required = match value {
                        CatalogueValue::Integer { .. } if below => required.ceil(),
                        CatalogueValue::Integer { .. } => required.floor(),
                        _ => required,
                    };
                    rows.push(limit_row(at, kind, number, limit, entry(tail), entered, required));
                }
            }
            let allowed: Vec<&String> = constraint.allowed_values.iter().filter(|value| !value.trim().is_empty()).collect();
            let number = value_as_f64(value).map(converted);
            let shown = number.map(|number| number.to_string()).or_else(|| text(value).map(str::to_owned));
            let Some(shown) = shown.filter(|_| !allowed.is_empty()) else { continue };
            let equals = |option: &str| option == shown || number.zip(option.trim().parse::<f64>().ok()).is_some_and(|(number, option)| (number - option).abs() <= ROUND_OFF * option.abs());
            if allowed.iter().any(|option| equals(option)) || !reported.insert("enum") {
                continue;
            }
            let options: Vec<String> = if factor == 1.0 { allowed.iter().filter(|option| fits(value, option)).map(|option| (*option).clone()).collect() } else { Vec::new() };
            let id = at.definition_id;
            rows.push(fail(
                format!("iso16757.1.5.3.enum.{}.{id}", at.scope),
                "1",
                "9.1",
                at.owner.clone(),
                copy("Property allowed values", "Zulässige Eigenschaftswerte"),
                copy(
                    format!("Value '{shown}' of property '{id}' on {} is not in the allowed list {}.", at.place.en, quoted(&allowed)),
                    format!("Wert '{shown}' der Eigenschaft '{id}' bei {} steht nicht in der zulässigen Liste {}.", at.place.de, quoted(&allowed)),
                ),
                vec![Remedy::one_of(
                    entry("value"),
                    options,
                    copy(format!("Set property '{id}' on {} to one of {}.", at.place.en, quoted(&allowed)), format!("Eigenschaft '{id}' bei {} auf einen der Werte {} setzen.", at.place.de, quoted(&allowed))),
                )],
            ));
        }
    }
    Ok(rows)
}

fn limit_row(at: &Recorded<'_>, kind: &str, number: f64, limit: f64, field: SubjectRef, entered: f64, required: f64) -> CheckResult {
    let (id, on, bei) = (at.definition_id, &at.place.en, &at.place.de);
    let amount = |value: f64| Quantity::new(QuantityKind::Dimensionless, value);
    let (title, explanation, remedy) = if kind == "min" {
        (
            copy("Property value minimum", "Eigenschaftswert-Minimum"),
            copy(format!("Value {number} of property '{id}' on {on} is below minimum {limit}."), format!("Wert {} der Eigenschaft '{id}' bei {bei} liegt unter Minimum {}.", german_number(number), german_number(limit))),
            Remedy::at_least(field, amount(entered), amount(required), copy(format!("Increase property '{id}' on {on} from {entered} to at least {required}."), format!("Eigenschaft '{id}' bei {bei} von {} auf mindestens {} erhöhen.", german_number(entered), german_number(required)))),
        )
    } else {
        (
            copy("Property value maximum", "Eigenschaftswert-Maximum"),
            copy(format!("Value {number} of property '{id}' on {on} exceeds maximum {limit}."), format!("Wert {} der Eigenschaft '{id}' bei {bei} überschreitet Maximum {}.", german_number(number), german_number(limit))),
            Remedy::at_most(field, amount(entered), amount(required), copy(format!("Reduce property '{id}' on {on} from {entered} to at most {required}."), format!("Eigenschaft '{id}' bei {bei} von {} auf höchstens {} verringern.", german_number(entered), german_number(required)))),
        )
    };
    assess(format!("iso16757.1.5.3.{kind}.{}.{id}", at.scope), "1", "9.1", at.owner.clone(), title, explanation, CheckStatus::Fail, amount(number), amount(limit), vec![remedy])
}
