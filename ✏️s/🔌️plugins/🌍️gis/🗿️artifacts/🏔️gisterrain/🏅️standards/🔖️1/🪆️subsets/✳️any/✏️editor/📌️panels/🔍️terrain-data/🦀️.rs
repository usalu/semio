//! 🔍️ Terrain data inspection for the mounted GIS editor.

use crate::GisTerrainSnapshot;
use semio_framework_surface::terrain::missing_samples::is_missing;
use semio_framework_value::DslValue;
use semio_plugin::{BuiltNode, PanelGroup, PanelTabDefinition, PanelTabKind, PanelTreeBuilder, TreeWindows, UiAssemblyResult, ViewModel, tree_item_desc, ui_node_list};
use semio_ui_locale::LocalizedLabel;

pub const BODY: &str = "gis3d.terrain.data";

/// 🧭️ Registers an inspection tab for stored elevation and GIS features.
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native("Terrain Data", "Geländedaten"),
        group: PanelGroup::Details,
        body_key: Some(BODY.into()),
        children: Vec::new(),
    }
}

fn bounded_text(value: &str) -> &str {
    &value[..value.floor_char_boundary(240)]
}

/// 🩹️ One elevation edit that gives every missing sample the given height: a disc about the centre covers the whole grid.
fn fill_missing_action((width, height): (usize, usize), metres: f64) -> UiAssemblyResult<(semio_plugin::ActionId, Option<semio_plugin::UiValue>)> {
    let refused = || semio_plugin::ui_assembly_error(BODY);
    let mut arguments = semio_plugin::UiMapBuilder::try_new().ok_or_else(refused)?;
    let operation = semio_plugin::UiValue::Text(semio_plugin::UiText::try_from_str("fill-missing").ok_or_else(refused)?);
    let whole = |value: usize| semio_plugin::UiValue::Number(value as f64);
    for (key, value) in [("operation", operation), ("column", whole(width / 2)), ("row", whole(height / 2)), ("radius", whole(width.max(height) - 1)), ("value", semio_plugin::UiValue::Number(metres))] {
        arguments.push(key.to_owned(), value).map_err(|_| refused())?;
    }
    semio_plugin::ActionFactory::new(crate::editor::gis3d::GIS3D_PLAY_APP_ID).action("editElevation", Some(semio_plugin::UiValue::Map(arguments.finish())))
}

/// 📊️ Renders the current document's grid, sample statistics and editable feature IDs.
pub fn render(document: &GisTerrainSnapshot, view: &ViewModel) -> UiAssemblyResult<BuiltNode> {
    let localize = |en, de| LocalizedLabel::native(en, de).resolve(view.terminology, view.locale).to_owned();
    let decimal = |text: String| if view.locale == semio_ui_locale::Locale::De { text.replace('.', ",") } else { text };
    let item = |id, en, de, value| tree_item_desc(id, localize(en, de), Some(value));
    let label = |text: String| semio_ui_contract::Label::try_from(text).map_err(|_| semio_plugin::ui_assembly_error(BODY));
    let mut data = PanelTreeBuilder::new(BODY)?;
    let windows = TreeWindows::for_body(view, BODY);
    if let Some(grid) = document.elevation_source.as_ref().filter(|grid| grid.is_valid()) {
        let [west, south, east, north] = grid.bounds;
        let mask = grid.missing_samples.as_deref();
        let (minimum, maximum, sum, present) = grid.rows_millimetres.iter().flatten().copied().enumerate()
            .filter(|(ordinal, _)| !is_missing(mask, *ordinal))
            .fold((i32::MAX, i32::MIN, 0_i64, 0_usize), |(low, high, sum, present), (_, height)| {
                (low.min(height), high.max(height), sum + i64::from(height), present + 1)
            });
        let dimensions = (grid.rows_millimetres[0].len(), grid.rows_millimetres.len());
        let absent = dimensions.0 * dimensions.1 - present;
        let mut items = Vec::with_capacity(7);
        items.push(item("grid-size", "Grid Size", "Rastergröße", format!("{} × {}", dimensions.0, dimensions.1)));
        if present > 0 {
            let minimum = f64::from(minimum) / 1000.0;
            let maximum = f64::from(maximum) / 1000.0;
            let mean = sum as f64 / (1000.0 * present as f64);
            items.push(item("grid-range", "Elevation Range", "Höhenbereich", decimal(format!("{minimum}–{maximum} m"))));
            items.push(item("grid-mean", "Mean Elevation", "Mittlere Höhe", decimal(format!("{mean:.3} m"))));
        }
        if absent > 0 {
            items.push(item("grid-missing-count", "Missing Samples", "Fehlende Rasterpunkte", absent.to_string()));
            if present > 0 {
                let mean = (sum as f64 / present as f64).round() / 1000.0;
                items.push(semio_plugin::tree_item_with_action("grid-fill-missing", localize("Fill Missing Samples", "Fehlende Rasterpunkte füllen"), Some(decimal(format!("{mean:.3} m"))), fill_missing_action(dimensions, mean)?));
            }
        }
        items.extend([
            item("grid-longitude", "Longitude Range", "Längengradbereich", decimal(format!("{west:.6}° → {east:.6}°"))),
            item("grid-latitude", "Latitude Range", "Breitengradbereich", decimal(format!("{south:.6}° → {north:.6}°"))),
        ]);
        let items = ui_node_list(items)?;
        data = data.section("elevation", Some(label(localize("Elevation", "Höhe"))?), true, items)?;
    } else {
        let items = ui_node_list([item("grid-empty", "Elevation Grid", "Höhenraster", localize("No grid loaded", "Kein Raster geladen"))])?;
        data = data.section("elevation", None, true, items)?;
    }
    if let Some(map) = &document.imported_map {
        for (id, en, de, features) in [
            ("positions", "Positions", "Positionen", &map.positions),
            ("routes", "Routes", "Routen", &map.routes),
            ("regions", "Regions", "Regionen", &map.regions),
        ] {
            let entries = features.iter().enumerate().filter_map(|(index, feature)| {
                let feature_id = feature.get("id")?.as_str()?;
                let name = feature.get("name").or_else(|| feature.get("label")).and_then(DslValue::as_str);
                Some((index, bounded_text(feature_id), name.filter(|name| *name != feature_id).map(bounded_text)))
            }).collect::<Vec<_>>();
            let heading = format!("{} ({})", localize(en, de), features.len());
            data = data.window_section(&windows, id, Some(label(heading)?), true, &entries, |(index, feature_id, description)| {
                tree_item_desc(format!("{id}-{index}"), *feature_id, description.map(str::to_owned))
            })?;
        }
    }
    data.build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::imported_map::ImportedMap;
    use semio_plugin::TreeWindowRequest;

    #[test]
    fn later_imported_features_are_available_through_the_window() {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let positions = (0..24).map(|i| DslValue::Object(vec![("id".into(), DslValue::String(format!("position-{i:02}")))] )).collect();
        let document = GisTerrainSnapshot { imported_map: Some(ImportedMap { positions, routes: Vec::new(), regions: Vec::new(), properties: Vec::new() }), ..Default::default() };
        let view = ViewModel { tree_windows: vec![TreeWindowRequest { body_key: BODY.into(), node_key: "positions".into(), open: Some(true), offset: 16, rows: 8 }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
        let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(render(&document, &view).unwrap())).unwrap();
        assert!(json.contains("\"total\":24") && json.contains("\"offset\":16"), "{json}");
        assert!(json.contains("position-23") && !json.contains("position-15"), "{json}");
    }
}
