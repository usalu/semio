//! 🔽️ Map window option — the level-of-detail tier select.
//!
//! 🧭️ Single owner of the LOD vocabulary: the tier list is derived once here from the GIS map
//! policy's band table, and reused by the inspector panel's matching field and by the manifest's
//! `setLodMode` arg schema.

use crate::editor::gis2d::maphost;
use crate::editor::gis2d::modes::edit::windows::map::config::MapWindowConfig;
use crate::editor::gis2d::constants_and_io::gis2d_window_action;
use crate::editor::gis2d::terminology::{gis2d_labels, Gis2dPlayLabels};
use crate::GisMapSnapshot;
use semio_plugin::ActionArgOption;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::MeasureSelectItem;
use semio_plugin::WindowMeasure;
use crate::tile_coordinates::gis_policy::gis_map_lod_names;
use semio_framework_surface::tiled_map::MAP_LOD_MODE_AUTOMATIC;
use serde_json::Value;

//#region 🔖️Vocabulary
pub const GIS2D_LOD_MODE_MEASURE_ID: &str = "gis2d-play-window.lod-mode";

/// 🔭️ When LOD mode is automatic, the zoom-resolved band id for the config camera (same source as `MapHost::current_lod_json`).
pub fn resolved_automatic_lod_id(document: &GisMapSnapshot, cfg: &MapWindowConfig) -> Option<String> {
    if cfg.lod_mode != MAP_LOD_MODE_AUTOMATIC {
        return None;
    }
    let host = maphost::map_host_from(document, cfg);
    serde_json::from_str::<Value>(&host.current_lod_json())
        .ok()
        .and_then(|value| value.get("id").and_then(Value::as_str).map(str::to_string))
}

fn lod_band_labels() -> impl Iterator<Item = (&'static str, LocalizedLabel)> {
    gis_map_lod_names().into_iter().map(|(id, english, german)| (id, LocalizedLabel::native(english, german)))
}

fn lod_automatic_label(labels: &Gis2dPlayLabels, bands: &[(String, String)], document: &GisMapSnapshot, cfg: &MapWindowConfig) -> String {
    let base = labels.lod_automatic.as_str();
    resolved_automatic_lod_id(document, cfg)
        .and_then(|lod_id| bands.iter().find(|(id, _)| *id == lod_id))
        .map_or_else(|| base.to_string(), |(_, name)| format!("{base} ({name})"))
}

/// 🔽️ The automatic tier plus every LOD band, as `(value, label)` rows in the view's language.
pub fn lod_select_entries(view_state: &semio_plugin::ViewModel, document: &GisMapSnapshot, cfg: &MapWindowConfig) -> Vec<(String, String)> {
    let bands: Vec<(String, String)> = lod_band_labels().map(|(id, label)| (id.to_string(), label.resolve(view_state.terminology, view_state.locale).to_string())).collect();
    std::iter::once((MAP_LOD_MODE_AUTOMATIC.into(), lod_automatic_label(gis2d_labels(view_state), &bands, document, cfg))).chain(bands).collect()
}

/// 🔽️ The static LOD-mode choices for the palette arg schema: the automatic mode plus each LOD band.
pub fn lod_arg_options() -> Vec<ActionArgOption> {
    std::iter::once(ActionArgOption::new(MAP_LOD_MODE_AUTOMATIC, LocalizedLabel::native("Automatic", "Automatisch")))
        .chain(lod_band_labels().map(|(id, label)| ActionArgOption::new(id, label)))
        .collect()
}
//#endregion 🔖️Vocabulary

//#region 🔖️Option
pub fn measure(document: &GisMapSnapshot, cfg: &MapWindowConfig, view_state: &semio_plugin::ViewModel) -> WindowMeasure {
    let labels = gis2d_labels(view_state);
    WindowMeasure::Select {
        id: GIS2D_LOD_MODE_MEASURE_ID.into(),
        label: Some(labels.lod_mode.into()),
        value: cfg.lod_mode.clone(),
        items: lod_select_entries(view_state, document, cfg).into_iter().map(|(value, label)| MeasureSelectItem { id: value.clone(), value, label }).collect(),
        on_change: gis2d_window_action("setLodMode", None),
    }
}
//#endregion 🔖️Option

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
