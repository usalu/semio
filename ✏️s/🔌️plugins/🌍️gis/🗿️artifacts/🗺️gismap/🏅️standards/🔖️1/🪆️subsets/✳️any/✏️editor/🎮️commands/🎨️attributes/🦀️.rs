//! 🎨️ GIS 2D play app commands over feature attributes: select by attribute, colour by attribute, reset the style of the
//! selection and the view of the feature table.

use crate::editor::gis2d::geometry::{collection_members, vertices};
use crate::features::{changed_property_operation, data_entries, remove_property_operation, GIS_MAP_STYLE_KEYS};
use crate::standards::v1::subsets::any::schema::mutations::GisMapMutation;
use crate::tile_coordinates::gis_policy::gis_map_attribute_names;
use crate::{GisMapSnapshot, MapFeature};
use semio_framework_value::{DslValue, Number};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin, InteractionWrite, NoConfig, NoConfigMutation};
use semio_ui_locale::LocalizedLabel;

#[path = "🧮️classify/🦀️.rs"]
pub mod classify;
#[path = "📊️table/🦀️.rs"]
pub mod table;

use classify::{categories, class_of, equal_interval_thresholds, quantile_thresholds, ramp_color, Attribute, Operator, CATEGORY_COLORS, CLASSES};

/// 📏️ The most features one colouring or style reset writes, so that one step stays short.
pub const GIS_MAP_ATTRIBUTE_FEATURES: usize = 5_000;
/// ⚡️ The most attributes a context menu offers.
pub const GIS_MAP_QUICK_ATTRIBUTES: usize = 12;
/// 🕹️ The interaction domain and granularity of a feature selection.
const SELECTION: (&str, &str) = ("features", "feature");

/// 🔔️ The refusals of the attribute commands: code, English and German text.
const REFUSALS: [(&str, &str, &str); 7] = [
    ("gis.map.attribute-unknown", "No feature has an attribute with this name. Attribute names are the column headers of the feature table.", "Kein Objekt hat ein Attribut mit diesem Namen. Die Attributnamen stehen als Spaltenköpfe in der Objekttabelle."),
    ("gis.map.attribute-query-invalid", "This comparison is not complete: less and greater need a number, contains needs a text.", "Dieser Vergleich ist unvollständig: Kleiner und größer brauchen eine Zahl, Enthält braucht einen Text."),
    ("gis.map.attribute-not-numeric", "Classes need numbers, but this attribute also holds text. Colour it by categories instead.", "Klassen brauchen Zahlen, dieses Attribut enthält aber auch Text. Färbe es stattdessen nach Kategorien."),
    ("gis.map.attribute-categories-many", "This attribute has more than 8 different values, which colours cannot tell apart. Use classes for numbers, or select fewer features first.", "Dieses Attribut hat mehr als 8 verschiedene Werte, die sich farblich nicht unterscheiden lassen. Nutze Klassen für Zahlen oder wähle zuerst weniger Objekte aus."),
    ("gis.map.attribute-classes-invalid", "Choose categories, equal intervals or quantiles, with 2 to 9 classes.", "Wähle Kategorien, gleiche Intervalle oder Quantile mit 2 bis 9 Klassen."),
    ("gis.map.attribute-selection-empty", "Select the features whose style to reset first.", "Wähle zuerst die Objekte aus, deren Stil zurückgesetzt werden soll."),
    ("gis.map.attribute-too-large", "This would change more than 5,000 features at once. Select fewer features first.", "Damit würden mehr als 5.000 Objekte auf einmal geändert. Wähle zuerst weniger Objekte aus."),
];

/// 🔔️ The bilingual notices of the attribute refusals.
pub fn fault_notices() -> impl Iterator<Item = (&'static str, LocalizedLabel)> {
    REFUSALS.iter().map(|(code, english, german)| (*code, LocalizedLabel::native(*english, *german)))
}

/// 🚫️ An attribute refusal under its code.
fn refusal(code: &str) -> Fault {
    let message = REFUSALS.iter().find(|(entry, _, _)| *entry == code).map_or(code, |(_, english, _)| *english);
    Fault::new(FaultOrigin::App, FaultCode::new(code), message)
}

/// 🔎️ The attribute `key` of a feature; missing, empty and structured values are absent.
pub fn attribute(feature: &MapFeature, key: &str) -> Option<Attribute> {
    if key == "id" {
        return Some(Attribute::Text(feature.id.clone()));
    }
    match feature.data.get(key)? {
        DslValue::String(text) => (!text.is_empty()).then(|| Attribute::Text(text.clone())),
        DslValue::Bool(flag) => Some(Attribute::Flag(*flag)),
        DslValue::Number(Number::UInt(number)) => Some(Attribute::Number(*number as f64)),
        DslValue::Number(Number::Int(number)) => Some(Attribute::Number(*number as f64)),
        DslValue::Number(Number::Float(number)) => number.is_finite().then_some(Attribute::Number(*number)),
        _ => None,
    }
}

/// ✅️ `name` trimmed, when some feature carries it.
fn known_attribute<'a>(document: &GisMapSnapshot, name: &'a str) -> Result<&'a str, Fault> {
    let name = name.trim();
    collection_members(document).any(|(_, feature)| attribute(feature, name).is_some()).then_some(name).ok_or_else(|| refusal("gis.map.attribute-unknown"))
}

/// 🎯️ The ids of the features `payload` matches, in drawing order.
pub fn matches(payload: &select_by_attribute::SelectByAttribute, document: &GisMapSnapshot) -> Result<Vec<String>, Fault> {
    let key = known_attribute(document, &payload.attribute)?;
    let operator = Operator::parse(&payload.operator).filter(|operator| operator.admits(&payload.value)).ok_or_else(|| refusal("gis.map.attribute-query-invalid"))?;
    Ok(collection_members(document).filter(|(_, feature)| operator.matches(attribute(feature, key).as_ref(), &payload.value)).map(|(_, feature)| feature.id.clone()).collect())
}

/// 📍️ Every vertex of the features named by `ids`.
pub fn selected_vertices(document: &GisMapSnapshot, ids: &[String]) -> Vec<[f64; 2]> {
    let ids: std::collections::HashSet<&str> = ids.iter().map(String::as_str).collect();
    collection_members(document).filter(|(_, feature)| ids.contains(feature.id.as_str())).flat_map(|(collection, feature)| vertices(collection, &feature.data)).collect()
}

/// 👥️ The features a styling command writes: the selected ones, all of them without a selection.
fn scope<'a>(document: &'a GisMapSnapshot, selected: &[String]) -> Vec<(&'static str, &'a MapFeature)> {
    let ids: std::collections::HashSet<&str> = selected.iter().map(String::as_str).collect();
    let chosen: Vec<_> = collection_members(document).filter(|(_, feature)| ids.contains(feature.id.as_str())).collect();
    if chosen.is_empty() {
        collection_members(document).collect()
    } else {
        chosen
    }
}

/// 🎨️ The colour of each feature in scope that has the attribute, as `(collection, feature, colour)`.
pub fn colors<'a>(payload: &colour_by_attribute::ColourByAttribute, document: &'a GisMapSnapshot, selected: &[String]) -> Result<Vec<(&'static str, &'a MapFeature, String)>, Fault> {
    let key = known_attribute(document, &payload.attribute)?;
    let held: Vec<_> = scope(document, selected).into_iter().filter_map(|(collection, feature)| Some((collection, feature, attribute(feature, key)?))).collect();
    if held.len() > GIS_MAP_ATTRIBUTE_FEATURES {
        return Err(refusal("gis.map.attribute-too-large"));
    }
    let thresholds: fn(&[f64], u32) -> Vec<f64> = match payload.mode.as_str() {
        "categories" => {
            let values: Vec<Attribute> = held.iter().map(|(_, _, value)| value.clone()).collect();
            let names = categories(&values).ok_or_else(|| refusal("gis.map.attribute-categories-many"))?;
            return Ok(held.into_iter().map(|(collection, feature, value)| (collection, feature, CATEGORY_COLORS[names.iter().position(|name| *name == value.text()).unwrap_or_default()].to_string())).collect());
        }
        "equalInterval" => equal_interval_thresholds,
        "quantile" => quantile_thresholds,
        _ => return Err(refusal("gis.map.attribute-classes-invalid")),
    };
    if !CLASSES.contains(&payload.classes) {
        return Err(refusal("gis.map.attribute-classes-invalid"));
    }
    let numbers = held.iter().map(|(_, _, value)| value.number()).collect::<Option<Vec<f64>>>().ok_or_else(|| refusal("gis.map.attribute-not-numeric"))?;
    let cuts = thresholds(&numbers, payload.classes);
    Ok(held.into_iter().zip(numbers).map(|((collection, feature, _), number)| (collection, feature, ramp_color(class_of(number, &cuts), payload.classes))).collect())
}

/// ⚡️ The colourings a context menu offers at once, most used attribute first: classes where every value in scope is a
/// number, categories where the palette holds them all; attributes allowing neither are left out.
pub fn quick_colourings(document: &GisMapSnapshot, selected: &[String]) -> Vec<(String, &'static str)> {
    let scope = scope(document, selected);
    gis_map_attribute_names(document)
        .into_iter()
        .filter_map(|name| {
            let values: Vec<Attribute> = scope.iter().filter_map(|(_, feature)| attribute(feature, name)).collect();
            let mode = if values.is_empty() {
                None
            } else if values.iter().all(|value| value.number().is_some()) {
                Some("quantile")
            } else {
                categories(&values).map(|_| "categories")
            };
            Some((name.to_string(), mode?))
        })
        .take(GIS_MAP_QUICK_ATTRIBUTES)
        .collect()
}

/// ⚡️ The selections a context menu offers at once: the attributes with at most 8 values, letter case ignored, each with
/// those values in ascending order.
pub fn quick_selections(document: &GisMapSnapshot) -> Vec<(String, Vec<Attribute>)> {
    gis_map_attribute_names(document)
        .into_iter()
        .filter_map(|name| {
            let mut values: Vec<Attribute> = collection_members(document).filter_map(|(_, feature)| attribute(feature, name)).collect();
            values.sort_by(Attribute::order);
            values.dedup_by(|later, earlier| later.text().to_lowercase() == earlier.text().to_lowercase());
            (values.len() <= CATEGORY_COLORS.len()).then_some((name.to_string(), values))
        })
        .take(GIS_MAP_QUICK_ATTRIBUTES)
        .collect()
}

/// 🖌️ The one publication writing the colours of `payload`, so one undo restores every feature.
pub fn colour_emit(payload: &colour_by_attribute::ColourByAttribute, document: &GisMapSnapshot, selected: &[String]) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
    let operations = colors(payload, document, selected)?.into_iter().filter_map(|(collection, feature, color)| changed_property_operation(collection, feature, &data_entries(feature), "color", DslValue::String(color))).collect();
    Ok(Emit::mutations(operations))
}

/// 🧽 The one publication removing every drawing style of the selected features.
pub fn reset_emit(document: &GisMapSnapshot, selected: &[String]) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
    let ids: std::collections::HashSet<&str> = selected.iter().map(String::as_str).collect();
    let chosen: Vec<_> = collection_members(document).filter(|(_, feature)| ids.contains(feature.id.as_str())).collect();
    if chosen.is_empty() {
        return Err(refusal("gis.map.attribute-selection-empty"));
    }
    if chosen.len() > GIS_MAP_ATTRIBUTE_FEATURES {
        return Err(refusal("gis.map.attribute-too-large"));
    }
    let operations = chosen.into_iter().flat_map(|(collection, feature)| GIS_MAP_STYLE_KEYS.iter().filter(move |key| feature.data.get(key).is_some()).filter_map(move |key| remove_property_operation(collection, &feature.id, key))).collect();
    Ok(Emit::mutations(operations))
}

//#region 🔖️SelectByAttribute
pub mod select_by_attribute {
    use super::*;

    /// 🎯️ Replaces the selection with the features whose attribute compares to `value`, and frames them when the window
    /// does not show them.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "select-by-attribute")]
    pub struct SelectByAttribute {
        pub attribute: String,
        pub operator: String,
        pub value: String,
    }

    pub fn handle(payload: &SelectByAttribute, doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        let (domain, granularity) = SELECTION;
        Ok(Emit { interaction_writes: vec![InteractionWrite::replace(domain, granularity, matches(payload, doc.snapshot)?)], ..Default::default() })
    }
}
//#endregion 🔖️SelectByAttribute

//#region 🔖️ColourByAttribute
pub mod colour_by_attribute {
    use super::*;

    /// 🌈️ Colours features by `attribute`: `mode` is `categories`, `equalInterval` or `quantile`, the last two with
    /// `classes` classes. Like `deleteSelection`, the dispatchers that hold the selection pass it to
    /// [`super::colour_emit`].
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "colour-by-attribute")]
    pub struct ColourByAttribute {
        pub attribute: String,
        pub mode: String,
        pub classes: u32,
    }

    pub fn handle(payload: &ColourByAttribute, doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        colour_emit(payload, doc.snapshot, &[])
    }
}
//#endregion 🔖️ColourByAttribute

//#region 🔖️ResetSelectionStyle
pub mod reset_selection_style {
    use super::*;

    /// 🧽 Gives the selected features the layer's default colour, width and opacity again. Like `deleteSelection`, the
    /// dispatchers that hold the selection pass it to [`super::reset_emit`].
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "reset-selection-style")]
    pub struct ResetSelectionStyle {}

    pub fn handle(_payload: &ResetSelectionStyle, _doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}
//#endregion 🔖️ResetSelectionStyle

//#region 🔖️SetTableView
pub mod set_table_view {
    use super::*;

    /// 📊️ Changes one `field` of the feature table's view: `filter`, `sort`, `direction` or `page`.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "set-table-view")]
    pub struct SetTableView {
        pub field: String,
        pub value: String,
    }

    pub fn handle(_payload: &SetTableView, _doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}
//#endregion 🔖️SetTableView

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
