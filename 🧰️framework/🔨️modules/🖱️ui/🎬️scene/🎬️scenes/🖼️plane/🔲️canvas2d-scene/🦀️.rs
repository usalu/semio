//! 🔲️ Canvas2d scene: the `Canvas2dScene` payload with its pack wire, scene doc, value conversions and lanes, and the canvas framing value conversions. See [`super`].

use super::*;
use protocol::value::SharedUtf8;

#[path = "🧱️chunks/🦀️.rs"]
mod chunks;
pub use chunks::{canvas2d_layer_chunks, CANVAS2D_CHUNK_BUDGET, CANVAS2D_CHUNK_FLOOR};

//#region 🔖️Canvas2dScene
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Canvas2dScene {
    pub camera_x: f64,
    pub camera_y: f64,
    pub zoom: f64,
    pub layers_json: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub framing: Option<Canvas2dFraming>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<Canvas2dSnapshotLease>,
    /// ⏯️ The base64url `ToolRunTraceDelta` paged to this window — the 2d twin of
    /// [`World3dScene::tool_run_trace`], carried outside the doc as [`Canvas2dSceneLane::ToolRunTrace`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_run_trace: Option<String>,
    /// 📸️ Sources referenced by image asset ID in the retained layer payload.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raster_sources_json: Option<SharedUtf8>,
    /// 🫧️ Ephemeral local layers (hover and selection emphasis, gumball, marquee) drawn on top of [`Canvas2dScene::layers_json`] — carried as the OVERLAY lane [`Canvas2dSceneLane::OverlayLayers`]; read the union through [`Canvas2dScene::folded_layers_json`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overlay_layers_json: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selection_outline_json: Option<String>,
    /// 🚚️ The spine's lane manifest — see [`World3dScene::lanes`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lanes: Vec<SceneLaneRef>,
}

impl Canvas2dScene {
    /** 🖼️ Builds a canvas-2d scene with every optional extension unset. */
    pub fn base(camera_x: f64, camera_y: f64, zoom: f64, layers_json: String) -> Self {
        Self { camera_x, camera_y, zoom, layers_json, framing: None, snapshot: None, tool_run_trace: None, raster_sources_json: None, overlay_layers_json: None, selection_outline_json: None, lanes: Vec::new() }
    }

    /** 🫧️ The structure layers with the overlay layers appended on top (base first), as one JSON array — the single text every layer reader parses. */
    pub fn folded_layers_json(&self) -> std::borrow::Cow<'_, str> {
        fold_layers_json(&self.layers_json, self.overlay_layers_json.as_deref())
    }
}

scene_pack_wire!(Canvas2dScenePack, Canvas2dScene {
    camera_x: f64,
    camera_y: f64,
    zoom: f64,
    layers_json: String,
    framing: Option<Canvas2dFraming>,
    snapshot: Option<Canvas2dSnapshotLease>,
    tool_run_trace: Option<String>,
    #[serde(default)]
    raster_sources_json: Option<SharedUtf8>,
    #[serde(default)]
    overlay_layers_json: Option<String>,
    #[serde(default)]
    lanes: Vec<SceneLaneRef>,
    #[serde(default)]
    selection_outline_json: Option<String>,
});

impl SceneDoc for Canvas2dScene {
    const SCHEMA: &'static str = "canvas-2d@1";

    fn encode_pack(&self) -> Result<Vec<u8>, PackError> {
        to_bytes(&Canvas2dScenePack::from(self))
    }

    fn decode_pack(bytes: &[u8]) -> Result<Self, PackError> {
        from_bytes::<Canvas2dScenePack>(bytes).map(Into::into)
    }

    fn into_lanes(self) -> (Self, Vec<SceneLanePayload>) {
        let mut spine = self;
        let mut lanes = Vec::new();
        let mut refs = Vec::new();
        for lane in Canvas2dSceneLane::ALL {
            let Some(payload) = lane.take(&mut spine) else { continue };
            if !lane.overlay() {
                refs.push(SceneLaneRef { lane: lane.name().to_string(), bytes: payload.len() as u32, hash: scene_lane_hash(&payload) });
            }
            lanes.push(SceneLanePayload { key: lane.body_key(), payload });
        }
        spine.lanes = refs;
        (spine, lanes)
    }

    fn merge_lane(&mut self, key: &str, payload: String) -> bool {
        let Some(lane) = Canvas2dSceneLane::from_body_key(key) else { return false };
        lane.put(self, payload);
        true
    }

    fn overlay_lane(key: &str) -> bool {
        Canvas2dSceneLane::from_body_key(key).is_some_and(Canvas2dSceneLane::overlay)
    }
}

impl ToValue for Canvas2dScene {
    fn to_value(&self) -> DslValue {
        let mut entries = Vec::new();
        value_push(&mut entries, "cameraX", &self.camera_x);
        value_push(&mut entries, "cameraY", &self.camera_y);
        value_push(&mut entries, "zoom", &self.zoom);
        value_push(&mut entries, "layersJson", &self.layers_json);
        value_push_option(&mut entries, "framing", &self.framing);
        value_push_option(&mut entries, "snapshot", &self.snapshot);
        value_push_option(&mut entries, "toolRunTrace", &self.tool_run_trace);
        value_push_option(&mut entries, "rasterSourcesJson", &self.raster_sources_json);
        value_push_option(&mut entries, "overlayLayersJson", &self.overlay_layers_json);
        value_push_option(&mut entries, "selectionOutlineJson", &self.selection_outline_json);
        value_push_if_nonempty(&mut entries, "lanes", &self.lanes);
        DslValue::Object(entries)
    }
}

impl FromValue for Canvas2dScene {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        let entries = value.into_object()?;
        Ok(Self {
            camera_x: value_decode(&entries, "cameraX")?,
            camera_y: value_decode(&entries, "cameraY")?,
            zoom: value_decode(&entries, "zoom")?,
            layers_json: value_decode(&entries, "layersJson")?,
            framing: value_decode_option(&entries, "framing")?,
            snapshot: value_decode_option(&entries, "snapshot")?,
            tool_run_trace: value_decode_option(&entries, "toolRunTrace")?,
            raster_sources_json: value_decode_option(&entries, "rasterSourcesJson")?,
            overlay_layers_json: value_decode_option(&entries, "overlayLayersJson")?,
            selection_outline_json: value_decode_option(&entries, "selectionOutlineJson")?,
            lanes: value_decode_default(&entries, "lanes", Vec::new)?,
        })
    }
}

/// 🎒️ The canvas-2d payload fields that ride OUTSIDE the fixed-capacity surface doc — the 2d twin of
/// [`World3dSceneLane`], pinned against `🧪️tests/🧫️fixtures/🚚️canvas2d-scene-lanes/🔣️.json` on both sides.
/// Diagram layers scale with the document, and trace deltas scale with the run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Canvas2dSceneLane {
    ToolRunTrace,
    Layers,
    RasterSources,
    OverlayLayers,
    SelectionOutline,
}

/// 🔑️ Reserved carrier-key namespace of the canvas-2d lanes.
pub const CANVAS2D_SCENE_LANE_KEY_PREFIX: &str = "framework.scene.canvas2d.";

/// 📛️ Wire name of each [`Canvas2dSceneLane`], in `Canvas2dSceneLane::ALL` order.
pub const CANVAS2D_SCENE_LANE_NAMES: [&str; 5] = ["toolRunTrace", "layers", "rasterSources", "overlayLayers", "selectionOutline"];

/// 📋️ [`Canvas2dScene`] field each lane carries, spelled as its serialized (camelCase) name.
pub const CANVAS2D_SCENE_LANE_FIELDS: [&str; 5] = ["toolRunTrace", "layersJson", "rasterSourcesJson", "overlayLayersJson", "selectionOutlineJson"];

/// 🗝️ Reserved carrier key of each lane.
pub const CANVAS2D_SCENE_LANE_BODY_KEYS: [&str; 5] = ["framework.scene.canvas2d.toolRunTrace", "framework.scene.canvas2d.layers", "framework.scene.canvas2d.rasterSources", "framework.scene.canvas2d.overlayLayers", "framework.scene.canvas2d.selectionOutline"];

/// ❓️ Whether each lane's [`Canvas2dScene`] field is an `Option<String>`.
pub const CANVAS2D_SCENE_LANE_OPTIONAL: [bool; 5] = [true, false, true, true, true];

/// 🫧️ Whether each lane is an OVERLAY lane (`true`): ephemeral local layers with no spine manifest entry, carried as a self-describing `scene_overlay_wire` text and folded onto the structure layers by [`Canvas2dScene::folded_layers_json`].
pub const CANVAS2D_SCENE_LANE_OVERLAY: [bool; 5] = [false, false, false, true, false];

impl Canvas2dSceneLane {
    pub const ALL: [Self; 5] = [Self::ToolRunTrace, Self::Layers, Self::RasterSources, Self::OverlayLayers, Self::SelectionOutline];

    /// 🏷️ See [`CANVAS2D_SCENE_LANE_NAMES`].
    pub fn name(self) -> &'static str {
        CANVAS2D_SCENE_LANE_NAMES[self as usize]
    }

    /// 🔖️ See [`CANVAS2D_SCENE_LANE_FIELDS`].
    pub fn field(self) -> &'static str {
        CANVAS2D_SCENE_LANE_FIELDS[self as usize]
    }

    /// 🪧️ See [`CANVAS2D_SCENE_LANE_BODY_KEYS`].
    pub fn body_key(self) -> &'static str {
        CANVAS2D_SCENE_LANE_BODY_KEYS[self as usize]
    }

    /// ❔️ See [`CANVAS2D_SCENE_LANE_OPTIONAL`].
    pub fn optional(self) -> bool {
        CANVAS2D_SCENE_LANE_OPTIONAL[self as usize]
    }

    /// 🫧️ See [`CANVAS2D_SCENE_LANE_OVERLAY`].
    pub fn overlay(self) -> bool {
        CANVAS2D_SCENE_LANE_OVERLAY[self as usize]
    }

    /// 🔎️ Resolves a carrier root key back to its lane.
    pub fn from_body_key(body_key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|lane| lane.body_key() == body_key)
    }

    /// ↩️ Resolves a lane wire name back to its lane.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|lane| lane.name() == name)
    }

    /// 📤️ Removes this lane's payload from `scene` when it has content to publish.
    pub fn take(self, scene: &mut Canvas2dScene) -> Option<String> {
        match self {
            Self::ToolRunTrace => scene.tool_run_trace.take(),
            Self::RasterSources => scene.raster_sources_json.take().map(|text| text.as_str().to_owned()),
            Self::OverlayLayers => scene.overlay_layers_json.take().filter(|layers| !(layers.is_empty() || layers == "[]")),
            Self::SelectionOutline => scene.selection_outline_json.take(),
            Self::Layers if scene.layers_json.is_empty() || scene.layers_json == "[]" => None,
            Self::Layers => Some(std::mem::replace(&mut scene.layers_json, "[]".into())),
        }
    }

    /// 📥️ Writes this lane's payload back into `scene` — the inverse of [`Canvas2dSceneLane::take`].
    pub fn put(self, scene: &mut Canvas2dScene, payload: String) {
        match self {
            Self::ToolRunTrace => scene.tool_run_trace = Some(payload),
            Self::RasterSources => scene.raster_sources_json = Some(payload.into()),
            Self::OverlayLayers => scene.overlay_layers_json = Some(payload),
            Self::SelectionOutline => scene.selection_outline_json = Some(payload),
            Self::Layers => scene.layers_json = payload,
        }
    }
}

/// 🫧️ Appends the `overlay` JSON array's elements to the `base` array's, base first, by splicing the texts so no number or key is reformatted; a missing, empty or malformed overlay leaves `base` untouched. An overlay record with `"replaces":true` takes the place of the base records of its id instead.
fn fold_layers_json<'a>(base: &'a str, overlay: Option<&str>) -> std::borrow::Cow<'a, str> {
    if let Some(folded) = overlay.and_then(|overlay| chunks::replace_layers(base, overlay)) { return std::borrow::Cow::Owned(folded); }
    let Some(overlay) = overlay.map(str::trim).and_then(|text| text.strip_prefix('[')?.strip_suffix(']')).map(str::trim).filter(|items| !items.is_empty()) else { return std::borrow::Cow::Borrowed(base) };
    let Some(head) = base.trim().strip_prefix('[').and_then(|text| text.strip_suffix(']')).map(str::trim_end) else { return std::borrow::Cow::Borrowed(base) };
    let head = head.trim_start();
    std::borrow::Cow::Owned(if head.is_empty() { format!("[{overlay}]") } else { format!("[{head},{overlay}]") })
}
//#endregion 🔖️Canvas2dScene

impl ToValue for Canvas2dFraming {
    fn to_value(&self) -> DslValue {
        DslValue::Object(vec![("revision".into(),self.revision.to_value()),("bounds".into(),self.bounds.to_vec().to_value()),("padding".into(),self.padding.to_value())])
    }
}

impl FromValue for Canvas2dFraming {
    fn from_value(value: DslValue) -> Result<Self,ValueError> {
        let entries = value.into_object()?;
        let bounds: Vec<f64> = value_decode(&entries,"bounds")?;
        Ok(Self { revision: value_decode(&entries,"revision")?,bounds: bounds.try_into().map_err(|_| ValueError::new(protocol::value::ValueRefusalKind::InvalidValue, "canvas framing requires four bounds"))?,padding: value_decode(&entries,"padding")? })
    }
}
