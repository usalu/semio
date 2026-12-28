//! 🔍️ GIS 2D play app panel — the inspector: document statistics plus the selected layer or features.

use crate::editor::gis2d::modes::edit::windows::map::config::{layer_visible, MapWindowConfig};
use crate::editor::gis2d::commands::features::{property_text, GIS_MAP_PROPERTY_KEY_BYTES, GIS_MAP_STRUCTURAL_KEYS};
use crate::editor::gis2d::geometry::{collection_members, document_measures, feature_measures, format_area, format_length, summed_measures};
use crate::editor::gis2d::terminology::{gis2d_layer_label, Gis2dPlayLabels};
use crate::editor::gis2d::{gis2d_action, ui_label, ui_value_map, ui_value_text, Gis2dInteractionSnapshot, GIS2D_PLAY_APP_ID, GIS_MAP_LAYER_IDS};
use crate::{GisMapSnapshot, MapFeature, GIS_MAP_SCHEMA};
use semio_framework_value::{DslValue, Number};
use semio_ui_contract::{BuiltNode, UiText};
use semio_plugin::plugin_app_close_prelude::{InputKind, Trigger};
use semio_plugin::{Buildable, HasBase, HasChildren};
use semio_plugin::tree_item_desc;
use semio_plugin::tree_item_with_action;
use semio_plugin::plugin_app_close_prelude::RowActionPlacement;
use semio_plugin::{row_action, row_target};
use semio_plugin::ui_node_list;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::{PanelTreeBuilder, TreeWindows};
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;

//#region 🔖️Constants
pub const GIS2D_PLAY_BODY_INSPECTION: &str = "gis2d.play.inspection";
/// 🎨️ The drawing styles of a feature: inspector row, payload key and `setFeatureStyle` key.
const STYLE_ROWS: [(&str, &str, &str); 3] = [("gis2d-play-inspector.feature.color", "color", "color"), ("gis2d-play-inspector.feature.width", "stroke_width", "width"), ("gis2d-play-inspector.feature.opacity", "opacity", "opacity")];
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
        group: PanelGroup::Details,
        body_key: Some(GIS2D_PLAY_BODY_INSPECTION.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🕹️ The document statistics — schema, each collection's extent, total length, total area, bounds, visible layers and
/// selection size — plus the detail of the live `"features"` selection: a layer pick adds the layer's name and
/// visibility, one feature pick its editable label and properties, geometry summary and delete verb, several feature
/// picks their counts, measures and bulk delete.
pub fn render(document: &GisMapSnapshot, cfg: &MapWindowConfig, interaction: &Gis2dInteractionSnapshot, labels: &Gis2dPlayLabels, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let visible_count = GIS_MAP_LAYER_IDS.iter().filter(|(id, _, _)| layer_visible(cfg, id)).count();
    let measures = document_measures(document);
    let decimal = labels.decimal_separator.as_str();
    let range = |low: f64, high: f64| format!("{low:.5}° – {high:.5}°").replace('.', decimal);
    let mut summary = vec![
        ("schema", labels.schema.as_str(), GIS_MAP_SCHEMA.to_string()),
        ("positions-count", labels.layer_positions.as_str(), document.positions.len().to_string()),
        ("routes-count", labels.layer_routes.as_str(), document.routes.len().to_string()),
        ("regions-count", labels.layer_regions.as_str(), document.regions.len().to_string()),
        ("total-length", labels.total_length.as_str(), format_length(measures.total.length_metres, decimal)),
        ("total-area", labels.total_area.as_str(), format_area(measures.total.area_square_metres, decimal)),
        ("visible-count", labels.layers_visible.as_str(), format!("{visible_count}/{}", GIS_MAP_LAYER_IDS.len())),
        ("selected-count", labels.selected.as_str(), interaction.ids.len().to_string()),
    ];
    if let Some(bounds) = measures.bounds {
        summary.push(("bounds-longitude", labels.bounds_longitude.as_str(), range(bounds.lon_min, bounds.lon_max)));
        summary.push(("bounds-latitude", labels.bounds_latitude.as_str(), range(bounds.lat_min, bounds.lat_max)));
    }
    let items = ui_node_list(summary.into_iter().map(|(id, label, value)| tree_item_desc(format!("gis2d-play-inspector.{id}"), ui_label(label)?, Some(value))))?;
    let builder = PanelTreeBuilder::new("gis2d-play-inspector")?.section("gis2d-play-inspector.summary", Some(ui_label(labels.map_view.as_str())?), true, items)?;
    if let Some(layer) = interaction.selected_layer() {
        let visible = if layer_visible(cfg, layer) { labels.yes.as_str() } else { labels.no.as_str() };
        let layer_items = ui_node_list([
            tree_item_desc("gis2d-play-inspector.layer.label", ui_label(labels.feature_label.as_str())?, Some(gis2d_layer_label(layer, labels).to_string())),
            tree_item_desc("gis2d-play-inspector.layer.visible", ui_label(labels.visible.as_str())?, Some(visible.to_string())),
        ])?;
        return builder.section("gis2d-play-inspector.layer", Some(ui_label(labels.map_layer.as_str())?), true, layer_items)?.build();
    }
    if interaction.ids.is_empty() {
        return builder.build();
    }
    if interaction.ids.len() > 1 {
        let rows = selection_rows(document, &interaction.ids, labels)?;
        return builder.section("gis2d-play-inspector.selection", Some(ui_label(labels.selection.as_str())?), true, ui_node_list(rows.into_iter().map(Ok))?)?.build();
    }
    let rows = feature_rows(document, &interaction.ids[0], labels)?;
    let builder = builder.section("gis2d-play-inspector.feature", Some(ui_label(labels.feature.as_str())?), true, ui_node_list(rows.into_iter().map(Ok))?)?;
    let id = &interaction.ids[0];
    let Some((collection, feature)) = collection_members(document).find(|(_, feature)| feature.id == *id) else { return builder.build() };
    let editable = editable_properties(feature, labels);
    builder.window_section(windows, "gis2d-play-inspector.properties", None, true, &editable, |(key, value)| {
        let address = || ui_value_map([("collection", ui_value_text(collection)?), ("featureId", ui_value_text(id)?), ("key", ui_value_text(key)?) ]);
        attribute_row(key, &shown_property(value, labels).expect("eligible property"), id, address()?, address()?, labels)
    })?.build()
}

fn admission() -> semio_plugin::PluginAssemblyError {
    semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "gis inspector row admission failed")
}

fn text(value: &str) -> semio_plugin::UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(admission)
}

fn row(id: &str, label: &str, value: String) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    tree_item_desc(id, ui_label(label)?, Some(value))
}

/// ✍️ One text field that commits its value through `action` on blur or Enter; the draft is kept per feature.
fn input_row(id: &str, label: &str, value: &str, feature: &str, action: &str, args: semio_plugin::UiValue) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    semio_ui_contract::tree_item(ui_label(label)?)
        .try_id(id)
        .map_err(|_| admission())?
        .try_child(input_control(id, label, value, feature, action, args)?)
        .map_err(|_| admission())?
        .try_build()
        .map_err(|_| admission())
}

/// ✂️ How many characters of a text too long for a field are shown.
const LONG_TEXT_SHOWN: usize = 80;

/// ✂️ The start of a text that is too long to be edited here, and how long it is.
fn long_text_start(value: &str) -> String {
    format!("{}… ({})", value.chars().take(LONG_TEXT_SHOWN).collect::<String>(), value.chars().count())
}

/// 🏷️ The text field of one attribute with the row action that removes it; a text no field can hold is shown shortened, so
/// that editing it here cannot cut it.
fn attribute_row(key: &str, value: &str, feature: &str, args: semio_plugin::UiValue, target: semio_plugin::UiValue, labels: &Gis2dPlayLabels) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let id = format!("gis2d-play-inspector.feature.property.{key}");
    let row = semio_ui_contract::tree_item(ui_label(key)?).try_id(&id).map_err(|_| admission())?;
    let row = if UiText::try_from_str(value).is_some() {
        row.try_child(input_control(&id, key, value, feature, "setFeatureProperty", args)?).map_err(|_| admission())?
    } else {
        row.description(text(&long_text_start(value))?)
    };
    row.target(row_target(GIS2D_PLAY_APP_ID, Some(target), None)?)
        .try_row_action(row_action("trash-2", labels.remove_attribute.as_str(), "removeFeatureProperty", RowActionPlacement::Row)?)
        .map_err(|(_, _)| admission())?
        .try_build()
        .map_err(|_| admission())
}

/// 🖊️ The text field itself.
fn input_control(id: &str, label: &str, value: &str, feature: &str, action: &str, args: semio_plugin::UiValue) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let (action, args) = gis2d_action(action, Some(args))?;
    semio_ui_contract::input(InputKind::Text)
        .value(text(value)?)
        .commit(text("blur")?)
        .draft_target(text(&format!("{id}:{feature}"))?)
        .try_label(label)
        .map_err(|_| admission())?
        .try_id(format!("{id}.input"))
        .map_err(|_| admission())?
        .try_on_with(Trigger::Commit, action, args.ok_or_else(admission)?)
        .map_err(|_| admission())?
        .try_build()
        .map_err(|_| admission())
}

/// 🎨️ One drawing style of a feature: a colour picker with its hex field, or a bounded number. An unset style says so
/// in its caption and field; a set one offers the row action returning it to the layer default.
fn style_row(id: &str, caption: &str, key: &str, value: Option<&str>, feature: &str, [first, second, reset]: [semio_plugin::UiValue; 3], labels: &Gis2dPlayLabels) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let control = if key == "color" { colour_control(id, caption, value, feature, [first, second], labels)? } else { number_control(id, caption, key, value, feature, first, labels)? };
    let caption = match value {
        Some(_) => caption.to_string(),
        None => format!("{caption} · {}", labels.layer_default.as_str()),
    };
    let item = semio_ui_contract::tree_item(ui_label(&caption)?).try_id(id).map_err(|_| admission())?.try_child(control).map_err(|_| admission())?;
    if value.is_none() {
        return item.try_build().map_err(|_| admission());
    }
    item.target(row_target(GIS2D_PLAY_APP_ID, Some(reset), None)?)
        .try_row_action(row_action("rotate-ccw", labels.use_layer_default.as_str(), "setFeatureStyle", RowActionPlacement::Row)?)
        .map_err(|(_, _)| admission())?
        .try_build()
        .map_err(|_| admission())
}

/// 🌈️ The swatch and hex field of [`semio_ui_contract::color_input`]; while unset the hex field reads the layer default.
fn colour_control(id: &str, caption: &str, value: Option<&str>, feature: &str, [swatch, hex]: [semio_plugin::UiValue; 2], labels: &Gis2dPlayLabels) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let channel = |at: usize| value.and_then(|value| value.get(at..at + 2)).and_then(|pair| u8::from_str_radix(pair, 16).ok()).map_or(0.5, |byte| f64::from(byte) / 255.0);
    let (action, _) = gis2d_action("setFeatureStyle", None)?;
    let bindings = std::cell::RefCell::new(vec![hex, swatch]);
    let group = semio_ui_contract::color_input(ui_label(caption)?, semio_ui_contract::ColorInputLabels { hex: ui_label(labels.style_color_value.as_str())?, alpha: ui_label(labels.style_opacity.as_str())? })
        .try_color(&[channel(1), channel(3), channel(5)], false, |input| {
            let Some(args) = bindings.borrow_mut().pop() else { return Err(input) };
            input.commit(semio_ui_contract::UiText::clipped("blur")).try_on_with(Trigger::Commit, action.clone(), args).map_err(|(input, _)| input)
        }, Ok)
        .map_err(|_| admission())?;
    let mut node: BuiltNode = group.try_id(format!("{id}.input")).map_err(|_| admission())?.into();
    let field = node.children.get_mut(1).ok_or_else(admission)?;
    if let semio_ui_contract::Component::Input(props) = &mut field.component {
        props.draft_target = Some(text(&format!("{id}:{feature}"))?);
        if value.is_none() {
            props.presentation = Some(text(labels.layer_default.as_str())?);
        }
    }
    Ok(node)
}

/// 🔢️ A width from 0.1 to 64 pixels or an opacity from 0 to 1; empty while the layer default applies.
fn number_control(id: &str, caption: &str, key: &str, value: Option<&str>, feature: &str, args: semio_plugin::UiValue, labels: &Gis2dPlayLabels) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let (low, high, step) = if key == "width" { (0.1, 64.0, 0.1) } else { (0.0, 1.0, 0.05) };
    let (action, args) = gis2d_action("setFeatureStyle", Some(args))?;
    semio_ui_contract::input(InputKind::Number)
        .value(text(value.unwrap_or_default())?)
        .placeholder(ui_label(labels.layer_default.as_str())?)
        .min(low)
        .max(high)
        .step(step)
        .commit(text("blur")?)
        .draft_target(text(&format!("{id}:{feature}"))?)
        .try_label(caption)
        .map_err(|_| admission())?
        .try_id(format!("{id}.input"))
        .map_err(|_| admission())?
        .try_on_with(Trigger::Commit, action, args.ok_or_else(admission)?)
        .map_err(|_| admission())?
        .try_build()
        .map_err(|_| admission())
}

/// 🧹️ Counts, measures and the bulk delete of a multi-feature selection.
fn selection_rows(document: &GisMapSnapshot, ids: &[String], labels: &Gis2dPlayLabels) -> semio_plugin::UiAssemblyResult<Vec<BuiltNode>> {
    let selected: Vec<(&str, &MapFeature)> = collection_members(document).filter(|(_, feature)| ids.contains(&feature.id)).collect();
    let decimal = labels.decimal_separator.as_str();
    let total = summed_measures(selected.iter().copied());
    let mut rows = Vec::new();
    for (collection, label) in [("positions", labels.layer_positions.as_str()), ("routes", labels.layer_routes.as_str()), ("regions", labels.layer_regions.as_str())] {
        let count = selected.iter().filter(|(member, _)| *member == collection).count();
        if count > 0 {
            rows.push(row(&format!("gis2d-play-inspector.selection.{collection}"), label, count.to_string())?);
        }
    }
    rows.push(row("gis2d-play-inspector.selection.vertices", labels.vertices.as_str(), total.vertices.to_string())?);
    rows.push(row("gis2d-play-inspector.selection.length", labels.length.as_str(), format_length(total.length_metres, decimal))?);
    rows.push(row("gis2d-play-inspector.selection.area", labels.area.as_str(), format_area(total.area_square_metres, decimal))?);
    rows.push(tree_item_with_action("gis2d-play-inspector.selection.delete", ui_label(labels.delete_selection.as_str())?, None, gis2d_action("deleteSelection", None)?)?);
    Ok(rows)
}

/// 🔎️ The editable label, kind, geometry summary, editable properties and delete verb of one selected feature.
fn feature_rows(document: &GisMapSnapshot, id: &str, labels: &Gis2dPlayLabels) -> semio_plugin::UiAssemblyResult<Vec<BuiltNode>> {
    let found = collection_members(document).find(|(_, feature)| feature.id == id);
    let kind = match found {
        Some(("positions", _)) => labels.kind_position.as_str(),
        Some(("routes", _)) => labels.kind_route.as_str(),
        Some(("regions", _)) => labels.kind_region.as_str(),
        _ => labels.kind_unknown.as_str(),
    };
    let mut rows = vec![row("gis2d-play-inspector.feature.kind", labels.feature_kind.as_str(), kind.to_string())?, row("gis2d-play-inspector.feature.id", labels.identifier.as_str(), id.to_string())?];
    let Some((collection, feature)) = found else { return Ok(rows) };
    let address = |key: Option<&str>| -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
        let mut entries = vec![("collection", ui_value_text(collection)?), ("featureId", ui_value_text(id)?)];
        if let Some(key) = key {
            entries.push(("key", ui_value_text(key)?));
        }
        ui_value_map(entries)
    };
    let decimal = labels.decimal_separator.as_str();
    let properties = feature.data.as_object();
    if properties.is_some() {
        let label = match feature.data.get("label") {
            None => Some(""),
            Some(value) => value.as_str(),
        };
        if let Some(label) = label.filter(|label| UiText::try_from_str(label).is_some()) {
            rows.push(input_row("gis2d-play-inspector.feature.label", labels.feature_label.as_str(), label, id, "renameFeature", address(None)?)?);
        }
    }
    if collection == "positions" {
        for (row_id, key, label) in [("gis2d-play-inspector.feature.longitude", "lon", labels.feature_longitude.as_str()), ("gis2d-play-inspector.feature.latitude", "lat", labels.feature_latitude.as_str())] {
            if let Some(value) = feature.data.get(key).and_then(coordinate_text) {
                rows.push(row(row_id, label, value)?);
            }
        }
    }
    let measures = feature_measures(collection, &feature.data);
    if collection != "positions" {
        rows.push(row("gis2d-play-inspector.feature.vertices", labels.vertices.as_str(), measures.vertices.to_string())?);
    }
    if collection == "routes" {
        rows.push(row("gis2d-play-inspector.feature.length", labels.length.as_str(), format_length(measures.length_metres, decimal))?);
    }
    if collection == "regions" {
        rows.push(row("gis2d-play-inspector.feature.area", labels.area.as_str(), format_area(measures.area_square_metres, decimal))?);
    }
    if properties.is_some() {
        for ((row_id, data_key, style_key), label) in STYLE_ROWS.into_iter().zip([labels.style_color.as_str(), labels.style_width.as_str(), labels.style_opacity.as_str()]) {
            let value = feature.data.get(data_key).and_then(property_text).filter(|value| UiText::try_from_str(value).is_some());
            rows.push(style_row(row_id, label, style_key, value.as_deref(), id, [address(Some(style_key))?, address(Some(style_key))?, ui_value_map([("collection", ui_value_text(collection)?), ("featureId", ui_value_text(id)?), ("key", ui_value_text(style_key)?), ("value", ui_value_text("")?)])?], labels)?);
        }
    }
    if let Some(entries) = properties {
        let draft = format!("{id}:{}", entries.len());
        rows.push(input_row("gis2d-play-inspector.feature.attribute", labels.new_attribute.as_str(), "", &draft, "addFeatureProperty", address(None)?)?);
    }
    rows.push(tree_item_with_action("gis2d-play-inspector.feature.delete", ui_label(labels.delete_feature.as_str())?, None, gis2d_action("deleteFeature", Some(address(None)?))?)?);
    Ok(rows)
}

fn shown_property(value: &DslValue, labels: &Gis2dPlayLabels) -> Option<String> {
    match value {
        DslValue::Bool(flag) => Some(if *flag { labels.yes.as_str() } else { labels.no.as_str() }.to_string()),
        value => property_text(value),
    }
}

fn editable_properties<'a>(feature: &'a MapFeature, labels: &Gis2dPlayLabels) -> Vec<(&'a str, &'a DslValue)> {
    feature.data.as_object().into_iter().flatten()
        .filter(|(key, _)| !GIS_MAP_STRUCTURAL_KEYS.contains(&key.as_str()) && !STYLE_ROWS.iter().any(|(_, styled, _)| *styled == key.as_str()) && key.len() <= GIS_MAP_PROPERTY_KEY_BYTES)
        .filter(|(_, value)| matches!(value, DslValue::String(_)) || shown_property(value, labels).is_some_and(|text| UiText::try_from_str(&text).is_some()))
        .map(|(key, value)| (key.as_str(), value)).collect()
}

/// 🔢️ Formats coordinates without widening integers to floating point.
fn coordinate_text(value: &DslValue) -> Option<String> {
    match value {
        DslValue::Number(Number::UInt(value)) => Some(value.to_string()),
        DslValue::Number(Number::Int(value)) => Some(value.to_string()),
        DslValue::Number(Number::Float(value)) if value.is_finite() => Some(value.to_string()),
        _ => None,
    }
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
