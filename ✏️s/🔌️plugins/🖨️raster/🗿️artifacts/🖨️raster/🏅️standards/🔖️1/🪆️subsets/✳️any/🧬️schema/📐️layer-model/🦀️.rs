//! 📐️ Viewport, camera, transform, mask and the layer node tree of the raster document.

pub use semio_s_artifact_raster_raster_content::{RasterFontFamily, RasterLayerContent, RasterShape, RasterStroke, RasterStrokePosition, RasterTextAlignment, BOLD_FONT_WEIGHT};
use super::*;
pub use semio_framework_pixels_layer_style::{LayerColorOverlay, LayerDropShadow, LayerGlow, LayerGradientOverlay, LayerOutline, LayerOutlinePosition, LayerStyle, LayerStyleFault, parse_style_color, MAX_GLOW_SIZE, MAX_OUTLINE_WIDTH, MAX_SHADOW_BLUR, MAX_SHADOW_OFFSET, MIN_OUTLINE_WIDTH};

pub const fn default_one() -> f64 {
    1.0
}

pub const fn default_true() -> bool {
    true
}

pub fn is_false(value: &bool) -> bool {
    !*value
}

/// 🎞️ Non-destructive raster document: a nested layer tree (pixel/group/adjustment) plus embedded
/// image assets. This is the authoritative projection shared by the wasm compositor bridge and the
/// `raster-plugin` `ArtifactApp`. Ephemeral tool/brush/selection/camera state lives in the app's
/// `RasterConfig`, never here.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct RasterViewportSize {
    pub width: f64,
    pub height: f64,
}

/// 🖼️ The rectangle of document space that export and composite cover, in document pixels.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct RasterCanvas {
    pub x: f64,
    pub y: f64,
    pub width: u32,
    pub height: u32,
}

impl Default for RasterCanvas {
    fn default() -> Self {
        Self::centered(512, 512)
    }
}

impl RasterCanvas {
    /// 🎯️ A canvas of the given size around the document origin, where a new layer is centred.
    pub fn centered(width: u32, height: u32) -> Self {
        Self { x: -f64::from(width) / 2.0, y: -f64::from(height) / 2.0, width, height }
    }

    /// 🚧️ Refuses an origin or extent no compositor can cover.
    pub fn validate(&self) -> Result<(), &'static str> {
        if !self.x.is_finite() || !self.y.is_finite() || self.x.abs() > RASTER_MAXIMUM_COORDINATE || self.y.abs() > RASTER_MAXIMUM_COORDINATE {
            return Err("raster.canvas.origin");
        }
        semio_framework_pixels::compositing::validate_canvas(self.width, self.height).map(|_| ()).map_err(|_| "raster.canvas.extent")
    }
}

/// 📏️ The direction of a guide line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum RasterGuideAxis {
    #[default]
    #[dsl(key = "horizontal")]
    Horizontal,
    #[dsl(key = "vertical")]
    Vertical,
}

/// 📐️ One guide line: a horizontal guide lies at `y = position`, a vertical one at `x = position`.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct RasterGuide {
    pub axis: RasterGuideAxis,
    pub position: f64,
}

/// 🧮️ The most guides one document holds.
pub const RASTER_MAXIMUM_GUIDES: usize = 256;
/// 🧭️ The farthest a canvas origin or a guide lies from the document origin.
pub const RASTER_MAXIMUM_COORDINATE: f64 = 1_000_000.0;

/// 🚧️ Refuses a guide list that is too long or holds a position out of range.
pub fn validate_raster_guides(guides: &[RasterGuide]) -> Result<(), &'static str> {
    if guides.len() > RASTER_MAXIMUM_GUIDES {
        return Err("raster.guide.count");
    }
    if guides.iter().all(|guide| guide.position.is_finite() && guide.position.abs() <= RASTER_MAXIMUM_COORDINATE) { Ok(()) } else { Err("raster.guide.position") }
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct RasterCamera {
    #[value(default)]
    pub x: f64,
    #[value(default)]
    pub y: f64,
    #[value(default = "default_one")]
    pub zoom: f64,
}

impl Default for RasterCamera {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0, zoom: 1.0 }
    }
}

/// 🌱️ Pure `Default` records retain a genuine native default producer under the caller grant.
#[macro_export]
macro_rules! raster_native_default {
    ($ty:ty) => {
        impl ::semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValue for $ty {
            fn default_demand() -> ::semio_framework_value::RetirementDemand {
                ::semio_framework_value::RetirementDemand { copy_bytes: 2 * ::std::mem::size_of::<Self>(), depth: 1, ..Default::default() }
            }
            fn default_work_demand()->Result<u64,::semio_framework_value::ValueError>{Ok(1)}
fn admit_default<'reply>(output:&mut Option<Self>,effect:&mut ::semio_framework_value::RetainedAllocationEffect<'_>,reply: ::semio_framework_value_native_owned::native_decoding::OriginalEffectReply<'reply,::semio_framework_value::RetainedCloneStep,::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>)->Result<::semio_framework_value_native_owned::native_decoding::OriginalEffectReplyComplete<'reply,::semio_framework_value::RetainedCloneStep,::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>,::semio_framework_value::ValueError>{::semio_framework_value_native_owned::native_decoding::owned::native_admit_default(output,<Self as ::semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValue>::default_demand(),||Self::default(),effect,reply)}
fn recover_default<'reply>(_:&mut Option<Self>,_:&mut ::semio_framework_value::RetainedAllocationEffect<'_>,reply: ::semio_framework_value_native_owned::native_decoding::OriginalEffectReply<'reply,::semio_framework_value::RetainedCloneStep,::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>)->Result<::semio_framework_value_native_owned::native_decoding::OriginalEffectReplyComplete<'reply,::semio_framework_value::RetainedCloneStep,::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>,::semio_framework_value::ValueError>{Ok(reply.pending())}
        }
        impl ::semio_framework_value_native_owned::native_decoding::owned::NativeDefault for $ty {
            type Cursor = ::semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValueCursor<Self>;
            fn default_cursor() -> Self::Cursor {
                ::semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValueCursor::new()
            }
        }
    };
}

raster_native_default!(RasterCamera);

/// 🛡️ A received generic value becomes a layer tree only through the derived controlled decoder under the original control.
impl semio_framework_value_native_owned_try_map::NativeReceiveTryMap<semio_framework_value::DslValue> for RasterLayerNode {
    fn try_from_native(value:&semio_framework_value::DslValue,control:&mut semio_framework_value::native_decoding::NativeDecodeControl<'_>)->Result<Self,semio_framework_value::ValueError>{
        <Self as semio_framework_value::FromValue>::from_value_controlled(value,control)
    }
}
impl<I:semio_framework_value::native_decoding::owned::tree::NativeValueSource+?Sized> semio_framework_value::native_decoding::NativeReceive<I> for RasterLayerNode {
    type Receiver=semio_framework_value_native_owned_try_map::NativeTryMappedReceiver<I,semio_framework_value::DslValue,Self>;
    fn receiver()->Self::Receiver{Self::Receiver::new()}
}

pub fn one_f32() -> f32 {
    1.0
}

/// 🌓️ The closed set of layer blend modes, the sixteen of [Compositing and Blending](https://www.w3.org/TR/compositing-1/#blending).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum RasterBlendMode {
    #[default]
    #[dsl(key = "normal")]
    Normal,
    #[dsl(key = "multiply")]
    Multiply,
    #[dsl(key = "screen")]
    Screen,
    #[dsl(key = "overlay")]
    Overlay,
    #[dsl(key = "darken")]
    Darken,
    #[dsl(key = "lighten")]
    Lighten,
    #[dsl(key = "colorDodge")]
    ColorDodge,
    #[dsl(key = "colorBurn")]
    ColorBurn,
    #[dsl(key = "hardLight")]
    HardLight,
    #[dsl(key = "softLight")]
    SoftLight,
    #[dsl(key = "difference")]
    Difference,
    #[dsl(key = "exclusion")]
    Exclusion,
    #[dsl(key = "hue")]
    Hue,
    #[dsl(key = "saturation")]
    Saturation,
    #[dsl(key = "color")]
    Color,
    #[dsl(key = "luminosity")]
    Luminosity,
}

impl RasterBlendMode {
    /// 📇️ Every mode in the order pickers offer them.
    pub const ALL: [Self; 16] = [Self::Normal, Self::Multiply, Self::Screen, Self::Overlay, Self::Darken, Self::Lighten, Self::ColorDodge, Self::ColorBurn, Self::HardLight, Self::SoftLight, Self::Difference, Self::Exclusion, Self::Hue, Self::Saturation, Self::Color, Self::Luminosity];

    /// 🏷️ The wire name shared by every encoding.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Multiply => "multiply",
            Self::Screen => "screen",
            Self::Overlay => "overlay",
            Self::Darken => "darken",
            Self::Lighten => "lighten",
            Self::ColorDodge => "colorDodge",
            Self::ColorBurn => "colorBurn",
            Self::HardLight => "hardLight",
            Self::SoftLight => "softLight",
            Self::Difference => "difference",
            Self::Exclusion => "exclusion",
            Self::Hue => "hue",
            Self::Saturation => "saturation",
            Self::Color => "color",
            Self::Luminosity => "luminosity",
        }
    }

    /// 🧩️ The compositor's formula for this mode.
    pub const fn composite(self) -> semio_framework_pixels::compositing::CompositeBlend {
        use semio_framework_pixels::compositing::CompositeBlend;
        match self {
            Self::Normal => CompositeBlend::Normal,
            Self::Multiply => CompositeBlend::Multiply,
            Self::Screen => CompositeBlend::Screen,
            Self::Overlay => CompositeBlend::Overlay,
            Self::Darken => CompositeBlend::Darken,
            Self::Lighten => CompositeBlend::Lighten,
            Self::ColorDodge => CompositeBlend::ColorDodge,
            Self::ColorBurn => CompositeBlend::ColorBurn,
            Self::HardLight => CompositeBlend::HardLight,
            Self::SoftLight => CompositeBlend::SoftLight,
            Self::Difference => CompositeBlend::Difference,
            Self::Exclusion => CompositeBlend::Exclusion,
            Self::Hue => CompositeBlend::Hue,
            Self::Saturation => CompositeBlend::Saturation,
            Self::Color => CompositeBlend::Color,
            Self::Luminosity => CompositeBlend::Luminosity,
        }
    }
}

impl std::str::FromStr for RasterBlendMode {
    type Err = &'static str;
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL.into_iter().find(|mode| mode.name() == name).ok_or("raster-blend-mode-unknown")
    }
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct RasterTransform {
    pub x: f64,
    pub y: f64,
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
}

impl Default for RasterTransform {
    fn default() -> Self { Self { x:0.0,y:0.0,a:1.0,b:0.0,c:0.0,d:1.0 } }
}

impl RasterTransform {
    /// 📐️ Coefficients in the shared compositor's affine order.
    pub fn as_affine(&self)->semio_framework_pixels::compositing::CompositeAffine { [self.a,self.b,self.c,self.d,self.x,self.y] }
    /// 🧭️ Keeps the full placement returned by coordinate-frame conversion.
    pub fn from_affine(value:semio_framework_pixels::compositing::CompositeAffine)->Self {
        let [a,b,c,d,x,y]=value;Self {x,y,a,b,c,d}
    }
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct RasterLayerMask {
    #[value(default = "default_true")]
    pub enabled: bool,
    #[value(default = "default_true")]
    pub linked: bool,
    #[value(default)]
    pub invert: bool,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub image_key: Option<String>,
    #[dsl(block)]
    pub transform: RasterTransform,
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
#[derive(semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub enum RasterLayerNode {
    #[value(rename = "pixel", rename_all = "camelCase")]
    Pixel {
        id: String,
        name: String,
        #[value(default = "default_true")]
        visible: bool,
        #[value(default)]
        locked: bool,
        #[value(default, skip_serializing_if = "is_false")]
        clipping: bool,
        #[value(default, skip_serializing_if = "is_false")]
        alpha_locked: bool,
        #[value(default = "one_f32")]
        opacity: f32,
        #[dsl(key = "blend")]
        #[value(default)]
        blend_mode: RasterBlendMode,
        #[dsl(block)]
        #[value(default)]
        transform: RasterTransform,
        #[dsl(block)]
        mask: Option<RasterLayerMask>,
        width: Option<u32>,
        height: Option<u32>,
        #[dsl(key = "image")]
        image_key: Option<String>,
        #[value(default, skip_serializing_if = "Option::is_none")]
        #[dsl(statements, block)]
        content: Option<semio_s_artifact_raster_raster_content::RasterLayerContent>,
        #[value(default, skip_serializing_if = "Option::is_none")]
        #[dsl(block)]
        style: Option<LayerStyle>,
    },
    #[value(rename = "group", rename_all = "camelCase")]
    Group {
        id: String,
        name: String,
        #[value(default = "default_true")]
        visible: bool,
        #[value(default)]
        locked: bool,
        #[value(default, skip_serializing_if = "is_false")]
        clipping: bool,
        #[value(default = "one_f32")]
        opacity: f32,
        #[dsl(key = "blend")]
        #[value(default)]
        blend_mode: RasterBlendMode,
        #[dsl(block)]
        #[value(default)]
        transform: RasterTransform,
        #[dsl(block)]
        mask: Option<RasterLayerMask>,
        #[dsl(statements, block)]
        children: Vec<RasterLayerNode>,
        #[value(default, skip_serializing_if = "Option::is_none")]
        #[dsl(block)]
        style: Option<LayerStyle>,
    },
    #[value(rename = "adjustment", rename_all = "camelCase")]
    Adjustment {
        id: String,
        name: String,
        #[value(default = "default_true")]
        visible: bool,
        #[value(default)]
        locked: bool,
        #[value(default, skip_serializing_if = "is_false")]
        clipping: bool,
        #[value(default = "one_f32")]
        opacity: f32,
        #[dsl(key = "blend")]
        #[value(default)]
        blend_mode: RasterBlendMode,
        #[dsl(block)]
        #[value(default)]
        transform: RasterTransform,
        #[dsl(key = "kind")]
        adjustment_kind: String,
        #[value(default)]
        params: RasterOwnedMap<semio_framework_value::DslValue>,
    },
}

/// 🧽️ Closes one layer subtree's owned roots. An `Adjustment` layer carries a
/// `RasterOwnedMap<dsl::DslValue>` of parameters whose `Drop` is fail-closed, and a `Group` hides
/// arbitrarily many of them below it, so every seam that throws a layer away — a displaced replay
/// projection, a cold diff, an inverted `create-layer` — closes it through here instead of dropping
/// it and aborting the guest.
/// 💄️ The layer style of a pixel or group layer; an adjustment layer has no silhouette to style.
pub fn layer_style(layer: &RasterLayerNode) -> Option<&LayerStyle> {
    match layer {
        RasterLayerNode::Pixel { style, .. } | RasterLayerNode::Group { style, .. } => style.as_ref(),
        RasterLayerNode::Adjustment { .. } => None,
    }
}
pub fn retire_raster_layer(layer: RasterLayerNode) {
    match layer {
        RasterLayerNode::Adjustment { mut params, .. } => params.retire(),
        RasterLayerNode::Group { children, .. } => retire_raster_layers(children),
        RasterLayerNode::Pixel { .. } => {}
    }
}

/// 🧼️ [`retire_raster_layer`] over a whole forest, in document order.
pub fn retire_raster_layers(layers: Vec<RasterLayerNode>) {
    for layer in layers {
        retire_raster_layer(layer);
    }
}
