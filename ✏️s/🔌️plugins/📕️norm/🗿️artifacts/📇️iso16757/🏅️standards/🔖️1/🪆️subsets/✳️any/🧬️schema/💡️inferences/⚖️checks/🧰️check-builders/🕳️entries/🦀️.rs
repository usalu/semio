//! 🕳️ Missing entries of the ISO 16757 checks: a row that needs an entry stays open under the name of the field; a missing entry never passes it.

use crate::copy;
use semio_s_artifact_norm_iso16757_model::{CatalogueUnit, CatalogueValue, DimensionSignature, NullState};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Remedy, SubjectRef};

/// 📏️ Unit symbols that measure a physical dimension, so four exponents of 0 are not entered.
pub const DIMENSIONED_SYMBOLS: &[&str] = &["m", "mm", "cm", "m2", "m²", "m3", "m³", "l", "kg", "g", "s", "min", "h", "K", "°C", "Pa", "kPa", "bar", "N", "J", "kWh", "W", "kW", "m3/h", "m³/h", "l/s"];

const NAMED_FIELDS: usize = 8;

/// 🏷️ A field as a sentence names it: its label, the entry it belongs to where the label does not name it, and its places in lists without identifiers, never its path.
pub fn named(field: &SubjectRef) -> LocalizedCopy {
    let path = field.path.as_str();
    let entity = field.entity_id.as_str();
    let object = path.strip_prefix("geometry.objects.").map(|rest| if !entity.is_empty() && rest.starts_with(entity) { entity } else { rest.split('.').next().unwrap_or_default() });
    let owner = path.rsplit_once("[id=").and_then(|(_, rest)| rest.split(']').next()).or(object).unwrap_or_default();
    let places = path.split('[').skip(1).filter_map(|rest| rest.split(']').next()?.parse::<usize>().ok()).map(|index| (index + 1).to_string()).collect::<Vec<_>>().join("/");
    let tell = |label: &str, number: &str| {
        let owner = (!owner.trim().is_empty() && !label.contains(owner)).then(|| format!("'{owner}'"));
        let details: Vec<String> = owner.into_iter().chain((!places.is_empty()).then(|| format!("{number} {places}"))).collect();
        if details.is_empty() { label.to_owned() } else { format!("{label} ({})", details.join(", ")) }
    };
    copy(tell(&field.label.en, "no."), tell(&field.label.de, "Nr."))
}

fn undecided(id: String, part: &str, section: &str, title: LocalizedCopy, fields: &[SubjectRef], lead: LocalizedCopy, reason: LocalizedCopy) -> CheckResult {
    let more = fields.len().saturating_sub(NAMED_FIELDS);
    let shown: Vec<LocalizedCopy> = fields.iter().take(NAMED_FIELDS).map(named).collect();
    let names = |label: fn(&LocalizedCopy) -> &str, tail: &str| {
        let named = shown.iter().map(label).collect::<Vec<_>>().join(", ");
        if more == 0 { named } else { format!("{named} {tail}") }
    };
    let explanation = copy(
        format!("{}: {}. {}", lead.en, names(|label| &label.en, &format!("and {more} more")), reason.en),
        format!("{}: {}. {}", lead.de, names(|label| &label.de, &format!("und {more} weitere")), reason.de),
    );
    let subject = fields.first().cloned().unwrap_or_else(crate::catalogue_subject);
    let check = CheckResult::assess(id, crate::part_label(part), ClauseId::new("ISO 16757", part, section), subject, title).evidence_only(CheckStatus::UnverifiedBasis).explanation(explanation).annex(AnnexChoice::En);
    fields
        .iter()
        .take(NAMED_FIELDS)
        .zip(&shown)
        .fold(check, |check, (field, name)| check.remedy(Remedy::advisory(field.clone(), copy(format!("Enter: {}.", name.en), format!("Eingeben: {}.", name.de)))))
        .build()
}

/// 🕳️ A row that is neither passed nor failed because `fields` are not entered.
pub fn open(id: impl Into<String>, part: &str, section: &str, title: LocalizedCopy, fields: &[SubjectRef]) -> CheckResult {
    undecided(
        id.into(),
        part,
        section,
        title,
        fields,
        copy("Missing entry", "Fehlende Eingabe"),
        copy("The check cannot be made without it, so it is neither passed nor failed.", "Ohne sie ist die Prüfung nicht möglich, sie gilt weder als erfüllt noch als nicht erfüllt."),
    )
}

/// 0️⃣ A row that is neither passed nor failed because `fields` are 0 and 0 may be meant or forgotten.
pub fn confirm(id: impl Into<String>, part: &str, section: &str, title: LocalizedCopy, fields: &[SubjectRef]) -> CheckResult {
    undecided(
        id.into(),
        part,
        section,
        title,
        fields,
        copy("Entered as 0", "Als 0 eingegeben"),
        copy("Zero may be meant or may be a forgotten entry, so the check is neither passed nor failed.", "Null kann gemeint oder eine vergessene Eingabe sein, die Prüfung gilt weder als erfüllt noch als nicht erfüllt."),
    )
}

/// 🕳️ Whether a value holds no entry: blank text, an unknown or unavailable state, a range from 0 to 0, an empty list or a list with such an item. "Not applicable" is an entry.
pub fn value_missing(value: &CatalogueValue) -> bool {
    match value {
        CatalogueValue::Text { value } | CatalogueValue::Identifier { value } | CatalogueValue::Enumeration { value } | CatalogueValue::Controlled { value, .. } | CatalogueValue::Reference { target_id: value } => value.trim().is_empty(),
        CatalogueValue::Null { state } => *state != NullState::NotApplicable,
        CatalogueValue::Range { min, max, .. } => *min == 0.0 && *max == 0.0,
        CatalogueValue::List { items } => items.is_empty() || items.iter().any(value_missing),
        CatalogueValue::Boolean { .. } | CatalogueValue::Integer { .. } | CatalogueValue::Decimal { .. } | CatalogueValue::Quantity { .. } => false,
    }
}

/// 0️⃣ Whether a value is the number 0, which a catalogue may mean.
pub fn value_zero(value: &CatalogueValue) -> bool {
    match value {
        CatalogueValue::Decimal { value } | CatalogueValue::Quantity { value, .. } => *value == 0.0,
        CatalogueValue::Integer { value } => *value == 0,
        _ => false,
    }
}

/// 🏷️ The label a legitimate 0 carries in the text of its row.
pub fn zero_note(zero: bool) -> LocalizedCopy {
    if zero { copy(" (0 = none)", " (0 = keine)") } else { copy("", "") }
}

/// 📏️ Whether a unit has a dimensioned symbol but no exponent.
pub fn dimension_missing(unit: &CatalogueUnit) -> bool {
    unit.dimension == DimensionSignature::DIMENSIONLESS && DIMENSIONED_SYMBOLS.contains(&unit.symbol.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_entry_is_told_from_a_zero() {
        let text = |value: &str| CatalogueValue::Text { value: value.into() };
        let zero = CatalogueValue::Decimal { value: 0.0 };
        assert!(value_missing(&text(" ")) && !value_missing(&text("0")));
        assert!(value_missing(&CatalogueValue::Null { state: NullState::Unknown }) && !value_missing(&CatalogueValue::Null { state: NullState::NotApplicable }));
        assert!(!value_missing(&zero) && value_zero(&zero));
        assert!(value_missing(&CatalogueValue::List { items: vec![zero, text("")] }));
        let unit = |symbol: &str| CatalogueUnit { symbol: symbol.into(), dimension: DimensionSignature::DIMENSIONLESS, si_factor: 1.0 };
        assert!(dimension_missing(&unit("mm")) && !dimension_missing(&unit("-")));
    }

    #[test]
    fn a_field_is_named_by_its_label_and_its_entry() {
        let name = |entity: &str, path: &str, label: &str| named(&SubjectRef::new(entity, path, copy(label, label)));
        for (entity, path, label, en, de) in [
            ("variant-50", "catalogue.products[id=product-cv].variants[id=variant-50].propertyValues[3].value", "Value of 'dn'", "Value of 'dn' ('variant-50', no. 4)", "Value of 'dn' ('variant-50', Nr. 4)"),
            ("geom.valve", "geometry.objects.geom.valve.shape.children[0].children[1].parameters.width", "Width", "Width ('geom.valve', no. 1/2)", "Width ('geom.valve', Nr. 1/2)"),
            ("other", "geometry.objects.geom-2.parameterBindings", "Bindings", "Bindings ('geom-2')", "Bindings ('geom-2')"),
            ("partNumber", "partNumberInputs.dn", "Input 'dn'", "Input 'dn'", "Input 'dn'"),
        ] {
            assert_eq!(name(entity, path, label), copy(en, de));
        }
    }

    #[test]
    fn an_open_row_names_its_fields_and_is_neither_passed_nor_failed() {
        let fields: Vec<SubjectRef> = (0..10).map(|index| SubjectRef::new("a", format!("list[{index}]"), copy("Entry", "Eintrag"))).collect();
        let row = open("x", "1", "3.1", copy("Row", "Zeile"), &fields);
        assert_eq!(row.status, CheckStatus::UnverifiedBasis);
        assert_eq!(row.subject.path, "list[0]");
        assert!(row.explanation.en.contains("Entry (no. 8)") && row.explanation.de.contains("Eintrag (Nr. 8)") && !row.explanation.en.contains("list[") && row.explanation.en.contains("and 2 more") && row.explanation.de.contains("und 2 weitere"));
        assert!(row.remedies.iter().all(|remedy| !remedy.applicable));
    }
}
