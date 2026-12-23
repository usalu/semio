//! 🧭️ Anchors and layout of the shell schema: panel anchors, per-anchor values, the dock layout tree, dock state, extra window instances and icon names. See [`super`].

use super::*;

//#region 🧭️Anchor
/// 🧭️ The eight dock anchors a panel can attach to, clockwise from the top left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema, ToValue, FromValue)]
#[serde(rename_all = "kebab-case")]
#[value(crate = "::protocol::value", rename_all = "kebab-case")]
pub enum Anchor {
    TopLeft,
    TopMiddle,
    TopRight,
    RightMiddle,
    BottomRight,
    BottomMiddle,
    BottomLeft,
    LeftMiddle,
}

impl Anchor {
    pub const ALL: [Anchor; 8] = [Anchor::TopLeft, Anchor::TopMiddle, Anchor::TopRight, Anchor::RightMiddle, Anchor::BottomRight, Anchor::BottomMiddle, Anchor::BottomLeft, Anchor::LeftMiddle];
}

/// 🧭️ One value per [`Anchor`], a fixed struct so the wire keys are the anchor names.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema, ToValue, FromValue)]
#[serde(rename_all = "kebab-case")]
#[value(crate = "::protocol::value", rename_all = "kebab-case")]
pub struct ByAnchor<T> {
    pub top_left: T,
    pub top_middle: T,
    pub top_right: T,
    pub right_middle: T,
    pub bottom_right: T,
    pub bottom_middle: T,
    pub bottom_left: T,
    pub left_middle: T,
}

impl<T: Clone> ByAnchor<T> {
    pub fn uniform(value: T) -> Self {
        Self { top_left: value.clone(), top_middle: value.clone(), top_right: value.clone(), right_middle: value.clone(), bottom_right: value.clone(), bottom_middle: value.clone(), bottom_left: value.clone(), left_middle: value.clone() }
    }

    pub fn get(&self, anchor: Anchor) -> &T {
        match anchor {
            Anchor::TopLeft => &self.top_left,
            Anchor::TopMiddle => &self.top_middle,
            Anchor::TopRight => &self.top_right,
            Anchor::RightMiddle => &self.right_middle,
            Anchor::BottomRight => &self.bottom_right,
            Anchor::BottomMiddle => &self.bottom_middle,
            Anchor::BottomLeft => &self.bottom_left,
            Anchor::LeftMiddle => &self.left_middle,
        }
    }

    pub fn set(&mut self, anchor: Anchor, value: T) {
        match anchor {
            Anchor::TopLeft => self.top_left = value,
            Anchor::TopMiddle => self.top_middle = value,
            Anchor::TopRight => self.top_right = value,
            Anchor::RightMiddle => self.right_middle = value,
            Anchor::BottomRight => self.bottom_right = value,
            Anchor::BottomMiddle => self.bottom_middle = value,
            Anchor::BottomLeft => self.bottom_left = value,
            Anchor::LeftMiddle => self.left_middle = value,
        }
    }
}
//#endregion 🧭️Anchor

//#region 🧱️LayoutNode
/// 🧱️ How two child regions of a split are arranged.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(crate = "::protocol::value", rename_all = "camelCase")]
pub enum SplitOrientation {
    Horizontal,
    Vertical,
}

/// 🧱️ The window arrangement: windows at the leaves, tab stacks and nested splits above them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema, ToValue, FromValue)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[value(crate = "::protocol::value", tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum LayoutNode {
    Leaf { window_id: String },
    Stack { active_window_id: Option<String>, children: Vec<LayoutNode> },
    Split { orientation: SplitOrientation, children: Vec<LayoutNode>, sizes: Vec<f64> },
}

/// 🐳️ One tab of a docked panel: a leaf lists its `trees`, a branch its `children`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(crate = "::protocol::value", rename_all = "camelCase")]
pub struct DockTab {
    pub id: String,
    pub children: Vec<DockTab>,
    pub trees: Vec<String>,
}

/// 🦴️ A user's dock arrangement, one tab tree per anchor.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(crate = "::protocol::value", rename_all = "camelCase")]
pub struct DockSkeleton {
    pub anchors: ByAnchor<Vec<DockTab>>,
}

/// 🗂️ Restored dock UI state: the user's dock arrangement plus per-anchor visibility.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(crate = "::protocol::value", rename_all = "camelCase")]
pub struct DockUiState {
    pub dock: Option<DockSkeleton>,
    pub panels_visible: ByAnchor<bool>,
}
//#endregion 🧱️LayoutNode

//#region 🪟️Windows
/// 🪟️ One spawned/extra window instance (audit `ExtraWindowInstance`). `params` mirrors the same
/// free-form seed shape `OpenWindow`'s kernel effect carries.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(crate = "::protocol::value", rename_all = "camelCase")]
pub struct ExtraWindowInstance {
    pub window_id: String,
    pub kind: String,
    #[value(with = "json_value_option_bridge")]
    pub params: Option<JsonValue>,
}

/// 🎹️ One shortcut a shell has in force: the control that owns it and its chords, comma separated.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(crate = "::protocol::value", rename_all = "camelCase")]
pub struct ObservedKeybinding {
    pub control_id: String,
    pub keys: String,
}

/// 👁️ One window a shell currently paints.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(crate = "::protocol::value", rename_all = "camelCase")]
pub struct ObservedWindow {
    pub window_id: String,
    pub kind: String,
}

/// 🧭️ The app instance that answers for one window's selection.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(crate = "::protocol::value", rename_all = "camelCase")]
pub struct SelectionRoute {
    pub instance_id: String,
    pub owner_plugin_id: String,
}

/// 🖼️ Stable icon identifier. Local newtype mirror — the real `IconName` lives in the UI token
/// crate this module must not depend on (§4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema, ToValue, FromValue)]
#[value(crate = "::protocol::value", transparent)]
pub struct IconName(pub String);
//#endregion 🪟️Windows
