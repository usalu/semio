//! 🧬️ GIS map viewer window-config mutations — one verb per retained view field.

use super::{GisMapViewerCamera, GisMapViewerWindowConfig, GisMapViewerWindowConfigDiff};
#[path = "🎥️set-camera/🦀️.rs"]
mod set_camera;
#[path = "👁️set-layer-visibility/🦀️.rs"]
mod set_layer_visibility;
#[path = "🖼️set-render-mode/🦀️.rs"]
mod set_render_mode;
#[path = "🎨️set-vector-style/🦀️.rs"]
mod set_vector_style;
#[path = "🔽️set-lod-mode/🦀️.rs"]
mod set_lod_mode;
#[path = "↕️set-layer-order/🦀️.rs"]
mod set_layer_order;
pub use set_layer_order::SetLayerOrder;
pub use set_camera::SetCamera;
pub use set_layer_visibility::SetLayerVisibility;
pub use set_lod_mode::SetLodMode;
pub use set_render_mode::SetRenderMode;
pub use set_vector_style::SetVectorStyle;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_dsl_record_derive::DslReceiving, dsl::Mutations, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(tag = "kind", rename_all = "kebab-case")]
#[mutations(snapshot = GisMapViewerWindowConfig, diff = GisMapViewerWindowConfigDiff, schema = "gis.mapviewerwindowcfg", reference = GisMapViewerWindowConfig, reference_diff = GisMapViewerWindowConfigDiff)]
pub enum GisMapViewerWindowConfigMutation {
    #[dsl(key = "set-camera")]
    SetCamera(SetCamera),
    #[dsl(key = "set-layer-visibility")]
    SetLayerVisibility(SetLayerVisibility),
    #[dsl(key = "set-render-mode")]
    SetRenderMode(SetRenderMode),
    #[dsl(key = "set-vector-style")]
    SetVectorStyle(SetVectorStyle),
    #[dsl(key = "set-lod-mode")]
    SetLodMode(SetLodMode),
    #[dsl(key = "set-layer-order")]
    SetLayerOrder(SetLayerOrder),
}





impl store::snapshot_clone_preparation::ConfigApplyMutation<GisMapViewerWindowConfig> for GisMapViewerWindowConfigMutation {
    fn exchange(self, post: &mut GisMapViewerWindowConfig) -> Result<Self, (semio_framework_value::ValueError, Self)> {
        Ok(match self {
            Self::SetCamera(SetCamera { camera }) => Self::SetCamera(SetCamera { camera: std::mem::replace(&mut post.camera, camera) }),
            Self::SetLayerVisibility(change) => {
                let visible = !post.hidden_layers.contains(&change.layer_id);
                post.hidden_layers = change.hidden_after(&post.hidden_layers);
                Self::SetLayerVisibility(SetLayerVisibility { layer_id: change.layer_id, visible })
            }
            Self::SetRenderMode(SetRenderMode { value }) => Self::SetRenderMode(SetRenderMode { value: std::mem::replace(&mut post.render_mode, value) }),
            Self::SetVectorStyle(SetVectorStyle { value }) => Self::SetVectorStyle(SetVectorStyle { value: std::mem::replace(&mut post.vector_style, value) }),
            Self::SetLodMode(SetLodMode { value }) => Self::SetLodMode(SetLodMode { value: std::mem::replace(&mut post.lod_mode, value) }),
            Self::SetLayerOrder(SetLayerOrder { order }) => Self::SetLayerOrder(SetLayerOrder { order: std::mem::replace(&mut post.layer_order, order) }),
        })
    }
    fn payload_bytes(&self) -> usize {
        match self {
            Self::SetCamera(_) => 0,
            Self::SetLayerVisibility(SetLayerVisibility { layer_id, .. }) => layer_id.len(),
            Self::SetRenderMode(SetRenderMode { value }) | Self::SetVectorStyle(SetVectorStyle { value }) | Self::SetLodMode(SetLodMode { value }) => value.len(),
            Self::SetLayerOrder(SetLayerOrder { order }) => order.iter().map(String::len).sum(),
        }
    }
}
