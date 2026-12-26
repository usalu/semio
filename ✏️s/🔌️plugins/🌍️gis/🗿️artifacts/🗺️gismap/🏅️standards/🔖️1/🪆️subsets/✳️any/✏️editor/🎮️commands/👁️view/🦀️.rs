//! 👁️ GIS 2D play app commands — camera, layer visibility/weight and the render/style/LOD display
//! vocabulary. Exact-window publication is performed by the retained app route.

use crate::standards::v1::subsets::any::schema::mutations::GisMapMutation;
use crate::GisMapSnapshot;
use crate::editor::gis2d::geometry::{collection_members, vertices};
use crate::editor::gis2d::maphost::{focused_camera, framed_camera};
use crate::editor::gis2d::modes::edit::windows::map::config::MapWindowConfig;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin, NoConfig, NoConfigMutation};
use semio_framework_value_derive::{FromValue, ToValue};
#[cfg(test)]
use serde::{Deserialize, Serialize};

//#region 🔖️ToggleLayerVisibility
pub mod toggle_layer_visibility {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "toggle-layer-visibility")]
    pub struct ToggleLayerVisibility {
        pub layer_id: String,
    }

    pub fn handle(_payload: &ToggleLayerVisibility, _doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}
//#endregion 🔖️ToggleLayerVisibility

//#region 🔖️ToggleSnapping
pub mod toggle_snapping {
    use super::*;

    /// 🧲️ Switches vertex snapping of the exact map window on or off.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "toggle-snapping")]
    pub struct ToggleSnapping {}

    pub fn handle(_payload: &ToggleSnapping, _doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}
//#endregion 🔖️ToggleSnapping

//#region 🔖️FitWorld
pub mod fit_world {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "fit-world")]
    pub struct FitWorld {}

    pub fn handle(_payload: &FitWorld, _doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}
//#endregion 🔖️FitWorld

//#region 🔖️SetCamera
pub mod set_camera {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "camera")]
    pub struct SetCamera {
        pub camera_json: String,
    }

    pub fn handle(_payload: &SetCamera, _doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}
//#endregion 🔖️SetCamera

//#region 🔖️SetRenderMode
pub mod set_render_mode {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "render-mode")]
    pub struct SetRenderMode {
        pub value: String,
    }

    pub fn handle(_payload: &SetRenderMode, _doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}
//#endregion 🔖️SetRenderMode

//#region 🔖️SetVectorStyle
pub mod set_vector_style {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "vector-style")]
    pub struct SetVectorStyle {
        pub value: String,
    }

    pub fn handle(_payload: &SetVectorStyle, _doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}
//#endregion 🔖️SetVectorStyle

//#region 🔖️SetLodMode
pub mod set_lod_mode {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "lod-mode")]
    pub struct SetLodMode {
        pub value: String,
    }

    pub fn handle(_payload: &SetLodMode, _doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}
//#endregion 🔖️SetLodMode

//#region 🔖️FocusFeature
/// 🕹️ Relocated from the deleted `🎮️commands/🗂️selection` node (ticket
/// 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM): frames the camera on one named feature —
/// never reads or writes selection state, so it survives the mechanism migration unchanged.
pub mod focus_feature {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "focus-feature")]
    pub struct FocusFeature {
        pub feature_id: String,
        pub feature_kind: String,
    }

    pub fn handle(_payload: &FocusFeature, _doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }

    /// 🎥️ The camera focusing the feature `payload` names, `None` when the document has no such feature with a vertex.
    pub fn camera(payload: &FocusFeature, document: &GisMapSnapshot) -> Option<String> {
        let (collection, feature) = collection_members(document).find(|(collection, feature)| feature.id == payload.feature_id && collection.strip_suffix('s') == Some(payload.feature_kind.as_str()))?;
        focused_camera(&vertices(collection, &feature.data))
    }
}
//#endregion 🔖️FocusFeature

//#region 🔖️SetLayerStrokeScale
pub mod set_layer_stroke_scale {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "layer-stroke-scale")]
    pub struct SetLayerStrokeScale {
        pub layer_id: String,
        pub value: f64,
    }

    pub fn handle(_payload: &SetLayerStrokeScale, _doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}
//#endregion 🔖️SetLayerStrokeScale

//#region 🔖️GoTo
pub mod go_to {
    use super::*;

    /// 🧭️ Moves the camera to the features named by a whole or partial id or caption, or to `latitude, longitude`.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "go-to")]
    pub struct GoTo {
        pub query: String,
    }

    pub fn handle(payload: &GoTo, doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        match targets(&payload.query, doc.snapshot) {
            Some(_) => Ok(Emit::default()),
            None => Err(Fault::new(FaultOrigin::App, FaultCode::new("gis.map.place-unknown"), format!("no feature or coordinate matches \"{}\"", payload.query))),
        }
    }

    /// 🔡️ `text` trimmed, lower case and without Latin diacritics, the Rust twin of the map host's `foldPlaceText`.
    pub fn fold(text: &str) -> String {
        const ACCENTED: [(char, &str); 20] = [
            ('a', "àáâãäåāăąǎǟǡǻȁȃȧ"), ('c', "çćĉċč"), ('d', "ďđð"), ('e', "èéêëēĕėęěȅȇȩ"), ('g', "ĝğġģǧǵ"), ('h', "ĥħȟ"), ('i', "ìíîïĩīĭįıǐȉȋ"), ('j', "ĵǰ"), ('k', "ķǩ"), ('l', "ĺļľŀł"),
            ('n', "ñńņňǹ"), ('o', "òóôõöøōŏőơǒǫǭǿȍȏȫȭȯȱ"), ('r', "ŕŗřȑȓ"), ('s', "śŝşšș"), ('t', "ţťŧț"), ('u', "ùúûüũūŭůűųưǔǖǘǚǜȕȗ"), ('w', "ŵ"), ('y', "ýÿŷȳ"), ('z', "źżž"), ('ǣ', "ǽ"),
        ];
        let mut folded = String::with_capacity(text.len());
        for letter in text.trim().chars().flat_map(char::to_lowercase) {
            match letter {
                '\u{300}'..='\u{36f}' => {}
                'ß' => folded.push_str("ss"),
                'æ' => folded.push_str("ae"),
                'œ' => folded.push_str("oe"),
                'þ' => folded.push_str("th"),
                _ => folded.push(ACCENTED.iter().find(|(_, accented)| accented.contains(letter)).map_or(letter, |(base, _)| *base)),
            }
        }
        folded
    }

    /// 🥇️ The places `query` names among `(id, captions)`, best first, as `(tier, id)`: exact 0, prefix 1, substring 2;
    /// equal tiers are ordered by folded caption, then id.
    pub fn ranked<'a>(query: &str, places: impl IntoIterator<Item = (&'a str, Vec<&'a str>)>) -> Vec<(usize, &'a str)> {
        let wanted = fold(query);
        if wanted.is_empty() {
            return Vec::new();
        }
        let mut found: Vec<(usize, String, &'a str)> = places
            .into_iter()
            .filter_map(|(id, captions)| {
                let texts: Vec<String> = std::iter::once(id).chain(captions).map(fold).collect();
                let tier = [texts.contains(&wanted), texts.iter().any(|text| text.starts_with(&wanted)), texts.iter().any(|text| text.contains(&wanted))].iter().position(|matched| *matched)?;
                Some((tier, texts.get(1).unwrap_or(&texts[0]).clone(), id))
            })
            .collect();
        found.sort();
        found.into_iter().map(|(tier, _, id)| (tier, id)).collect()
    }

    /// 🔎️ The vertices `query` names: the feature with that id, else every feature captioned so, else the
    /// `latitude, longitude` pair, else every feature of the best partial match.
    pub fn targets(query: &str, document: &GisMapSnapshot) -> Option<Vec<[f64; 2]>> {
        let query = query.trim();
        if query.is_empty() {
            return None;
        }
        let places = ranked(query, collection_members(document).map(|(_, feature)| (feature.id.as_str(), ["name", "label"].iter().filter_map(|key| feature.data.get(key).and_then(semio_framework_value::DslValue::as_str)).collect())));
        let framed = |ids: &[&str]| Some(collection_members(document).filter(|(_, feature)| ids.contains(&feature.id.as_str())).flat_map(|(collection, feature)| vertices(collection, &feature.data)).collect::<Vec<_>>()).filter(|vertices| !vertices.is_empty());
        let best = |tier: usize| places.iter().filter(|(found, _)| *found == tier).map(|(_, id)| *id).collect::<Vec<_>>();
        if collection_members(document).any(|(_, feature)| feature.id == query) {
            return framed(&[query]);
        }
        let exact = best(0);
        if !exact.is_empty() {
            return framed(&exact);
        }
        let coordinates = query.split_once(',').and_then(|(latitude, longitude)| Some((latitude.trim().parse::<f64>().ok()?, longitude.trim().parse::<f64>().ok()?)));
        if let Some((latitude, longitude)) = coordinates {
            return ((-90.0..=90.0).contains(&latitude) && (-180.0..=180.0).contains(&longitude)).then(|| vec![[longitude, latitude]]);
        }
        places.first().and_then(|(tier, _)| framed(&best(*tier)))
    }

    /// 🎥️ The camera framing what `payload` names.
    pub fn camera(payload: &GoTo, document: &GisMapSnapshot) -> Option<String> {
        framed_camera(&targets(&payload.query, document)?, false)
    }
}
//#endregion 🔖️GoTo

//#region 🔖️FitSelection
pub mod fit_selection {
    use super::*;

    /// 🖼️ Frames the selected features, every feature when none is selected. A non-empty `area`
    /// (`"<west>,<south>,<east>,<north>"`, what an import added) is framed instead, unless it is already in view at a
    /// useful size.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "fit-selection")]
    pub struct FitSelection {
        pub area: String,
    }

    pub fn handle(_payload: &FitSelection, _doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }

    /// 📐️ The south-west and north-east corners an `area` names.
    fn corners(area: &str) -> Option<[[f64; 2]; 2]> {
        let edges = area.split(',').map(str::parse).collect::<Result<Vec<f64>, _>>().ok()?;
        let [west, south, east, north] = edges.as_slice() else { return None };
        Some([[*west, *south], [*east, *north]])
    }

    /// 🎥️ The camera framing the command's `area` (kept while the window already shows it usefully), or else the features
    /// named by `selected`, or else all features.
    pub fn camera(payload: &FitSelection, document: &GisMapSnapshot, selected: &[String]) -> Option<String> {
        if !payload.area.is_empty() {
            return framed_camera(&corners(&payload.area)?, true);
        }
        let any = collection_members(document).any(|(_, feature)| selected.contains(&feature.id));
        let points: Vec<[f64; 2]> = collection_members(document).filter(|(_, feature)| !any || selected.contains(&feature.id)).flat_map(|(collection, feature)| vertices(collection, &feature.data)).collect();
        framed_camera(&points, false)
    }
}
//#endregion 🔖️FitSelection

//#region 🧪️Tests
//#endregion 🧪️Tests

//#region 🔖️MoveLayer
pub mod move_layer {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "move-layer")]
    pub struct MoveLayer {
        pub layer_id: String,
        pub direction: String,
    }

    pub fn handle(_payload: &MoveLayer, _doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }

    /// 🔀️ The window's stored layer order after the move, skipping layers that are hidden or hold no features.
    pub fn order(payload: &MoveLayer, document: &GisMapSnapshot, config: &MapWindowConfig) -> Option<Vec<String>> {
        crate::tile_coordinates::gis_policy::gis_map_moved_layer_order(&config.layer_order, &payload.layer_id, &payload.direction, |id| {
            let features = match id {
                "positions" => &document.positions,
                "routes" => &document.routes,
                _ => &document.regions,
            };
            !features.is_empty() && crate::editor::gis2d::modes::edit::windows::map::config::layer_visible(config, id)
        })
    }
}
//#endregion 🔖️MoveLayer
