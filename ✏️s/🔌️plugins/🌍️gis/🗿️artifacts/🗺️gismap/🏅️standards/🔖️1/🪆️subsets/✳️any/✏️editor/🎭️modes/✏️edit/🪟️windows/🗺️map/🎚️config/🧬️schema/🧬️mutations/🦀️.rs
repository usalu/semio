//! 🧬️ Transparent direct configuration mutation roster.

use crate::editor::gis2d::modes::edit::windows::map::config::{MapWindowConfig, MapWindowConfigDiff};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🧬️Leaves
#[path = "🧲️set-free-placement/🦀️.rs"]
mod set_free_placement;
#[path = "↕️set-layer-order/🦀️.rs"]
mod set_layer_order;
#[path = "🎥️set-camera/🦀️.rs"]
mod set_camera;
#[path = "📏️stroke-scale/🦀️.rs"]
mod set_layer_stroke_scale;
#[path = "👁️layer-visibility/🦀️.rs"]
mod set_layer_visibility;
#[path = "🔽️set-lod-mode/🦀️.rs"]
mod set_lod_mode;
#[path = "🖼️set-render-mode/🦀️.rs"]
mod set_render_mode;
#[path = "🎨️set-vector-style/🦀️.rs"]
mod set_vector_style;
#[path = "📊️set-table-view/🦀️.rs"]
mod set_table_view;
pub use set_camera::SetCamera;
pub use set_free_placement::SetFreePlacement;
pub use set_layer_order::SetLayerOrder;
pub use set_layer_stroke_scale::SetLayerStrokeScale;
pub use set_layer_visibility::SetLayerVisibility;
pub use set_lod_mode::SetLodMode;
pub use set_render_mode::SetRenderMode;
pub use set_table_view::SetTableView;
pub use set_vector_style::SetVectorStyle;
//#endregion 🧬️Leaves

//#region 🧬️Aggregate
#[derive(Clone, Debug, PartialEq, dsl::Mutations, semio_framework_dsl_record_derive::DslEnum, semio_framework_dsl_record_derive::DslReceiving, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "operation", rename_all = "camelCase", deny_unknown_fields)]
#[mutations(snapshot = MapWindowConfig, diff = MapWindowConfigDiff, schema = "gis.mapwindowcfg", reference = MapWindowConfig, reference_diff = MapWindowConfigDiff)]
pub enum MapWindowConfigMutation {
    SetLayerVisibility(SetLayerVisibility),
    SetCamera(SetCamera),
    SetRenderMode(SetRenderMode),
    SetVectorStyle(SetVectorStyle),
    SetLodMode(SetLodMode),
    SetLayerStrokeScale(SetLayerStrokeScale),
    SetLayerOrder(SetLayerOrder),
    SetFreePlacement(SetFreePlacement),
    SetTableView(SetTableView),
}
impl store::snapshot_clone_preparation::ConfigApplyMutation<MapWindowConfig> for MapWindowConfigMutation {
    fn exchange(self, post: &mut MapWindowConfig) -> Result<Self, (semio_framework_value::ValueError, Self)> {
        Ok(match self {
            Self::SetLayerVisibility(SetLayerVisibility { layer_id, visible }) => {
                let displaced = match visible {
                    Some(value) => post.layer_visibility.cold_insert(layer_id.clone(), value),
                    None => post.layer_visibility.cold_remove(&layer_id),
                };
                Self::SetLayerVisibility(SetLayerVisibility { layer_id, visible: displaced })
            }
            Self::SetCamera(SetCamera { camera_json }) => Self::SetCamera(SetCamera { camera_json: std::mem::replace(&mut post.camera_json, camera_json) }),
            Self::SetRenderMode(SetRenderMode { value }) => Self::SetRenderMode(SetRenderMode { value: std::mem::replace(&mut post.render_mode, value) }),
            Self::SetVectorStyle(SetVectorStyle { value }) => Self::SetVectorStyle(SetVectorStyle { value: std::mem::replace(&mut post.vector_style, value) }),
            Self::SetLodMode(SetLodMode { value }) => Self::SetLodMode(SetLodMode { value: std::mem::replace(&mut post.lod_mode, value) }),
            Self::SetLayerStrokeScale(SetLayerStrokeScale { layer_id, value }) => {
                let displaced = match value {
                    Some(scale) => post.layer_stroke_scale.cold_insert(layer_id.clone(), scale),
                    None => post.layer_stroke_scale.cold_remove(&layer_id),
                };
                Self::SetLayerStrokeScale(SetLayerStrokeScale { layer_id, value: displaced })
            }
            Self::SetLayerOrder(SetLayerOrder { order }) => Self::SetLayerOrder(SetLayerOrder { order: std::mem::replace(&mut post.layer_order, order) }),
            Self::SetFreePlacement(SetFreePlacement { value }) => Self::SetFreePlacement(SetFreePlacement { value: std::mem::replace(&mut post.free_placement, value) }),
            Self::SetTableView(SetTableView { value }) => Self::SetTableView(SetTableView { value: std::mem::replace(&mut post.table_view, value) }),
        })
    }
    fn payload_bytes(&self) -> usize {
        match self {
            Self::SetLayerVisibility(SetLayerVisibility { layer_id, .. }) | Self::SetLayerStrokeScale(SetLayerStrokeScale { layer_id, .. }) => layer_id.len(),
            Self::SetCamera(SetCamera { camera_json }) => camera_json.len(),
            Self::SetRenderMode(SetRenderMode { value }) | Self::SetVectorStyle(SetVectorStyle { value }) | Self::SetLodMode(SetLodMode { value }) | Self::SetTableView(SetTableView { value }) => value.len(),
            Self::SetLayerOrder(SetLayerOrder { order }) => order.iter().map(String::len).sum(),
            Self::SetFreePlacement(_) => 0,
        }
    }
}

//#endregion 🧬️Aggregate

//#region 🌉️TestBridge

//#endregion 🌉️TestBridge
