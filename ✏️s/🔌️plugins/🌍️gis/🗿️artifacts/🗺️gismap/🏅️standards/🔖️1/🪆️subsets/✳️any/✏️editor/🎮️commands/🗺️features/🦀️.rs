//! 🗺️ GIS 2D play app commands — the document-mutating feature verbs. `patchPositions`/`patchRoutes`/
//! `patchRoute` are the bulk import/patch surface; `addFeature`/`moveFeature`/`renameFeature`/
//! `deleteFeature` are the per-feature editing vocabulary the Actions rail can stage; `drawFeature`, `editVertex`,
//! `setFeatureStyle` and `duplicateSelection` are the map tools' verbs; `addFeatureProperty`, `removeFeatureProperty`,
//! `splitRoute` and `joinRoutes` edit attributes and routes.

use crate::mutations::{create_position, create_region, create_route, delete_position, delete_region, delete_route, remove_position_property, remove_region_property, remove_route_property, replace_position_data, set_position_property, set_region_property, set_route_property};
use crate::standards::v1::subsets::any::schema::mutations::GisMapMutation;
use crate::standards::v1::subsets::any::io::text::snapshot::{gis_map_document_from_descriptor_json};
use crate::{GisMapSnapshot, MapFeature};
use semio_framework_value::{DslValue, Number};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin, NoConfig, NoConfigMutation};
use semio_framework_value_derive::{FromValue, ToValue};
use serde_json::{json, Value};
use crate::tile_coordinates::gis_policy::gis_map_is_style_color;
use semio_ui_locale::LocalizedLabel;
use std::collections::HashSet;

#[path = "🧮️geometry-operations/🦀️.rs"]
pub mod geometry_operations;

//#region 🔖️FeatureCollections
/// 🗂️ The three addressable document feature collections: `(id, native English name, German name,
/// minted-id prefix)`. The Actions rail's `collection` argument options and every per-feature editing
/// verb below enumerate exactly this table, so the palette vocabulary and the dispatch arms can never
/// drift apart.
pub const GIS_MAP_FEATURE_COLLECTIONS: &[(&str, &str, &str, &str)] =
    &[("positions", "Positions", "Positionen", "position"), ("routes", "Routes", "Routen", "route"), ("regions", "Regions", "Regionen", "region")];

/// 🚫️ A refused feature edit under its stable fault code.
fn refusal(code: &str, message: impl Into<String>) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), message)
}

/// 🚫️ The refusal of a `collection` argument that names no feature collection.
fn unknown_collection(collection: &str) -> Fault {
    refusal("gis.map.collection-unknown", format!("the map has no collection \"{collection}\""))
}

/// 🚫️ The refusal of a feature address that resolves to nothing.
fn missing_feature(collection: &str, id: &str) -> Fault {
    if id.is_empty() {
        return refusal("gis.map.feature-unnamed", "the command names no feature");
    }
    refusal("mutation.target-missing", format!("collection \"{collection}\" has no feature \"{id}\""))
}

/// 🔔️ The refusals of the map tools: code, English and German text.
const GIS_MAP_TOOL_REFUSALS: [(&str, &str, &str); 13] = [
    ("gis.map.feature-unnamed", "Name the feature by its id, or choose the command from the menu on a feature.", "Nenne die Id des Objekts oder wähle den Befehl im Menü eines Objekts."),
    ("gis.map.geometry-invalid", "The drawn geometry is not valid: a point has exactly one vertex, a line at least two, a polygon at least three distinct ones, all on the globe.", "Die gezeichnete Geometrie ist ungültig: Ein Punkt hat genau einen Stützpunkt, eine Linie mindestens zwei, ein Polygon mindestens drei verschiedene, alle auf dem Globus."),
    ("gis.map.vertex-invalid", "This vertex edit is not possible: the vertex does not exist or too few would remain.", "Diese Stützpunktänderung ist nicht möglich: Der Stützpunkt existiert nicht oder es blieben zu wenige."),
    ("gis.map.style-invalid", "Use a colour as #rrggbb, a width above 0 or an opacity from 0 to 1.", "Verwende eine Farbe als #rrggbb, eine Breite über 0 oder eine Deckkraft von 0 bis 1."),
    ("gis.map.place-unknown", "No feature or coordinate matches this place.", "Kein Objekt und keine Koordinate passt zu diesem Ort."),
    ("gis.map.property-not-editable", "The feature has no such attribute to change or remove.", "Das Objekt hat kein solches Attribut, das sich ändern oder entfernen lässt."),
    ("gis.map.attribute-key-empty", "Give the attribute a name.", "Gib dem Attribut einen Namen."),
    ("gis.map.attribute-key-duplicate", "The feature already has an attribute with this name.", "Das Objekt hat bereits ein Attribut mit diesem Namen."),
    ("gis.map.attribute-key-reserved", "This name is reserved for the id, label, geometry or style of a feature. Choose another one.", "Dieser Name ist für Id, Beschriftung, Geometrie oder Stil eines Objekts reserviert. Wähle einen anderen."),
    ("gis.map.attribute-key-long", "An attribute name has at most 64 bytes.", "Ein Attributname hat höchstens 64 Bytes."),
    ("gis.map.attribute-value-invalid", "The value does not fit its kind: write a number, or yes or no.", "Der Wert passt nicht zur Art: Schreibe eine Zahl oder Ja bzw. Nein."),
    ("gis.map.route-split-invalid", "Select one route and a vertex between its two ends to split it there.", "Wähle eine Route und einen Stützpunkt zwischen ihren Enden, um sie dort zu teilen."),
    ("gis.map.route-join-invalid", "Select exactly two routes to join them.", "Wähle genau zwei Routen aus, um sie zu verbinden."),
];

/// 🔔️ The bilingual notices of [`GIS_MAP_TOOL_REFUSALS`].
pub fn fault_notices() -> impl Iterator<Item = (&'static str, LocalizedLabel)> {
    GIS_MAP_TOOL_REFUSALS.iter().chain(&geometry_operations::REFUSALS).map(|(code, english, german)| (*code, LocalizedLabel::native(*english, *german)))
}

/// 🚫️ A map tool refusal under its code, in the words of [`GIS_MAP_TOOL_REFUSALS`].
fn tool_refusal(code: &str) -> Fault {
    let message = GIS_MAP_TOOL_REFUSALS.iter().find(|(entry, _, _)| *entry == code).map_or(code, |(_, english, _)| *english);
    refusal(code, message)
}

/// 🌐️ A `(lon, lat)` pair on the globe.
fn on_globe(lon: f64, lat: f64) -> bool {
    (-180.0..=180.0).contains(&lon) && (-90.0..=90.0).contains(&lat)
}

/// 🔎️ Resolves a `collection` argument onto the document slice it addresses.
fn collection_features<'a>(document: &'a GisMapSnapshot, collection: &str) -> Option<&'a [MapFeature]> {
    match collection {
        "positions" => Some(document.positions.as_slice()),
        "routes" => Some(document.routes.as_slice()),
        "regions" => Some(document.regions.as_slice()),
        _ => None,
    }
}

/// 🆕️ The collection's own `create-<noun>` kind inserting `item` at `index`; an unknown collection addresses nothing.
pub fn create_operation(collection: &str, index: usize, item: MapFeature) -> Option<GisMapMutation> {
    match collection {
        "positions" => Some(GisMapMutation::CreatePosition(create_position::CreatePosition { index, item })),
        "routes" => Some(GisMapMutation::CreateRoute(create_route::CreateRoute { index, item })),
        "regions" => Some(GisMapMutation::CreateRegion(create_region::CreateRegion { index, item })),
        _ => None,
    }
}

/// ✏️ The collection's own `set-<noun>-property` kind setting one payload property; a new key is inserted before
/// `before` (appended without one).
fn set_property_operation(collection: &str, feature: &str, key: &str, value: DslValue, before: Option<String>) -> Option<GisMapMutation> {
    let (feature, key) = (feature.to_string(), key.to_string());
    match collection {
        "positions" => Some(GisMapMutation::SetPositionProperty(set_position_property::SetPositionProperty { feature, key, value, before })),
        "routes" => Some(GisMapMutation::SetRouteProperty(set_route_property::SetRouteProperty { feature, key, value, before })),
        "regions" => Some(GisMapMutation::SetRegionProperty(set_region_property::SetRegionProperty { feature, key, value, before })),
        _ => None,
    }
}

/// 🧽 The collection's own `remove-<noun>-property` kind removing one payload property.
pub(crate) fn remove_property_operation(collection: &str, feature: &str, key: &str) -> Option<GisMapMutation> {
    let (feature, key) = (feature.to_string(), key.to_string());
    match collection {
        "positions" => Some(GisMapMutation::RemovePositionProperty(remove_position_property::RemovePositionProperty { feature, key })),
        "routes" => Some(GisMapMutation::RemoveRouteProperty(remove_route_property::RemoveRouteProperty { feature, key })),
        "regions" => Some(GisMapMutation::RemoveRegionProperty(remove_region_property::RemoveRegionProperty { feature, key })),
        _ => None,
    }
}

/// 🗑️ The collection's own `delete-<noun>` kind removing one feature.
fn delete_operation(collection: &str, id: String) -> Option<GisMapMutation> {
    match collection {
        "positions" => Some(GisMapMutation::DeletePosition(delete_position::DeletePosition { id })),
        "routes" => Some(GisMapMutation::DeleteRoute(delete_route::DeleteRoute { id })),
        "regions" => Some(GisMapMutation::DeleteRegion(delete_region::DeleteRegion { id })),
        _ => None,
    }
}

/// 🧹️ One delete per feature whose id is named, across the three collections, as one publication so one undo restores them.
pub fn delete_features(document: &GisMapSnapshot, ids: &[String]) -> Emit<GisMapMutation, NoConfigMutation> {
    let operations: Vec<GisMapMutation> = GIS_MAP_FEATURE_COLLECTIONS
        .iter()
        .flat_map(|(collection, _, _, _)| collection_features(document, collection).into_iter().flatten().filter(|feature| ids.contains(&feature.id)).filter_map(|feature| delete_operation(collection, feature.id.clone())))
        .collect();
    Emit::mutations(operations)
}

/// 🆔️ Mints the lowest unused `{prefix}-{n}` id for a collection, so `addFeature` needs no id argument
/// and stays one-click reachable from the rail.
fn minted_feature_id(features: &[MapFeature], prefix: &str) -> String {
    (1..=features.len() + 1).map(|ordinal| format!("{prefix}-{ordinal}")).find(|candidate| !features.iter().any(|feature| &feature.id == candidate)).unwrap_or_else(|| format!("{prefix}-{}", features.len() + 1))
}

/// 🆔️ Every feature id of the document: a selection names features by id across all collections.
fn taken_ids(document: &GisMapSnapshot) -> HashSet<String> {
    [&document.positions, &document.routes, &document.regions].into_iter().flatten().map(|feature| feature.id.clone()).collect()
}

/// 🆕️ Takes the first free `prefix-<n>` above `ordinal`.
fn fresh_id(taken: &mut HashSet<String>, prefix: &str, ordinal: &mut usize) -> String {
    loop {
        *ordinal += 1;
        let id = format!("{prefix}-{ordinal}");
        if taken.insert(id.clone()) {
            return id;
        }
    }
}

/// 🎯️ The feature a per-feature verb names. A verb without a name addresses nothing: an untouched form must never change
/// a feature the person did not choose.
fn addressed_feature<'a>(features: &'a [MapFeature], feature_id: &str) -> Option<&'a MapFeature> {
    features.iter().find(|feature| !feature_id.is_empty() && feature.id == feature_id)
}

/// 🧱️ The `data` payload entries of a feature, empty when the payload is not an object.
pub(crate) fn data_entries(feature: &MapFeature) -> Vec<(String, DslValue)> {
    feature.data.as_object().map(<[(String, DslValue)]>::to_vec).unwrap_or_default()
}

/// 🧭️ The map anchor of a feature payload: an explicit `lon`/`lat` pair, else the first vertex of a
/// `points` polyline or exterior `ring`.
fn feature_anchor(entries: &[(String, DslValue)]) -> Option<(f64, f64)> {
    let read = |key: &str| entries.iter().find(|(entry_key, _)| entry_key == key).and_then(|(_, value)| value.as_f64());
    if let (Some(lon), Some(lat)) = (read("lon"), read("lat")) {
        return Some((lon, lat));
    }
    let points = entries.iter().find(|(key, _)| key == "points").or_else(|| entries.iter().find(|(key, _)| key == "ring")).and_then(|(_, value)| value.as_array())?;
    let first = points.first().and_then(DslValue::as_array)?;
    Some((first.first()?.as_f64()?, first.get(1)?.as_f64()?))
}

/// 🚚️ Translates longitude and latitude while preserving the other ordinates.
fn translate_points(value: &DslValue, delta_lon: f64, delta_lat: f64) -> DslValue {
    let Some(points) = value.as_array() else { return value.clone() };
    DslValue::Array(
        points
            .iter()
            .map(|point| {
                let Some([lon, lat, rest @ ..]) = point.as_array() else { return point.clone() };
                let (Some(lon), Some(lat)) = (lon.as_f64(), lat.as_f64()) else { return point.clone() };
                DslValue::Array([DslValue::float(lon + delta_lon), DslValue::float(lat + delta_lat)]
                    .into_iter().chain(rest.iter().cloned()).collect())
            })
            .collect(),
    )
}

/// 🚚️ Translates each interior ring without changing its remaining ordinates.
fn translate_holes(value: &DslValue, delta_lon: f64, delta_lat: f64) -> DslValue {
    match value.as_array() {
        Some(holes) => DslValue::Array(holes.iter().map(|ring| translate_points(ring, delta_lon, delta_lat)).collect()),
        None => value.clone(),
    }
}

/// 🌐️ The payload a newly added feature carries in each collection: a point for `positions`, a real
/// two-vertex segment for `routes`, a quad `ring` for `regions` — all seeded from `(lon, lat)` and the
/// `span` extent in degrees, so every collection gets geometry its renderer can actually draw.
fn minted_feature_data(collection: &str, id: &str, label: &str, lon: f64, lat: f64, span: f64) -> Value {
    match collection {
        "routes" => json!({ "id": id, "label": label, "kind": "marker", "points": [[lon, lat], [lon + span, lat + span]] }),
        "regions" => json!({ "id": id, "label": label, "kind": "marker", "ring": [[lon, lat], [lon + span, lat], [lon + span, lat + span], [lon, lat + span]] }),
        _ => json!({ "id": id, "label": label, "kind": "marker", "lon": lon, "lat": lat }),
    }
}

/// 🏷️ The current value of one payload entry, if the payload carries it.
fn entry_value<'a>(entries: &'a [(String, DslValue)], key: &str) -> Option<&'a DslValue> {
    entries.iter().find(|(entry_key, _)| entry_key == key).map(|(_, value)| value)
}

/// ✏️ The `set-<noun>-property` operation for `key` when the payload does not already hold `value` there.
pub(crate) fn changed_property_operation(collection: &str, target: &MapFeature, entries: &[(String, DslValue)], key: &str, value: DslValue) -> Option<GisMapMutation> {
    if entry_value(entries, key) == Some(&value) {
        return None;
    }
    set_property_operation(collection, &target.id, key, value, None)
}

/// 🧱️ Per-property edits taking `before` to `after`: removed keys become `remove-<noun>-property`, changed or new keys
/// `set-<noun>-property` (new keys are inserted before the key that followed them, appended when last). Payloads that are
/// not both objects are replaced whole.
pub fn property_edit_operations(collection: &str, id: &str, before: &DslValue, after: &DslValue) -> Vec<GisMapMutation> {
    let (Some(old), Some(new)) = (before.as_object(), after.as_object()) else {
        return replace_data_operation(collection, id.to_string(), after.clone()).into_iter().collect();
    };
    let mut operations = Vec::new();
    for (key, _) in old.iter().filter(|(key, _)| entry_value(new, key).is_none()) {
        operations.extend(remove_property_operation(collection, id, key));
    }
    for (at, (key, value)) in new.iter().enumerate() {
        if entry_value(old, key) == Some(value) {
            continue;
        }
        let anchor = entry_value(old, key).is_none().then(|| new[at + 1..].iter().map(|(next, _)| next.clone()).find(|next| entry_value(old, next).is_some())).flatten();
        operations.extend(set_property_operation(collection, id, key, value.clone(), anchor));
    }
    operations
}

/// ✏️ The collection's own `replace-<noun>-data` kind, used only by whole-payload replacement gestures.
fn replace_data_operation(collection: &str, id: String, new_data: DslValue) -> Option<GisMapMutation> {
    match collection {
        "positions" => Some(GisMapMutation::ReplacePositionData(replace_position_data::ReplacePositionData { id, new_data })),
        "routes" => Some(GisMapMutation::ReplaceRouteData(crate::mutations::replace_route_data::ReplaceRouteData { id, new_data })),
        "regions" => Some(GisMapMutation::ReplaceRegionData(crate::mutations::replace_region_data::ReplaceRegionData { id, new_data })),
        _ => None,
    }
}

/// 🧱️ Concrete per-feature operations taking a collection from `before` to `after` for a patch gesture: features the patch
/// omits are deleted, new ones created at their index, present ones edited property by property.
pub fn collection_patch_operations(collection: &str, before: &[MapFeature], after: &[MapFeature]) -> Vec<GisMapMutation> {
    let mut operations: Vec<GisMapMutation> = before.iter().filter(|feature| !after.iter().any(|next| next.id == feature.id)).filter_map(|feature| delete_operation(collection, feature.id.clone())).collect();
    for (index, feature) in after.iter().enumerate() {
        match before.iter().find(|entry| entry.id == feature.id) {
            None => operations.extend(create_operation(collection, index, feature.clone())),
            Some(previous) => operations.extend(property_edit_operations(collection, &feature.id, &previous.data, &feature.data)),
        }
    }
    operations
}

//#endregion 🔖️FeatureCollections

//#region 🔖️AddFeature
pub mod add_feature {
    use super::*;

    /// 🆕️ Appends a feature to one document collection. `collection` picks the triplet, the id is
    /// minted, and `(lon, lat, span)` seed the geometry that collection needs.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "add-feature")]
    pub struct AddFeature {
        pub collection: String,
        pub label: String,
        pub lon: f64,
        pub lat: f64,
        pub span: f64,
    }

    pub fn handle(payload: &AddFeature, doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        apply(payload, doc.snapshot)
    }

    /// 🧮️ The document edit of one `addFeature`, or why it is refused.
    pub fn apply(payload: &AddFeature, document: &GisMapSnapshot) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        let (Some((_, _, _, prefix)), Some(before)) = (GIS_MAP_FEATURE_COLLECTIONS.iter().find(|(id, _, _, _)| *id == payload.collection), collection_features(document, &payload.collection)) else {
            return Err(unknown_collection(&payload.collection));
        };
        let id = minted_feature_id(before, prefix);
        let label = if payload.label.is_empty() { id.clone() } else { payload.label.clone() };
        let data = minted_feature_data(&payload.collection, &id, &label, payload.lon, payload.lat, payload.span);
        let item = MapFeature { id, data: DslValue::from(&data) };
        Ok(Emit::mutations(create_operation(&payload.collection, before.len(), item).into_iter().collect()))
    }
}
//#endregion 🔖️AddFeature

//#region 🔖️MoveFeature
pub mod move_feature {
    use super::*;

    /// 🚚️ Moves the addressed feature's anchor to `(lon, lat)` — a point is re-seated, a polyline or
    /// ring is translated whole so its shape survives the move.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "move-feature")]
    pub struct MoveFeature {
        pub collection: String,
        pub feature_id: String,
        pub lon: f64,
        pub lat: f64,
    }

    pub fn handle(payload: &MoveFeature, doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        apply(payload, doc.snapshot)
    }

    /// 🧮️ The document edit of one `moveFeature`, or why it is refused.
    pub fn apply(payload: &MoveFeature, document: &GisMapSnapshot) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        let before = collection_features(document, &payload.collection).ok_or_else(|| unknown_collection(&payload.collection))?;
        let target = addressed_feature(before, &payload.feature_id).ok_or_else(|| missing_feature(&payload.collection, &payload.feature_id))?;
        let entries = data_entries(target);
        let (lon, lat) = feature_anchor(&entries).ok_or_else(|| refusal("gis.map.geometry-missing", format!("feature \"{}\" has no geometry to move", target.id)))?;
        let (delta_lon, delta_lat) = (payload.lon - lon, payload.lat - lat);
        let mut operations = Vec::new();
        if entries.iter().any(|(key, _)| key == "lon") {
            operations.extend(changed_property_operation(&payload.collection, target, &entries, "lon", DslValue::float(payload.lon)));
            operations.extend(changed_property_operation(&payload.collection, target, &entries, "lat", DslValue::float(payload.lat)));
        }
        if let Some(points) = entry_value(&entries, "points") {
            operations.extend(changed_property_operation(&payload.collection, target, &entries, "points", translate_points(points, delta_lon, delta_lat)));
        }
        if let Some(ring) = entry_value(&entries, "ring") {
            operations.extend(changed_property_operation(&payload.collection, target, &entries, "ring", translate_points(ring, delta_lon, delta_lat)));
        }
        if let Some(holes) = entry_value(&entries, "holes") {
            operations.extend(changed_property_operation(&payload.collection, target, &entries, "holes", translate_holes(holes, delta_lon, delta_lat)));
        }
        Ok(Emit::mutations(operations))
    }
}
//#endregion 🔖️MoveFeature

//#region 🔖️RenameFeature
pub mod rename_feature {
    use super::*;

    /// 🏷️ Retitles the addressed feature — the attribute half of feature editing, kept apart from the
    /// geometry half so each verb does exactly one thing.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "rename-feature")]
    pub struct RenameFeature {
        pub collection: String,
        pub feature_id: String,
        pub label: String,
    }

    pub fn handle(payload: &RenameFeature, doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        apply(payload, doc.snapshot)
    }

    /// 🧮️ The document edit of one `renameFeature`, or why it is refused.
    pub fn apply(payload: &RenameFeature, document: &GisMapSnapshot) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        if payload.label.trim().is_empty() {
            return Err(refusal("gis.map.label-empty", "a feature label must not be empty"));
        }
        let before = collection_features(document, &payload.collection).ok_or_else(|| unknown_collection(&payload.collection))?;
        let target = addressed_feature(before, &payload.feature_id).ok_or_else(|| missing_feature(&payload.collection, &payload.feature_id))?;
        let entries = data_entries(target);
        if entries.is_empty() {
            return Err(refusal("gis.map.payload-not-object", format!("feature \"{}\" carries no properties", target.id)));
        }
        let mut operations = Vec::new();
        operations.extend(changed_property_operation(&payload.collection, target, &entries, "label", DslValue::String(payload.label.clone())));
        if entry_value(&entries, "name").is_some() {
            operations.extend(changed_property_operation(&payload.collection, target, &entries, "name", DslValue::String(payload.label.clone())));
        }
        Ok(Emit::mutations(operations))
    }
}
//#endregion 🔖️RenameFeature

//#region 🔖️SetFeatureProperty
/// 🔒️ Payload keys that are identity or geometry and are never edited as plain properties.
pub const GIS_MAP_STRUCTURAL_KEYS: &[&str] = &["id", "label", "captionSource", "lon", "lat", "points", "ring", "holes"];

/// 🔤️ The editable text of a scalar property; `None` for values a text field cannot carry.
pub fn property_text(value: &DslValue) -> Option<String> {
    match value {
        DslValue::String(text) => Some(text.clone()),
        DslValue::Bool(flag) => Some(flag.to_string()),
        DslValue::Number(Number::UInt(number)) => Some(number.to_string()),
        DslValue::Number(Number::Int(number)) => Some(number.to_string()),
        DslValue::Number(Number::Float(number)) => Some(number.to_string()),
        _ => None,
    }
}

/// 🔘️ The yes/no reading of `text` in either language.
fn flag(text: &str) -> Option<bool> {
    match text.trim().to_lowercase().as_str() {
        "true" | "yes" | "ja" => Some(true),
        "false" | "no" | "nein" => Some(false),
        _ => None,
    }
}

/// 🔢️ Reads `text` as the same kind of scalar `current` is.
fn property_value(current: &DslValue, text: &str) -> Option<DslValue> {
    match current {
        DslValue::String(_) => Some(DslValue::String(text.to_string())),
        DslValue::Bool(_) => flag(text).map(DslValue::Bool),
        DslValue::Number(_) => {
            let text = text.trim();
            text.parse::<u64>()
                .map(Number::UInt)
                .or_else(|_| text.parse::<i64>().map(Number::Int))
                .ok()
                .or_else(|| text.parse::<f64>().ok().filter(|number| number.is_finite()).map(Number::Float))
                .map(DslValue::Number)
        }
        _ => None,
    }
}

pub mod set_feature_property {
    use super::*;

    /// 🎛️ Changes one existing scalar property of the addressed feature, keeping its kind.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "set-feature-property")]
    pub struct SetFeatureProperty {
        pub collection: String,
        pub feature_id: String,
        pub key: String,
        pub value: String,
    }

    pub fn handle(payload: &SetFeatureProperty, doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        apply(payload, doc.snapshot)
    }

    /// 🧮️ The document edit of one `setFeatureProperty`, or why it is refused.
    pub fn apply(payload: &SetFeatureProperty, document: &GisMapSnapshot) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        let before = collection_features(document, &payload.collection).ok_or_else(|| unknown_collection(&payload.collection))?;
        let target = addressed_feature(before, &payload.feature_id).ok_or_else(|| missing_feature(&payload.collection, &payload.feature_id))?;
        let entries = data_entries(target);
        let current = entry_value(&entries, &payload.key)
            .filter(|_| !GIS_MAP_STRUCTURAL_KEYS.contains(&payload.key.as_str()))
            .filter(|current| property_text(current).is_some())
            .ok_or_else(|| refusal("gis.map.property-not-editable", format!("feature \"{}\" has no editable property \"{}\"", target.id, payload.key)))?;
        if property_text(current).as_deref() == Some(payload.value.as_str()) {
            return Ok(Emit::default());
        }
        let value = property_value(current, &payload.value).ok_or_else(|| refusal("app.command.invalid-args", format!("\"{}\" does not fit property \"{}\"", payload.value, payload.key)))?;
        Ok(Emit::mutations(changed_property_operation(&payload.collection, target, &entries, &payload.key, value).into_iter().collect()))
    }
}
//#endregion 🔖️SetFeatureProperty

//#region 🔖️FeatureAttributes
/// 🎨️ The payload keys of the drawing style, edited by `setFeatureStyle` only.
pub const GIS_MAP_STYLE_KEYS: &[&str] = &["color", "stroke_width", "opacity"];
/// 🚷️ The names no attribute may take in any letter case: identity, geometry, style and the columns of a CSV export.
pub const GIS_MAP_RESERVED_KEYS: &[&str] = &["id", "label", "captionSource", "lon", "lat", "alt", "points", "ring", "holes", "wkt", "color", "stroke_width", "opacity"];
/// 🔑️ The longest attribute name, in bytes.
pub const GIS_MAP_PROPERTY_KEY_BYTES: usize = 64;

/// 🆕️ The typed value of a new attribute. An empty `kind` reads yes/no words and canonically written numbers, all else is
/// text, so `08000` stays text.
fn attribute_value(kind: &str, text: &str) -> Option<DslValue> {
    let number = DslValue::Number(Number::UInt(0));
    let boolean = DslValue::Bool(false);
    match kind {
        "text" => Some(DslValue::String(text.to_string())),
        "number" => property_value(&number, text),
        "boolean" => property_value(&boolean, text),
        "" => Some(property_value(&boolean, text).or_else(|| property_value(&number, text).filter(|value| property_text(value).as_deref() == Some(text))).unwrap_or_else(|| DslValue::String(text.to_string()))),
        _ => None,
    }
}

/// ✂️ The name and value of a new attribute: the named `key`, or else the two sides of `name = value`.
pub fn attribute_entry(key: Option<String>, value: String) -> (String, String) {
    match key {
        Some(key) => (key, value),
        None => match value.split_once('=') {
            Some((key, value)) => (key.trim().to_string(), value.trim().to_string()),
            None => (value.trim().to_string(), String::new()),
        },
    }
}

pub mod add_feature_property {
    use super::*;

    /// ➕️ Appends one new attribute to the addressed feature; `kind` is `text`, `number`, `boolean` or empty to read it off `value`.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "add-feature-property")]
    pub struct AddFeatureProperty {
        pub collection: String,
        pub feature_id: String,
        pub key: String,
        pub kind: String,
        pub value: String,
    }

    pub fn handle(payload: &AddFeatureProperty, doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        apply(payload, doc.snapshot)
    }

    /// 🧮️ The document edit of one `addFeatureProperty`, or why it is refused.
    pub fn apply(payload: &AddFeatureProperty, document: &GisMapSnapshot) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        let before = collection_features(document, &payload.collection).ok_or_else(|| unknown_collection(&payload.collection))?;
        let target = addressed_feature(before, &payload.feature_id).ok_or_else(|| missing_feature(&payload.collection, &payload.feature_id))?;
        if target.data.as_object().is_none() {
            return Err(refusal("gis.map.payload-not-object", format!("feature \"{}\" carries no properties", target.id)));
        }
        let key = payload.key.trim();
        if key.is_empty() {
            return Err(tool_refusal("gis.map.attribute-key-empty"));
        }
        if key.len() > GIS_MAP_PROPERTY_KEY_BYTES {
            return Err(tool_refusal("gis.map.attribute-key-long"));
        }
        if GIS_MAP_RESERVED_KEYS.iter().any(|reserved| key.eq_ignore_ascii_case(reserved)) {
            return Err(tool_refusal("gis.map.attribute-key-reserved"));
        }
        if entry_value(&data_entries(target), key).is_some() {
            return Err(tool_refusal("gis.map.attribute-key-duplicate"));
        }
        let value = attribute_value(&payload.kind, &payload.value).ok_or_else(|| tool_refusal("gis.map.attribute-value-invalid"))?;
        Ok(Emit::mutations(set_property_operation(&payload.collection, &target.id, key, value, None).into_iter().collect()))
    }
}

pub mod remove_feature_property {
    use super::*;

    /// ➖️ Removes one attribute of the addressed feature.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "remove-feature-property")]
    pub struct RemoveFeatureProperty {
        pub collection: String,
        pub feature_id: String,
        pub key: String,
    }

    pub fn handle(payload: &RemoveFeatureProperty, doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        apply(payload, doc.snapshot)
    }

    /// 🧮️ The document edit of one `removeFeatureProperty`, or why it is refused.
    pub fn apply(payload: &RemoveFeatureProperty, document: &GisMapSnapshot) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        let before = collection_features(document, &payload.collection).ok_or_else(|| unknown_collection(&payload.collection))?;
        let target = addressed_feature(before, &payload.feature_id).ok_or_else(|| missing_feature(&payload.collection, &payload.feature_id))?;
        let key = payload.key.as_str();
        if GIS_MAP_STRUCTURAL_KEYS.contains(&key) || GIS_MAP_STYLE_KEYS.contains(&key) {
            return Err(tool_refusal("gis.map.attribute-key-reserved"));
        }
        if entry_value(&data_entries(target), key).is_none() {
            return Err(tool_refusal("gis.map.property-not-editable"));
        }
        Ok(Emit::mutations(remove_property_operation(&payload.collection, &target.id, key).into_iter().collect()))
    }
}
//#endregion 🔖️FeatureAttributes

//#region 🔖️SplitAndJoinRoutes
/// 📍️ The longitude and latitude of one stored vertex.
fn lon_lat(vertex: &DslValue) -> Option<[f64; 2]> {
    let ordinates = vertex.as_array()?;
    Some([ordinates.first()?.as_f64()?, ordinates.get(1)?.as_f64()?])
}

/// 📏️ The great-circle distance between two stored vertices; a vertex without a place is infinitely far.
fn gap(from: Option<&DslValue>, to: Option<&DslValue>) -> f64 {
    match (from.and_then(lon_lat), to.and_then(lon_lat)) {
        (Some(from), Some(to)) => crate::editor::gis2d::geometry::path_length_metres(&[from, to]),
        _ => f64::INFINITY,
    }
}

/// 🧵️ The stored vertices of a route.
fn route_points(route: &MapFeature) -> Option<Vec<DslValue>> {
    route.data.get("points").and_then(DslValue::as_array).map(<[DslValue]>::to_vec).filter(|points| !points.is_empty())
}

pub mod split_route {
    use super::*;

    /// ✂️ Cuts a route in two at one of its inner vertices: `vertex` counts from 1, or is 0 to take the inner vertex nearest
    /// to `place` (`"<lon>,<lat>"`). An empty `feature_id` addresses the one selected route.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "split-route")]
    pub struct SplitRoute {
        pub feature_id: String,
        pub vertex: u32,
        pub place: String,
    }

    pub fn handle(payload: &SplitRoute, doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        apply(payload, doc.snapshot, &[])
    }

    /// 🧮️ The document edit of one `splitRoute`: the route keeps the vertices up to the cut, a new route right after it takes
    /// the rest and every attribute and style.
    pub fn apply(payload: &SplitRoute, document: &GisMapSnapshot, selected: &[String]) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        let refused = || tool_refusal("gis.map.route-split-invalid");
        let id = if payload.feature_id.is_empty() {
            let mut routes = document.routes.iter().filter(|route| selected.contains(&route.id));
            match (routes.next(), routes.next()) {
                (Some(route), None) => route.id.as_str(),
                _ => return Err(refused()),
            }
        } else {
            payload.feature_id.as_str()
        };
        let (index, route) = document.routes.iter().enumerate().find(|(_, route)| route.id == id).ok_or_else(|| missing_feature("routes", id))?;
        let points = route_points(route).ok_or_else(refused)?;
        let inner = 1..points.len().saturating_sub(1);
        let cut = if payload.vertex > 0 {
            Some(payload.vertex as usize - 1)
        } else {
            let place = payload.place.split_once(',').and_then(|(lon, lat)| Some(DslValue::Array(vec![DslValue::float(lon.parse().ok()?), DslValue::float(lat.parse().ok()?)])));
            place.and_then(|place| inner.clone().min_by(|left, right| gap(Some(&points[*left]), Some(&place)).total_cmp(&gap(Some(&points[*right]), Some(&place)))))
        };
        let cut = cut.filter(|cut| inner.contains(cut)).ok_or_else(refused)?;
        let new_id = minted_feature_id(&document.routes, "route");
        let entries = data_entries(route);
        let data: Vec<(String, DslValue)> = entries
            .iter()
            .map(|(key, value)| {
                let value = match key.as_str() {
                    "id" => DslValue::String(new_id.clone()),
                    "points" => DslValue::Array(points[cut..].to_vec()),
                    _ => value.clone(),
                };
                (key.clone(), value)
            })
            .collect();
        let mut operations = Vec::new();
        operations.extend(changed_property_operation("routes", route, &entries, "points", DslValue::Array(points[..=cut].to_vec())));
        operations.extend(create_operation("routes", index + 1, MapFeature { id: new_id, data: DslValue::Object(data) }));
        Ok(Emit::mutations(operations))
    }
}

/// 🔗️ Joins the two selected routes at their nearest ends: the first selected one keeps its attributes, style and direction
/// and takes the other's vertices, the other one is deleted. A shared end vertex is kept once.
pub fn join_selected_routes(document: &GisMapSnapshot, selected: &[String]) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
    let refused = || tool_refusal("gis.map.route-join-invalid");
    let routes: Vec<&MapFeature> = selected.iter().filter_map(|id| document.routes.iter().find(|route| &route.id == id)).collect();
    let [kept, joined] = routes.as_slice() else { return Err(refused()) };
    let (own, mut other) = (route_points(kept).ok_or_else(refused)?, route_points(joined).ok_or_else(refused)?);
    let gaps = [
        (gap(own.last(), other.first()), false, false),
        (gap(own.last(), other.last()), false, true),
        (gap(own.first(), other.last()), true, false),
        (gap(own.first(), other.first()), true, true),
    ];
    let (_, before, reversed) = gaps.into_iter().min_by(|left, right| left.0.total_cmp(&right.0)).ok_or_else(refused)?;
    if reversed {
        other.reverse();
    }
    let (mut points, rest) = if before { (other, own) } else { (own, other) };
    let shared = usize::from(points.last().and_then(lon_lat) == rest.first().and_then(lon_lat));
    points.extend(rest.into_iter().skip(shared));
    let mut operations = Vec::new();
    operations.extend(changed_property_operation("routes", kept, &data_entries(kept), "points", DslValue::Array(points)));
    operations.extend(delete_operation("routes", joined.id.clone()));
    Ok(Emit::mutations(operations))
}

pub mod join_routes {
    use super::*;

    /// 🔗️ Joins the two selected routes. Like `deleteSelection`, the dispatchers that hold the selection pass it to
    /// [`super::join_selected_routes`].
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "join-routes")]
    pub struct JoinRoutes {}

    pub fn handle(_payload: &JoinRoutes, _doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}
//#endregion 🔖️SplitAndJoinRoutes

//#region 🔖️DeleteFeature
pub mod delete_feature {
    use super::*;

    /// 🗑️ Removes the named feature from its collection; an unnamed target removes nothing.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "delete-feature")]
    pub struct DeleteFeature {
        pub collection: String,
        pub feature_id: String,
    }

    pub fn handle(payload: &DeleteFeature, doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        apply(payload, doc.snapshot)
    }

    /// 🧮️ The document edit of one `deleteFeature`, or why it is refused.
    pub fn apply(payload: &DeleteFeature, document: &GisMapSnapshot) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        let before = collection_features(document, &payload.collection).ok_or_else(|| unknown_collection(&payload.collection))?;
        let target = before.iter().find(|feature| feature.id == payload.feature_id).ok_or_else(|| missing_feature(&payload.collection, &payload.feature_id))?;
        Ok(Emit::mutations(delete_operation(&payload.collection, target.id.clone()).into_iter().collect()))
    }
}
//#endregion 🔖️DeleteFeature

//#region 🔖️DeleteSelection
pub mod delete_selection {
    use super::*;

    /// 🧹️ Removes every selected feature. The selection lives in the interaction domain, which the two dispatchers that hold it
    /// pass to [`super::delete_features`]; the command itself carries no address.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "delete-selection")]
    pub struct DeleteSelection {}

    pub fn handle(_payload: &DeleteSelection, _doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}
//#endregion 🔖️DeleteSelection

//#region 🔖️RouteHelpers
/// 🌉️ Shared `patchRoutes`/`patchRoute` implementation — a single route id (`patchRoute`) is just a
/// one-element slice of the many-route form (`patchRoutes`).
pub fn patch_routes_operations(document: &GisMapSnapshot, route_ids: &[String], field: &str, value: &str) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
    if route_ids.is_empty() || field.is_empty() {
        return Err(refusal("app.command.invalid-args", "a route patch names its routes and its field"));
    }
    if let Some(id) = route_ids.iter().find(|id| !document.routes.iter().any(|route| &route.id == *id)) {
        return Err(missing_feature("routes", id));
    }
    let dsl_value = DslValue::String(value.to_string());
    let operations: Vec<GisMapMutation> = document
        .routes
        .iter()
        .filter(|route| route_ids.iter().any(|id| id == &route.id))
        .filter(|route| route.data.as_object().is_some_and(|entries| entry_value(entries, field) != Some(&dsl_value)))
        .filter_map(|route| set_property_operation("routes", &route.id, field, dsl_value.clone(), None))
        .collect();
    Ok(Emit::mutations(operations))
}
//#endregion 🔖️RouteHelpers

//#region 🔖️PatchPositions
pub mod patch_positions {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "patch-positions")]
    pub struct PatchPositions {
        pub positions_json: String,
    }

    pub fn handle(payload: &PatchPositions, doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        apply(payload, doc.snapshot)
    }

    /// 🧮️ The document edit of one `patchPositions`, or why it is refused.
    pub fn apply(payload: &PatchPositions, document: &GisMapSnapshot) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        let Some(positions) = serde_json::from_str::<Value>(&payload.positions_json).ok().filter(Value::is_array) else {
            return Err(refusal("app.command.invalid-args", "positions must be a JSON list of features"));
        };
        let next = gis_map_document_from_descriptor_json(&json!({ "positions": positions }).to_string()).positions;
        Ok(Emit::mutations(collection_patch_operations("positions", &document.positions, &next)))
    }
}
//#endregion 🔖️PatchPositions

//#region 🔖️PatchRoutes
pub mod patch_routes {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "patch-routes")]
    pub struct PatchRoutes {
        pub route_ids: Vec<String>,
        pub field: String,
        pub value: String,
    }

    pub fn handle(payload: &PatchRoutes, doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        patch_routes_operations(doc.snapshot, &payload.route_ids, &payload.field, &payload.value)
    }
}
//#endregion 🔖️PatchRoutes

//#region 🔖️PatchRoute
pub mod patch_route {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "patch-route")]
    pub struct PatchRoute {
        pub route_id: String,
        pub field: String,
        pub value: String,
    }

    pub fn handle(payload: &PatchRoute, doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        patch_routes_operations(doc.snapshot, std::slice::from_ref(&payload.route_id), &payload.field, &payload.value)
    }
}
//#endregion 🔖️PatchRoute

//#region 🔖️DrawFeature
pub mod draw_feature {
    use super::*;

    /// ✍️ Creates a feature from exactly the drawn vertices: `coordinates` is JSON text `[[lon, lat], …]`.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "draw-feature")]
    pub struct DrawFeature {
        pub collection: String,
        pub coordinates: String,
        pub label: String,
    }

    pub fn handle(payload: &DrawFeature, doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        apply(payload, doc.snapshot)
    }

    /// 📐️ The vertices `collection` accepts: exactly one position, at least two route vertices, a region ring of at least
    /// three distinct vertices, returned open.
    fn vertices(collection: &str, text: &str) -> Option<Vec<[f64; 2]>> {
        let rows: Vec<Vec<f64>> = serde_json::from_str(text).ok()?;
        let mut vertices = Vec::with_capacity(rows.len());
        for row in rows {
            let [lon, lat] = row.as_slice() else { return None };
            if !on_globe(*lon, *lat) {
                return None;
            }
            vertices.push([*lon, *lat]);
        }
        if collection == "regions" && vertices.len() > 1 && vertices.first() == vertices.last() {
            vertices.pop();
        }
        let valid = match collection {
            "positions" => vertices.len() == 1,
            "routes" => vertices.len() >= 2,
            _ => vertices.iter().enumerate().filter(|(at, vertex)| !vertices[..*at].contains(vertex)).count() >= 3,
        };
        valid.then_some(vertices)
    }

    /// 🧮️ The document edit of one `drawFeature`, or why it is refused.
    pub fn apply(payload: &DrawFeature, document: &GisMapSnapshot) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        let (Some((_, _, _, prefix)), Some(before)) = (GIS_MAP_FEATURE_COLLECTIONS.iter().find(|(id, _, _, _)| *id == payload.collection), collection_features(document, &payload.collection)) else {
            return Err(unknown_collection(&payload.collection));
        };
        let vertices = vertices(&payload.collection, &payload.coordinates).ok_or_else(|| tool_refusal("gis.map.geometry-invalid"))?;
        let id = minted_feature_id(before, prefix);
        let label = if payload.label.trim().is_empty() { id.clone() } else { payload.label.trim().to_string() };
        let data = match payload.collection.as_str() {
            "positions" => json!({ "id": id, "label": label, "kind": "marker", "lon": vertices[0][0], "lat": vertices[0][1] }),
            "routes" => json!({ "id": id, "label": label, "kind": "marker", "points": vertices }),
            _ => json!({ "id": id, "label": label, "kind": "marker", "ring": vertices }),
        };
        let item = MapFeature { id, data: DslValue::from(&data) };
        Ok(Emit::mutations(create_operation(&payload.collection, before.len(), item).into_iter().collect()))
    }
}
//#endregion 🔖️DrawFeature

//#region 🔖️EditVertex
pub mod edit_vertex {
    use super::*;

    /// 📍️ Moves, inserts or deletes one vertex of a route (`points`) or of a region ring; `ring` is 0 for the outer ring and
    /// `n` for the region's `n`th hole, and `index` counts the open vertex list the map overlay shows. A hole left with fewer
    /// than three vertices is removed.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "edit-vertex")]
    pub struct EditVertex {
        pub collection: String,
        pub feature_id: String,
        pub operation: String,
        pub ring: u32,
        pub index: u32,
        pub lon: f64,
        pub lat: f64,
    }

    pub fn handle(payload: &EditVertex, doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        apply(payload, doc.snapshot)
    }

    /// 🚚️ The vertex at its new place, keeping the ordinates after longitude and latitude.
    fn moved(vertex: &DslValue, lon: f64, lat: f64) -> DslValue {
        let rest = vertex.as_array().into_iter().flat_map(|ordinates| ordinates.iter().skip(2).cloned());
        DslValue::Array([DslValue::float(lon), DslValue::float(lat)].into_iter().chain(rest).collect())
    }

    /// 🧮️ The document edit of one `editVertex`, or why it is refused.
    pub fn apply(payload: &EditVertex, document: &GisMapSnapshot) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        let features = collection_features(document, &payload.collection).ok_or_else(|| unknown_collection(&payload.collection))?;
        let (key, minimum) = match payload.collection.as_str() {
            "routes" => ("points", 2),
            "regions" => ("ring", 3),
            _ => return Err(refusal("app.command.invalid-args", "only routes and regions have editable vertices")),
        };
        let target = features.iter().find(|feature| feature.id == payload.feature_id).ok_or_else(|| missing_feature(&payload.collection, &payload.feature_id))?;
        let entries = data_entries(target);
        let key = if entry_value(&entries, key).is_none() && entry_value(&entries, "points").is_some() { "points" } else { key };
        let hole = (payload.ring as usize).checked_sub(1);
        let mut holes = entry_value(&entries, "holes").and_then(DslValue::as_array).map(<[DslValue]>::to_vec).unwrap_or_default();
        let stored = match hole {
            None => entry_value(&entries, key),
            Some(at) if payload.collection == "regions" => Some(holes.get(at).ok_or_else(|| tool_refusal("gis.map.vertex-invalid"))?),
            Some(_) => return Err(tool_refusal("gis.map.vertex-invalid")),
        };
        let mut vertices = stored.and_then(DslValue::as_array).map(<[DslValue]>::to_vec).ok_or_else(|| refusal("gis.map.geometry-missing", format!("feature \"{}\" has no vertices", target.id)))?;
        let place = |vertex: &DslValue| vertex.as_array().map(|ordinates| (ordinates.first().and_then(DslValue::as_f64), ordinates.get(1).and_then(DslValue::as_f64)));
        if payload.collection == "regions" && vertices.len() > 1 && vertices.first().map(&place) == vertices.last().map(&place) {
            vertices.pop();
        }
        let index = payload.index as usize;
        let inside = on_globe(payload.lon, payload.lat);
        match payload.operation.as_str() {
            "move" if index < vertices.len() && inside => vertices[index] = moved(&vertices[index], payload.lon, payload.lat),
            "insert" if index <= vertices.len() && inside => vertices.insert(index, DslValue::Array(vec![DslValue::float(payload.lon), DslValue::float(payload.lat)])),
            "delete" if index < vertices.len() && (vertices.len() > minimum || hole.is_some()) => {
                vertices.remove(index);
            }
            _ => return Err(tool_refusal("gis.map.vertex-invalid")),
        }
        let operation = match hole {
            None => changed_property_operation(&payload.collection, target, &entries, key, DslValue::Array(vertices)),
            Some(at) => {
                if vertices.len() < minimum {
                    holes.remove(at);
                } else {
                    holes[at] = DslValue::Array(vertices);
                }
                if holes.is_empty() {
                    remove_property_operation(&payload.collection, &target.id, "holes")
                } else {
                    changed_property_operation(&payload.collection, target, &entries, "holes", DslValue::Array(holes))
                }
            }
        };
        Ok(Emit::mutations(operation.into_iter().collect()))
    }
}
//#endregion 🔖️EditVertex

//#region 🔖️SetFeatureStyle
pub mod set_feature_style {
    use super::*;

    /// 🎨️ Sets or removes (empty `value`) one drawing style of a feature: `color`, `width` (stored as `stroke_width`) or `opacity`.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "set-feature-style")]
    pub struct SetFeatureStyle {
        pub collection: String,
        pub feature_id: String,
        pub key: String,
        pub value: String,
    }

    pub fn handle(payload: &SetFeatureStyle, doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        apply(payload, doc.snapshot)
    }

    /// 🧮️ The document edit of one `setFeatureStyle`, or why it is refused.
    pub fn apply(payload: &SetFeatureStyle, document: &GisMapSnapshot) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        let features = collection_features(document, &payload.collection).ok_or_else(|| unknown_collection(&payload.collection))?;
        let target = features.iter().find(|feature| feature.id == payload.feature_id).ok_or_else(|| missing_feature(&payload.collection, &payload.feature_id))?;
        let key = match payload.key.as_str() {
            "color" => "color",
            "width" => "stroke_width",
            "opacity" => "opacity",
            _ => return Err(tool_refusal("gis.map.style-invalid")),
        };
        let entries = data_entries(target);
        let text = payload.value.trim();
        if text.is_empty() {
            let removal = entry_value(&entries, key).and_then(|_| remove_property_operation(&payload.collection, &target.id, key));
            return Ok(Emit::mutations(removal.into_iter().collect()));
        }
        let number = || text.parse::<f64>().ok().filter(|number| number.is_finite());
        let value = match key {
            "color" => gis_map_is_style_color(text).then(|| DslValue::String(text.to_ascii_lowercase())),
            "stroke_width" => number().filter(|width| *width > 0.0).map(DslValue::float),
            _ => number().filter(|opacity| (0.0..=1.0).contains(opacity)).map(DslValue::float),
        }
        .ok_or_else(|| tool_refusal("gis.map.style-invalid"))?;
        if key != "color" && entry_value(&entries, key).and_then(DslValue::as_f64) == value.as_f64() {
            return Ok(Emit::default());
        }
        Ok(Emit::mutations(changed_property_operation(&payload.collection, target, &entries, key, value).into_iter().collect()))
    }
}
//#endregion 🔖️SetFeatureStyle

//#region 🔖️DuplicateSelection
/// 📏️ How far, in degrees of longitude and latitude, a copy sits from its original.
pub const GIS_MAP_DUPLICATE_OFFSET: f64 = 0.001;

/// 🧭️ The offset of one copy: towards north-east, turned back on an axis that would leave the globe.
fn duplicate_offset(vertices: &[[f64; 2]]) -> (f64, f64) {
    let toward = |axis: usize, limit: f64| if vertices.iter().any(|vertex| vertex[axis] + GIS_MAP_DUPLICATE_OFFSET > limit) { -GIS_MAP_DUPLICATE_OFFSET } else { GIS_MAP_DUPLICATE_OFFSET };
    (toward(0, 180.0), toward(1, 90.0))
}

/// 👯️ The payload of a copy: a new `id` and every geometry entry offset.
fn duplicated_data(collection: &str, feature: &MapFeature, id: &str) -> DslValue {
    let (delta_lon, delta_lat) = duplicate_offset(&crate::editor::gis2d::geometry::vertices(collection, &feature.data));
    let shifted = |value: &DslValue, delta: f64| value.as_f64().map_or_else(|| value.clone(), |number| DslValue::float(number + delta));
    let entries = data_entries(feature).into_iter().map(|(key, value)| {
        let value = match key.as_str() {
            "id" => DslValue::String(id.to_string()),
            "lon" => shifted(&value, delta_lon),
            "lat" => shifted(&value, delta_lat),
            "points" | "ring" => translate_points(&value, delta_lon, delta_lat),
            "holes" => translate_holes(&value, delta_lon, delta_lat),
            _ => value,
        };
        (key, value)
    });
    DslValue::Object(entries.collect())
}

/// 👯️ One `create-<noun>` per selected feature, appended under fresh ids, as one publication so one undo removes the copies.
pub fn duplicate_features(document: &GisMapSnapshot, ids: &[String]) -> Emit<GisMapMutation, NoConfigMutation> {
    let mut taken = taken_ids(document);
    let mut operations = Vec::new();
    for (collection, _, _, prefix) in GIS_MAP_FEATURE_COLLECTIONS {
        let features = collection_features(document, collection).unwrap_or_default();
        let mut index = features.len();
        for feature in features.iter().filter(|feature| ids.contains(&feature.id)) {
            let id = fresh_id(&mut taken, prefix, &mut 0);
            let data = duplicated_data(collection, feature, &id);
            operations.extend(create_operation(collection, index, MapFeature { id, data }));
            index += 1;
        }
    }
    Emit::mutations(operations)
}

pub mod duplicate_selection {
    use super::*;

    /// 👯️ Copies every selected feature. Like `deleteSelection`, the dispatchers that hold the selection pass it to
    /// [`super::duplicate_features`].
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "duplicate-selection")]
    pub struct DuplicateSelection {}

    pub fn handle(_payload: &DuplicateSelection, _doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}
//#endregion 🔖️DuplicateSelection
