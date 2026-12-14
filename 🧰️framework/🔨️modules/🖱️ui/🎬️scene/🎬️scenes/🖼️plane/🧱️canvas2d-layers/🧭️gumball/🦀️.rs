//! 🧭️ Canvas2d gumball interaction records carried by one metadata layer.

use serde::Deserialize;

/// 🎛️ The handle set a gumball arms.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, protocol::value::RetireOwned)]
#[value(crate = "::protocol::value")]
#[retire_owned(always_ready)]
#[serde(rename_all = "camelCase")]
pub struct GumballConfig {
    pub move_axes: bool,
    pub rotate: bool,
    pub scale_axes: bool,
    pub scale_uniform: bool,
}

/// 🗺️ The affine map from model to layer units per axis: `layer = model × scale + offset`.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, protocol::value::RetireOwned)]
#[value(crate = "::protocol::value")]
#[retire_owned(always_ready)]
pub struct ModelToLayer {
    pub scale: [f64; 2],
    pub offset: [f64; 2],
}

/// 🤏️ Actions captured for the lifetime of a live gesture.
#[derive(Clone, Debug, PartialEq, Deserialize, protocol::value::RetireOwned)]
#[value(crate = "::protocol::value")]
#[retire_owned(always_ready)]
pub struct GumballGestureActions { pub translate: String, pub rotate: String, pub scale: String, pub abort: String }

/// 🧿️ The `gumball` record of a `meta:gumball` layer.
#[derive(Clone, Debug, PartialEq, Deserialize, protocol::value::RetireOwned)]
#[value(crate = "::protocol::value")]
#[retire_owned(always_ready)]
#[serde(rename_all = "camelCase")]
pub struct GumballMeta {
    pub active: bool,
    #[serde(default)]
    pub live_dispatch: bool,
    #[serde(default)]
    pub gesture_actions: Option<GumballGestureActions>,
    pub pivot_layer: [f64; 2],
    #[serde(default)]
    pub model_to_layer: Option<ModelToLayer>,
    #[serde(default)]
    pub bodies: Vec<[f64; 4]>,
    pub selection_ids: Vec<String>,
    pub config: GumballConfig,
}

