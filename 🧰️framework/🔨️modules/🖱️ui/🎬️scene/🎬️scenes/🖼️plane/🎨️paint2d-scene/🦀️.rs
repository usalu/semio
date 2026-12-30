//! 🎨️ Paint2d scene: the `Paint2dScene` payload with its scene doc, lanes and value conversions. See [`super`].

use super::*;

/// ⎋️ Exact admitted-operation authority scoped to the actor and mounted window.
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize,protocol::value::ToValue)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
#[value(crate="protocol::value",rename_all="camelCase",deny_unknown_fields)]
pub struct Paint2dSelectionCancellation {
    #[serde(deserialize_with="read_cancellation_scope")]
    pub actor:String,
    pub app_instance_id:u32,
    #[serde(deserialize_with="read_cancellation_scope")]
    pub window_id:String,
    #[serde(deserialize_with="read_cancellation_identity")]
    pub operation_id:String,
    #[serde(deserialize_with="read_cancellation_identity")]
    pub generation:String,
}

fn cancellation_identity(value:&str)->bool{value.len()==16&&value.bytes().all(|byte|byte.is_ascii_digit()||(b'a'..=b'f').contains(&byte))}
fn read_cancellation_scope<'de,D:serde::Deserializer<'de>>(input:D)->Result<String,D::Error>{let value=String::deserialize(input)?;if value.is_empty(){Err(serde::de::Error::custom("empty cancellation scope"))}else{Ok(value)}}
fn read_cancellation_identity<'de,D:serde::Deserializer<'de>>(input:D)->Result<String,D::Error>{let value=String::deserialize(input)?;if cancellation_identity(&value){Ok(value)}else{Err(serde::de::Error::custom("cancellation identity must be sixteen lowercase hexadecimal digits"))}}
impl FromValue for Paint2dSelectionCancellation{
    fn from_value(value:DslValue)->Result<Self,ValueError>{
        let entries=value.into_object()?;editing_fields(&entries,&["actor","appInstanceId","windowId","operationId","generation"])?;
        let authority=Self{actor:value_decode(&entries,"actor")?,app_instance_id:value_decode(&entries,"appInstanceId")?,window_id:value_decode(&entries,"windowId")?,operation_id:value_decode(&entries,"operationId")?,generation:value_decode(&entries,"generation")?};
        if authority.actor.is_empty()||authority.window_id.is_empty()||!cancellation_identity(&authority.operation_id)||!cancellation_identity(&authority.generation){return Err(editing_error("invalid scoped cancellation authority"));}Ok(authority)
    }
}

/// 📐️ A local crop/resize request carried without renderer-specific staging.
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct Paint2dImageGrid {
    #[serde(deserialize_with="read_grid_coordinate")]
    pub x:u32,
    #[serde(deserialize_with="read_grid_coordinate")]
    pub y:u32,
    #[serde(deserialize_with="read_grid_extent")]
    pub width:u32,
    #[serde(deserialize_with="read_grid_extent")]
    pub height:u32,
    pub bilinear:bool,
}

/// 🧭️ The window's view switches both paint hosts draw and snap by; absent on the wire means the defaults.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct Paint2dViewAids {
    pub rulers:bool,
    pub grid:bool,
    #[serde(deserialize_with="read_grid_extent")]
    pub grid_spacing:u32,
    pub guides:bool,
    pub snapping:bool,
    pub auto_select:bool,
}

impl Default for Paint2dViewAids {
    fn default()->Self{Self{rulers:false,grid:false,grid_spacing:32,guides:true,snapping:true,auto_select:true}}
}

impl Paint2dViewAids {
    pub fn is_default(&self)->bool{*self==Self::default()}
}

impl ToValue for Paint2dViewAids {
    fn to_value(&self)->DslValue{
        let mut entries=Vec::new();value_push(&mut entries,"rulers",&self.rulers);value_push(&mut entries,"grid",&self.grid);value_push(&mut entries,"gridSpacing",&self.grid_spacing);value_push(&mut entries,"guides",&self.guides);value_push(&mut entries,"snapping",&self.snapping);value_push(&mut entries,"autoSelect",&self.auto_select);DslValue::Object(entries)
    }
}
impl FromValue for Paint2dViewAids {
    fn from_value(value:DslValue)->Result<Self,ValueError>{
        let entries=value.into_object()?;editing_fields(&entries,&["rulers","grid","gridSpacing","guides","snapping","autoSelect"])?;
        let aids=Self{rulers:value_decode(&entries,"rulers")?,grid:value_decode(&entries,"grid")?,grid_spacing:value_decode(&entries,"gridSpacing")?,guides:value_decode(&entries,"guides")?,snapping:value_decode(&entries,"snapping")?,auto_select:value_decode(&entries,"autoSelect")?};
        if !(1..=16384).contains(&aids.grid_spacing){return Err(editing_error("grid spacing exceeds its bounds"));}
        Ok(aids)
    }
}

/// 🌈️ One colour stop of the gradient the next drag paints: `at` in 0..=65536 along the drag, `color` as `#rrggbbaa`.
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct Paint2dGradientStop {
    pub at:u32,
    pub color:String,
}

/// 🖌️ The settings of the gradient, eraser, retouch and shape tools both paint hosts read; absent on the wire means the defaults. The
/// stops are resolved by the editor (custom ones, else foreground to background; grey levels on a mask).
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct Paint2dPaintTools {
    pub gradient_shape:String,
    pub gradient_dither:bool,
    pub gradient_stops:Vec<Paint2dGradientStop>,
    pub tonal_range:String,
    pub shape_kind:String,
    pub shape_sides:u32,
    pub magic_contiguous:bool,
    pub eyedropper_sample_all:bool,
    pub eyedropper_sample_size:u32,
}

impl Default for Paint2dPaintTools {
    fn default()->Self{Self{gradient_shape:"linear".into(),gradient_dither:false,gradient_stops:Vec::new(),tonal_range:"midtones".into(),shape_kind:"rectangle".into(),shape_sides:3,magic_contiguous:true,eyedropper_sample_all:false,eyedropper_sample_size:1}}
}

impl Paint2dPaintTools {
    pub fn is_default(&self)->bool{*self==Self::default()}
    /// ✅️ A known shape and range, and 2 to 16 ascending stops with `#rrggbbaa` colours, or none.
    pub fn valid(&self)->bool{
        matches!(self.gradient_shape.as_str(),"linear"|"radial")
            &&matches!(self.shape_kind.as_str(),"rectangle"|"roundedRectangle"|"ellipse"|"line"|"polygon")
            &&(3..=64).contains(&self.shape_sides)
            &&matches!(self.eyedropper_sample_size,1|3|5)
            &&matches!(self.tonal_range.as_str(),"shadows"|"midtones"|"highlights"|"all")
            &&(self.gradient_stops.is_empty()||(2..=16).contains(&self.gradient_stops.len()))
            &&self.gradient_stops.windows(2).all(|pair|pair[0].at<=pair[1].at)
            &&self.gradient_stops.iter().all(|stop|stop.at<=65536&&stop.color.len()==9&&stop.color.starts_with('#')&&stop.color.bytes().skip(1).all(|byte|byte.is_ascii_hexdigit()))
    }
}

impl ToValue for Paint2dGradientStop {
    fn to_value(&self)->DslValue{
        let mut entries=Vec::new();value_push(&mut entries,"at",&self.at);value_push(&mut entries,"color",&self.color);DslValue::Object(entries)
    }
}
impl FromValue for Paint2dGradientStop {
    fn from_value(value:DslValue)->Result<Self,ValueError>{
        let entries=value.into_object()?;editing_fields(&entries,&["at","color"])?;
        Ok(Self{at:value_decode(&entries,"at")?,color:value_decode(&entries,"color")?})
    }
}
impl ToValue for Paint2dPaintTools {
    fn to_value(&self)->DslValue{
        let mut entries=Vec::new();value_push(&mut entries,"gradientShape",&self.gradient_shape);value_push(&mut entries,"gradientDither",&self.gradient_dither);value_push(&mut entries,"gradientStops",&self.gradient_stops);value_push(&mut entries,"tonalRange",&self.tonal_range);value_push(&mut entries,"shapeKind",&self.shape_kind);value_push(&mut entries,"shapeSides",&self.shape_sides);value_push(&mut entries,"magicContiguous",&self.magic_contiguous);value_push(&mut entries,"eyedropperSampleAll",&self.eyedropper_sample_all);value_push(&mut entries,"eyedropperSampleSize",&self.eyedropper_sample_size);DslValue::Object(entries)
    }
}
impl FromValue for Paint2dPaintTools {
    fn from_value(value:DslValue)->Result<Self,ValueError>{
        let entries=value.into_object()?;editing_fields(&entries,&["gradientShape","gradientDither","gradientStops","tonalRange","shapeKind","shapeSides","magicContiguous","eyedropperSampleAll","eyedropperSampleSize"])?;
        let tools=Self{gradient_shape:value_decode(&entries,"gradientShape")?,gradient_dither:value_decode(&entries,"gradientDither")?,gradient_stops:value_decode(&entries,"gradientStops")?,tonal_range:value_decode(&entries,"tonalRange")?,shape_kind:value_decode(&entries,"shapeKind")?,shape_sides:value_decode(&entries,"shapeSides")?,magic_contiguous:value_decode(&entries,"magicContiguous")?,eyedropper_sample_all:value_decode(&entries,"eyedropperSampleAll")?,eyedropper_sample_size:value_decode(&entries,"eyedropperSampleSize")?};
        if !tools.valid(){return Err(editing_error("invalid paint tool options"));}
        Ok(tools)
    }
}

/// 🎚️ Published local options shared by the native and React painting controls.
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct Paint2dEditingOptions {
    #[serde(deserialize_with="read_filter_kind")]
    pub filter_kind:String,
    pub filter_amount:f64,
    pub image_grid:Paint2dImageGrid,
    #[serde(default,skip_serializing_if="Paint2dViewAids::is_default")]
    pub view_aids:Paint2dViewAids,
    #[serde(default,deserialize_with="read_paint_tools",skip_serializing_if="Paint2dPaintTools::is_default")]
    pub paint_tools:Paint2dPaintTools,
}

fn read_paint_tools<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Paint2dPaintTools, D::Error> {
    let tools = Paint2dPaintTools::deserialize(input)?;
    if !tools.valid() { return Err(serde::de::Error::custom("invalid paint tool options")); }
    Ok(tools)
}

fn filter_supported(value:&str)->bool{matches!(value,"invert"|"grayscale"|"brightness"|"contrast"|"saturation"|"gamma"|"threshold"|"posterize"|"blur"|"sharpen"|"clear"|"flipHorizontal"|"flipVertical"|"levels"|"curves"|"hueSaturation"|"colorBalance"|"noise"|"gaussianBlur"|"unsharpMask"|"decontaminate"|"exposure"|"vibrance"|"lut")}
fn read_filter_kind<'de,D:serde::Deserializer<'de>>(input:D)->Result<String,D::Error>{let value=String::deserialize(input)?;if filter_supported(&value){Ok(value)}else{Err(serde::de::Error::custom("unsupported paint filter"))}}
fn read_grid_number<'de,D:serde::Deserializer<'de>>(input:D,min:u32,max:u32)->Result<u32,D::Error>{let value=u32::deserialize(input)?;if(min..=max).contains(&value){Ok(value)}else{Err(serde::de::Error::custom("image grid value exceeds its bounds"))}}
fn read_grid_coordinate<'de,D:serde::Deserializer<'de>>(input:D)->Result<u32,D::Error>{read_grid_number(input,0,16384)}
fn read_grid_extent<'de,D:serde::Deserializer<'de>>(input:D)->Result<u32,D::Error>{read_grid_number(input,1,16384)}
fn editing_error(message:impl Into<String>)->ValueError{ValueError::new(protocol::value::ValueRefusalKind::InvalidValue,message)}
fn editing_fields(entries:&[(String,DslValue)],fields:&[&str])->Result<(),ValueError>{
    if let Some((field,_))=entries.iter().find(|(field,_)|!fields.contains(&field.as_str())){return Err(editing_error(format!("unknown field `{field}`")));}
    for field in fields.iter().copied(){if entries.iter().filter(|(candidate,_)|candidate==field).count()>1{return Err(editing_error(format!("duplicate field `{field}`")));}}
    Ok(())
}

impl ToValue for Paint2dImageGrid {
    fn to_value(&self)->DslValue{
        let mut entries=Vec::new();value_push(&mut entries,"x",&self.x);value_push(&mut entries,"y",&self.y);value_push(&mut entries,"width",&self.width);value_push(&mut entries,"height",&self.height);value_push(&mut entries,"bilinear",&self.bilinear);DslValue::Object(entries)
    }
}
impl FromValue for Paint2dImageGrid {
    fn from_value(value:DslValue)->Result<Self,ValueError>{
        let entries=value.into_object()?;editing_fields(&entries,&["x","y","width","height","bilinear"])?;
        let grid=Self{x:value_decode(&entries,"x")?,y:value_decode(&entries,"y")?,width:value_decode(&entries,"width")?,height:value_decode(&entries,"height")?,bilinear:value_decode(&entries,"bilinear")?};
        if grid.x>16384||grid.y>16384||!(1..=16384).contains(&grid.width)||!(1..=16384).contains(&grid.height){return Err(editing_error("image grid value exceeds its bounds"));}
        Ok(grid)
    }
}
impl ToValue for Paint2dEditingOptions {
    fn to_value(&self)->DslValue{
        let mut entries=Vec::new();value_push(&mut entries,"filterKind",&self.filter_kind);value_push(&mut entries,"filterAmount",&self.filter_amount);value_push(&mut entries,"imageGrid",&self.image_grid);if !self.view_aids.is_default(){value_push(&mut entries,"viewAids",&self.view_aids);}if !self.paint_tools.is_default(){value_push(&mut entries,"paintTools",&self.paint_tools);}DslValue::Object(entries)
    }
}
impl FromValue for Paint2dEditingOptions {
    fn from_value(value:DslValue)->Result<Self,ValueError>{
        let entries=value.into_object()?;editing_fields(&entries,&["filterKind","filterAmount","imageGrid","viewAids","paintTools"])?;
        let options=Self{filter_kind:value_decode(&entries,"filterKind")?,filter_amount:value_decode(&entries,"filterAmount")?,image_grid:value_decode(&entries,"imageGrid")?,view_aids:value_decode_default(&entries,"viewAids",Paint2dViewAids::default)?,paint_tools:value_decode_default(&entries,"paintTools",Paint2dPaintTools::default)?};
        if !filter_supported(&options.filter_kind)||!options.filter_amount.is_finite(){return Err(editing_error("invalid paint filter options"));}
        Ok(options)
    }
}

//#region 🔖️Paint2dScene
/** 🖼️ Paint-2d scene: WASM `RasterSession` sync channels for the composite/navigator windows. */
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Paint2dScene {
    pub document_sync_json: String,
    pub assets_json: String,
    pub camera_json: String,
    pub selection_json: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pixel_selection_json:Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hovered_id: Option<String>,
    pub active_utility: String,
    pub brush_size: f64,
    pub brush_opacity: f64,
    pub brush_color: String,
    pub brush_hardness: f64,
    pub paint_target:String,
    pub mask_value:u32,
    /// 🪣️ The session colour tolerance (0..255) every host's bucket and wand floods with.
    pub fill_tolerance:u32,
    pub editing_options:Paint2dEditingOptions,
    #[serde(skip_serializing_if="Option::is_none")]
    pub selection_cancellation:Option<Paint2dSelectionCancellation>,
    /// 🎯️ The addressed editing window's default pixel selection merge.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "read_selection_merge")]
    pub selection_merge: Option<String>,
    /// 👁️ `viewer` renders the composite with camera-only interaction; `navigator` links a composite.
    pub view_mode: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composite_viewport_json: Option<String>,
    /// 🎯️ The linked Composite window Navigator commands address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composite_window_id: Option<String>,
    /// 📷️ The linked Composite camera used to draw Navigator's viewport outline.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composite_camera_json: Option<String>,
    /// 🔤️ The open on-canvas text field of a composite; absent while nothing is typed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_edit: Option<TextOverlay>,
    /// 🚚️ The spine's lane manifest — see [`Paint2dSceneLane`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lanes: Vec<SceneLaneRef>,
}

fn selection_merge_supported(value: &str) -> bool {
    matches!(value, "replace" | "add" | "subtract" | "intersect")
}

fn read_selection_merge<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Option<String>, D::Error> {
    let value = Option::<String>::deserialize(input)?;
    if value.as_deref().is_none_or(selection_merge_supported) {
        Ok(value)
    } else {
        Err(serde::de::Error::custom("unsupported pixel selection merge"))
    }
}

impl SceneDoc for Paint2dScene {
    const SCHEMA: &'static str = "paint-2d@1";

    fn into_lanes(self) -> (Self, Vec<SceneLanePayload>) {
        let mut spine = self;
        let mut lanes = Vec::new();
        let mut refs = Vec::new();
        for lane in Paint2dSceneLane::ALL {
            let Some(payload) = lane.take(&mut spine) else { continue };
            refs.push(SceneLaneRef { lane: lane.name().to_string(), bytes: payload.len() as u32, hash: scene_lane_hash(&payload) });
            lanes.push(SceneLanePayload { key: lane.body_key(), payload });
        }
        spine.lanes = refs;
        (spine, lanes)
    }

    fn merge_lane(&mut self, key: &str, payload: String) -> bool {
        let Some(lane) = Paint2dSceneLane::from_body_key(key) else { return false };
        lane.put(self, payload);
        true
    }
}

/// 🖌️ The paint-2d payload fields that ride OUTSIDE the fixed-capacity surface doc — the raster twin
/// of [`Canvas2dSceneLane`]/[`Board2dSceneLane`], pinned against
/// `🧪️tests/🧫️fixtures/🚚️paint2d-scene-lanes/🔣️.json` on both sides.
///
/// Document, assets and completed pixel coverage can exceed the fixed scene header capacity.
/// Camera, layer selection and brush settings remain in the bounded header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paint2dSceneLane {
    DocumentSync,
    Assets,
    PixelSelection,
}

/// 🔑️ Reserved carrier-key namespace of the paint-2d lanes.
pub const PAINT2D_SCENE_LANE_KEY_PREFIX: &str = "framework.scene.paint2d.";

/// 🔤️ Wire name of each [`Paint2dSceneLane`], in `Paint2dSceneLane::ALL` order.
pub const PAINT2D_SCENE_LANE_NAMES: [&str; 3] = ["documentSync", "assets", "pixelSelection"];

/// 📋️ [`Paint2dScene`] field each lane carries, spelled as its serialized (camelCase) name.
pub const PAINT2D_SCENE_LANE_FIELDS: [&str; 3] = ["documentSyncJson", "assetsJson", "pixelSelectionJson"];

/// 🗝️ Reserved carrier key of each lane.
pub const PAINT2D_SCENE_LANE_BODY_KEYS: [&str; 3] = ["framework.scene.paint2d.documentSync", "framework.scene.paint2d.assets", "framework.scene.paint2d.pixelSelection"];

/// ❓️ Whether each lane's [`Paint2dScene`] field is an `Option<String>`.
pub const PAINT2D_SCENE_LANE_OPTIONAL: [bool; 3] = [false, false, true];

impl Paint2dSceneLane {
    pub const ALL: [Self; 3] = [Self::DocumentSync, Self::Assets, Self::PixelSelection];

    /// 🏷️ See [`PAINT2D_SCENE_LANE_NAMES`].
    pub fn name(self) -> &'static str {
        PAINT2D_SCENE_LANE_NAMES[self as usize]
    }

    /// 🔖️ See [`PAINT2D_SCENE_LANE_FIELDS`].
    pub fn field(self) -> &'static str {
        PAINT2D_SCENE_LANE_FIELDS[self as usize]
    }

    /// 🪧️ See [`PAINT2D_SCENE_LANE_BODY_KEYS`].
    pub fn body_key(self) -> &'static str {
        PAINT2D_SCENE_LANE_BODY_KEYS[self as usize]
    }

    /// ❔️ See [`PAINT2D_SCENE_LANE_OPTIONAL`].
    pub fn optional(self) -> bool {
        PAINT2D_SCENE_LANE_OPTIONAL[self as usize]
    }

    /// 🔎️ Resolves a carrier root key back to its lane.
    pub fn from_body_key(body_key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|lane| lane.body_key() == body_key)
    }

    /// ↩️ Resolves a lane wire name back to its lane.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|lane| lane.name() == name)
    }

    /// 📤️ Removes this lane's payload from `scene`.
    pub fn take(self, scene: &mut Paint2dScene) -> Option<String> {
        match self {
            Self::DocumentSync => Some(std::mem::take(&mut scene.document_sync_json)),
            Self::Assets => Some(std::mem::take(&mut scene.assets_json)),
            Self::PixelSelection=>scene.pixel_selection_json.take(),
        }
    }

    /// 📥️ Writes this lane's payload back into `scene` — the inverse of [`Paint2dSceneLane::take`].
    pub fn put(self, scene: &mut Paint2dScene, payload: String) {
        match self {
            Self::DocumentSync => scene.document_sync_json = payload,
            Self::Assets => scene.assets_json = payload,
            Self::PixelSelection=>scene.pixel_selection_json=Some(payload),
        }
    }
}

impl ToValue for Paint2dScene {
    fn to_value(&self) -> DslValue {
        let mut entries = Vec::new();
        value_push(&mut entries, "documentSyncJson", &self.document_sync_json);
        value_push(&mut entries, "assetsJson", &self.assets_json);
        value_push(&mut entries, "cameraJson", &self.camera_json);
        value_push(&mut entries, "selectionJson", &self.selection_json);
        value_push_option(&mut entries,"pixelSelectionJson",&self.pixel_selection_json);
        value_push_option(&mut entries, "hoveredId", &self.hovered_id);
        value_push(&mut entries, "activeUtility", &self.active_utility);
        value_push(&mut entries, "brushSize", &self.brush_size);
        value_push(&mut entries, "brushOpacity", &self.brush_opacity);
        value_push(&mut entries, "brushColor", &self.brush_color);
        value_push(&mut entries, "brushHardness", &self.brush_hardness);
        value_push(&mut entries,"paintTarget",&self.paint_target);
        value_push(&mut entries,"maskValue",&self.mask_value);
        value_push(&mut entries, "fillTolerance", &self.fill_tolerance);
        value_push(&mut entries,"editingOptions",&self.editing_options);
        value_push_option(&mut entries,"selectionCancellation",&self.selection_cancellation);
        value_push_option(&mut entries, "selectionMerge", &self.selection_merge);
        value_push(&mut entries, "viewMode", &self.view_mode);
        value_push_option(&mut entries, "compositeViewportJson", &self.composite_viewport_json);
        value_push_option(&mut entries, "compositeWindowId", &self.composite_window_id);
        value_push_option(&mut entries, "compositeCameraJson", &self.composite_camera_json);
        value_push_option(&mut entries, "textEdit", &self.text_edit);
        value_push_if_nonempty(&mut entries, "lanes", &self.lanes);
        DslValue::Object(entries)
    }
}

impl FromValue for Paint2dScene {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        let entries = value.into_object()?;
        let selection_merge: Option<String> = value_decode_option(&entries, "selectionMerge")?;
        if selection_merge.as_deref().is_some_and(|value| !selection_merge_supported(value)) {
            return Err(editing_error("unsupported pixel selection merge"));
        }
        Ok(Self {
            document_sync_json: value_decode(&entries, "documentSyncJson")?,
            assets_json: value_decode(&entries, "assetsJson")?,
            camera_json: value_decode(&entries, "cameraJson")?,
            selection_json: value_decode(&entries, "selectionJson")?,
            pixel_selection_json:value_decode_option(&entries,"pixelSelectionJson")?,
            hovered_id: value_decode_option(&entries, "hoveredId")?,
            active_utility: value_decode(&entries, "activeUtility")?,
            brush_size: value_decode(&entries, "brushSize")?,
            brush_opacity: value_decode(&entries, "brushOpacity")?,
            brush_color: value_decode(&entries, "brushColor")?,
            brush_hardness: value_decode(&entries, "brushHardness")?,
            paint_target:value_decode(&entries,"paintTarget")?,
            mask_value:value_decode(&entries,"maskValue")?,
            fill_tolerance: value_decode(&entries, "fillTolerance")?,
            editing_options:value_decode(&entries,"editingOptions")?,
            selection_cancellation:value_decode_option(&entries,"selectionCancellation")?,
            selection_merge,
            view_mode: value_decode(&entries, "viewMode")?,
            composite_viewport_json: value_decode_option(&entries, "compositeViewportJson")?,
            composite_window_id: value_decode_option(&entries, "compositeWindowId")?,
            composite_camera_json: value_decode_option(&entries, "compositeCameraJson")?,
            text_edit: value_decode_option(&entries, "textEdit")?,
            lanes: value_decode_default(&entries, "lanes", Vec::new)?,
        })
    }
}
//#endregion 🔖️Paint2dScene
