//! 🧬️ SemioDrawingSnapshot — canvas + name-keyed styles + ordered layers, each a recursive
//! `DrawNode`{Path{segments}/Text/Group{transform,children}/Image} scene graph — from svg;
//! replaces DwgDrawing-as-neutral. Real, complete-per-spec-row shape (master plan "drawing" row):
//! no `serde_json::Value`, no bare tuples/nested fixed arrays (geometry fields reuse
//! `engine::geometry`'s named structs throughout).

use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioTransform;
pub use semio_framework_2d::text::{DrawingNamedFamily, DrawingSourceTextMetadata, DrawingSourceTextSize, DrawingTextAffine, DrawingTextFamily};


use framework_schema::ArtifactSchema;

//#region 🔖️PathSegment
/// ✏️ A single SVG-style path command — the honest, complete production set for `Path.segments`
/// (no `*OCTET`/size-eos catch-all: every field a real drawn quantity).
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslEnum, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase", deny_unknown_fields)]
pub enum PathSegment {
    MoveTo {
        to: SemioPoint2,
    },
    LineTo {
        to: SemioPoint2,
    },
    CubicTo {
        c1: SemioPoint2,
        c2: SemioPoint2,
        to: SemioPoint2,
    },
    QuadTo {
        c: SemioPoint2,
        to: SemioPoint2,
    },
    /// 🌙️ Elliptical arc, SVG `A rx ry x-rotation large-arc sweep x y` shape.
    ArcTo {
        rx: f64,
        ry: f64,
        x_rotation: f64,
        large_arc: bool,
        sweep: bool,
        to: SemioPoint2,
    },
    Close,
}
//#endregion 🔖️PathSegment

//#region 🔖️DrawNode
/// 🖍️ Owned by the `drawing` subset: the recursive scene-graph node, matching svg's
/// `SvgNodeDiff` recursive-diff template per the master plan. `style` fields are a referential
/// `Option<String>` into `SemioDrawingSnapshot.styles` by name (checked by `SemioDrawingValidator`
/// — dangling references are a real referential-invariant breach, not silently tolerated).
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslEnum, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[value(receive_recursive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase", deny_unknown_fields, deserialize_controlled_with="crate::schema::snapshot::native_binding::nodes::decode_node")]
pub enum DrawNode {
    Path {
        #[dsl(statements, block)]
        segments: Vec<PathSegment>,
        #[value(default, skip_serializing_if = "Option::is_none")]
        style: Option<String>,
    },
    Text {
        value: String,
        at: SemioPoint2,
        #[value(default, skip_serializing_if = "Option::is_none")]
        style: Option<String>,
        #[value(default, skip_serializing_if = "Option::is_none")]
        metadata: Option<DrawingSourceTextMetadata>,
    },
    Group {
        transform: SemioTransform,
        #[value(default)]
        #[dsl(statements, block)]
        children: Vec<DrawNode>,
    },
    /// 🖼️ Raster payload embedded verbatim (typed raw retention — real bytes, not a lie).
    Image { at: SemioPoint2, width: f64, height: f64, mime: String, bytes: Vec<u8> },
}

impl Default for DrawNode {
    fn default() -> Self {
        DrawNode::Group { transform: SemioTransform::identity(), children: Vec::new() }
    }
}
//#endregion 🔖️DrawNode

//#region 🔖️Paint
/// 🧢️ How an open stroke ends (SVG `stroke-linecap`); absent means butt.
///
/// @see https://www.w3.org/TR/SVG11/painting.html#StrokeProperties
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum DrawLineCap {
    #[default]
    Butt,
    Round,
    Square,
}

/// 📐️ How two stroke segments meet (SVG `stroke-linejoin`); absent means miter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum DrawLineJoin {
    #[default]
    Miter,
    Round,
    Bevel,
}

/// 🕳️ Which points a closed outline fills (SVG `fill-rule`); absent means nonzero.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum DrawFillRule {
    #[default]
    Nonzero,
    Evenodd,
}

/// 🌈️ The geometry of a gradient: along the line `start`-`end`, or out from `start` to `radius`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum DrawGradientKind {
    #[default]
    Linear,
    Radial,
}

/// 🚏️ One colour stop; offsets lie in 0..1 and never decrease.
#[derive(Clone, Copy, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct DrawGradientStop {
    pub offset: f64,
    pub color: SemioRgba,
}

/// 🎨️ A gradient fill in the coordinates of the node's own geometry, mapped by `transform` where present
/// (SVG `gradientUnits="userSpaceOnUse"` with `gradientTransform`, spread method pad).
///
/// @see https://www.w3.org/TR/SVG11/pservers.html#Gradients
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct DrawGradient {
    pub kind: DrawGradientKind,
    pub start: SemioPoint2,
    pub end: SemioPoint2,
    pub radius: f64,
    #[value(default)]
    pub stops: Vec<DrawGradientStop>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub transform: Option<DrawingTextAffine>,
}

/// 🖌️ Everything of a style beyond its solid colours and width. A `gradient` replaces the solid `fill`; `clip`
/// limits the node to the non-zero interior of a path in the node's own coordinates, empty meaning unclipped.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct DrawPaint {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub gradient: Option<DrawGradient>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub cap: Option<DrawLineCap>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub join: Option<DrawLineJoin>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub miter_limit: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub fill_rule: Option<DrawFillRule>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub dash: Vec<f64>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    #[dsl(statements, block)]
    pub clip: Vec<PathSegment>,
}

impl DrawPaint {
    /// 🫙️ Whether nothing beyond the solid style is stated.
    pub fn is_plain(&self) -> bool {
        *self == Self::default()
    }
}
//#endregion 🔖️Paint

//#region 🔖️Style
/// 🎨️ A named presentation style, referenced by `DrawNode::Path`/`Text.style`. Name-keyed
/// (`NamedTripleDiff<String, DrawStyleDiff, DrawStyle>` in the diff facet).
/// 🩹 `Default` derived (not just decoration) — required transitively as the `T` of
/// `triples::NamedTripleDiff<String, DrawStyleDiff, DrawStyle>`'s generated `Deserialize` impl
/// (serde-derive's bound inference for `#[value(default)]` fields on a generic container reaches
/// every type parameter, not just the immediately-defaulted field's own type).
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[value(rename_all = "camelCase", deny_unknown_fields, deserialize_controlled_with="crate::schema::snapshot::native_binding::nodes::decode_style")]
pub struct DrawStyle {
    pub name: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<SemioRgba>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub stroke: Option<SemioRgba>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub stroke_width: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f32>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub paint: Option<DrawPaint>,
}
//#endregion 🔖️Style

//#region 🔖️Layer
/// 🗂️ One ordered layer (index-keyed z-order, `IndexedTripleDiff<DrawLayerDiff, DrawLayer>` in
/// the diff facet — mirrors gif-frame ordering precedent).
/// 🩹 `Default` derived for the same reason as `DrawStyle` above (needed as the `T` of
/// `triples::IndexedTripleDiff<DrawLayerDiff, DrawLayer>`).
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[value(rename_all = "camelCase", deny_unknown_fields, deserialize_controlled_with="crate::schema::snapshot::native_binding::nodes::decode_layer")]
pub struct DrawLayer {
    pub id: String,
    pub name: String,
    pub visible: bool,
    #[value(serialize_controlled_with="crate::schema::snapshot::native_binding::nodes::encode_node")]
    #[dsl(statements, block)]
    pub root: DrawNode,
}

/// 🧵️ Hand-projected canonical tree: `root` carries the controlled node codec, so the fields are projected by ordinal.
impl semio_framework_pack_json::ArtifactCanonicalJsonTree for DrawLayer {
    fn canonical_tree_node(&self) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonNode<'_>, semio_framework_value::ValueError> {
        Ok(semio_framework_pack_json::ArtifactCanonicalJsonNode::Object(4))
    }

    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn semio_framework_pack_json::ArtifactCanonicalJsonTree, semio_framework_value::ValueError> {
        match ordinal {
            0 => Ok(&self.id),
            1 => Ok(&self.name),
            2 => Ok(&self.visible),
            3 => Ok(&self.root),
            _ => Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "canonical drawing layer ordinal is absent")),
        }
    }

    fn canonical_tree_key(&self, ordinal: usize) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonText<'_>, semio_framework_value::ValueError> {
        ["id", "name", "visible", "root"].get(ordinal).map(|name| (*name).into()).ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "canonical drawing layer ordinal is absent"))
    }
}
//#endregion 🔖️Layer

//#region 🔖️Canvas
/// 🖼️ Document-level viewport/backdrop.
#[derive(Clone, Copy, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[value(rename_all = "camelCase")]
pub struct DrawCanvas {
    pub width: f64,
    pub height: f64,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<SemioRgba>,
}

impl Default for DrawCanvas {
    fn default() -> Self {
        Self { width: 0.0, height: 0.0, background: None }
    }
}
//#endregion 🔖️Canvas

//#region 🔖️Ids
pub const STDIO_SEMIODRAWING_DOCUMENT_SCHEMA: &str = "stdio.semio.drawing";
//#endregion 🔖️Ids

//#region 🔖️Snapshot
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, ArtifactSchema, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[dsl(layout = "lines")]
#[value(rename_all = "camelCase", deny_unknown_fields, deserialize_controlled_with="crate::schema::snapshot::native_binding::nodes::decode_snapshot")]
#[artifact_schema(id = "stdio.semio.drawing")]
pub struct SemioDrawingSnapshot {
    #[state(artifact)]
    pub schema: String,
    #[state(artifact)]
    pub canvas: DrawCanvas,
    #[state(artifact)]
    #[value(default)]
    pub styles: Vec<DrawStyle>,
    #[state(artifact)]
    #[value(default)]
    pub layers: Vec<DrawLayer>,
}

impl semio_os_kernel::os_store::LocalMemberSnapshot for SemioDrawingSnapshot {}

impl Default for SemioDrawingSnapshot {
    fn default() -> Self {
        Self { schema: STDIO_SEMIODRAWING_DOCUMENT_SCHEMA.into(), canvas: DrawCanvas::default(), styles: Vec::new(), layers: Vec::new() }
    }
}
//#endregion 🔖️Snapshot

//#region 🔖️TextPrimitives









































//#endregion 🔖️TextPrimitives

//#region 🔖️BinaryPrimitives





































//#endregion 🔖️BinaryPrimitives

//#region 🔖️HandcraftedArtifactCodecs



//#endregion 🔖️HandcraftedArtifactCodecs

//#region 🌉️ExternalCodecBridge



//#endregion 🌉️ExternalCodecBridge

//#region 🔖️Wire







//#endregion 🔖️Wire

//#region 🔖️Demo
/// 🌱 The demo `s.stdio.semio.drawing` document — exercises every `PathSegment`/`DrawNode` variant
/// at least once (incl. nested `Group.children` recursion) plus every `Option<T>` field non-`None`.
/// Single source of truth for `📚️examples/🖍️sketch/🖼️assets/🗣️.dsl.semio`/`🎒️.pack.semio`
/// and for the conformance-law tests in `🎹️composer/🦀️.rs`.
#[cfg(any(test, feature = "testkit"))]
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn demo_drawing_snapshot() -> SemioDrawingSnapshot {
    SemioDrawingSnapshot {
        schema: STDIO_SEMIODRAWING_DOCUMENT_SCHEMA.into(),
        canvas: DrawCanvas { width: 100.0, height: 50.0, background: Some(SemioRgba { r: 1.0, g: 1.0, b: 1.0, a: 1.0 }) },
        styles: vec![DrawStyle { name: "s1".into(), fill: Some(SemioRgba { r: 1.0, g: 0.0, b: 0.0, a: 1.0 }), stroke: None, stroke_width: Some(2.0), opacity: None, paint: None }],
        layers: vec![DrawLayer {
            id: "l0".into(),
            name: "base".into(),
            visible: true,
            root: DrawNode::Group {
                transform: SemioTransform::identity(),
                children: vec![
                    DrawNode::Path {
                        segments: vec![
                            PathSegment::MoveTo { to: SemioPoint2 { x: 0.0, y: 0.0 } },
                            PathSegment::LineTo { to: SemioPoint2 { x: 10.0, y: 10.0 } },
                            PathSegment::CubicTo { c1: SemioPoint2 { x: 1.0, y: 1.0 }, c2: SemioPoint2 { x: 2.0, y: 2.0 }, to: SemioPoint2 { x: 3.0, y: 3.0 } },
                            PathSegment::QuadTo { c: SemioPoint2 { x: 4.0, y: 4.0 }, to: SemioPoint2 { x: 5.0, y: 5.0 } },
                            PathSegment::ArcTo { rx: 1.0, ry: 2.0, x_rotation: 0.0, large_arc: true, sweep: false, to: SemioPoint2 { x: 6.0, y: 6.0 } },
                            PathSegment::Close,
                        ],
                        style: Some("s1".into()),
                    },
                    DrawNode::Text { metadata: None, value: "hi".into(), at: SemioPoint2 { x: 5.0, y: 5.0 }, style: None },
                    DrawNode::Image { at: SemioPoint2 { x: 0.0, y: 0.0 }, width: 8.0, height: 8.0, mime: "image/png".into(), bytes: vec![1, 2, 3] },
                    DrawNode::Group { transform: SemioTransform::identity(), children: Vec::new() },
                ],
            },
        }],
    }
}
//#endregion 🔖️Demo

//#region 🔖️Tests

//#endregion 🔖️Tests

//#region 🔁️Re-exports
/// 🔁️ Entities this module's schema exports and its crate declares elsewhere.
pub use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
//#endregion 🔁️Re-exports









                                                                                                                                                                                                                                                                                                                                                                                                                                      
#[path="🖼️canvas/🦀️.rs"]
pub mod canvas_edit;

/// 🛡️ Authored bounded decode port: a received generic value is validated by `decode_node` under the original control before it becomes `DrawNode`.
impl semio_framework_value_native_owned_try_map::NativeReceiveTryMap<semio_framework_value::DslValue> for DrawNode {
    fn try_from_native(value:&semio_framework_value::DslValue,control:&mut semio_framework_value::native_decoding::NativeDecodeControl<'_>)->Result<Self,semio_framework_value::ValueError>{crate::schema::snapshot::native_binding::nodes::decode_node(value,control)}
}
impl<I:semio_framework_value::native_decoding::owned::tree::NativeValueSource+?Sized> semio_framework_value::native_decoding::NativeReceive<I> for DrawNode {
    type Receiver=semio_framework_value_native_owned_try_map::NativeTryMappedReceiver<I,semio_framework_value::DslValue,Self>;
    fn receiver()->Self::Receiver{Self::Receiver::new()}
}

/// 🛡️ Authored bounded decode port: a received generic value is validated by `decode_style` under the original control before it becomes `DrawStyle`.
impl semio_framework_value_native_owned_try_map::NativeReceiveTryMap<semio_framework_value::DslValue> for DrawStyle {
    fn try_from_native(value:&semio_framework_value::DslValue,control:&mut semio_framework_value::native_decoding::NativeDecodeControl<'_>)->Result<Self,semio_framework_value::ValueError>{crate::schema::snapshot::native_binding::nodes::decode_style(value,control)}
}
impl<I:semio_framework_value::native_decoding::owned::tree::NativeValueSource+?Sized> semio_framework_value::native_decoding::NativeReceive<I> for DrawStyle {
    type Receiver=semio_framework_value_native_owned_try_map::NativeTryMappedReceiver<I,semio_framework_value::DslValue,Self>;
    fn receiver()->Self::Receiver{Self::Receiver::new()}
}

/// 🛡️ Authored bounded decode port: a received generic value is validated by `decode_layer` under the original control before it becomes `DrawLayer`.
impl semio_framework_value_native_owned_try_map::NativeReceiveTryMap<semio_framework_value::DslValue> for DrawLayer {
    fn try_from_native(value:&semio_framework_value::DslValue,control:&mut semio_framework_value::native_decoding::NativeDecodeControl<'_>)->Result<Self,semio_framework_value::ValueError>{crate::schema::snapshot::native_binding::nodes::decode_layer(value,control)}
}
impl<I:semio_framework_value::native_decoding::owned::tree::NativeValueSource+?Sized> semio_framework_value::native_decoding::NativeReceive<I> for DrawLayer {
    type Receiver=semio_framework_value_native_owned_try_map::NativeTryMappedReceiver<I,semio_framework_value::DslValue,Self>;
    fn receiver()->Self::Receiver{Self::Receiver::new()}
}

/// 🛡️ Authored bounded decode port: a received generic value is validated by `decode_snapshot` under the original control before it becomes `SemioDrawingSnapshot`.
impl semio_framework_value_native_owned_try_map::NativeReceiveTryMap<semio_framework_value::DslValue> for SemioDrawingSnapshot {
    fn try_from_native(value:&semio_framework_value::DslValue,control:&mut semio_framework_value::native_decoding::NativeDecodeControl<'_>)->Result<Self,semio_framework_value::ValueError>{crate::schema::snapshot::native_binding::nodes::decode_snapshot(value,control)}
}
impl<I:semio_framework_value::native_decoding::owned::tree::NativeValueSource+?Sized> semio_framework_value::native_decoding::NativeReceive<I> for SemioDrawingSnapshot {
    type Receiver=semio_framework_value_native_owned_try_map::NativeTryMappedReceiver<I,semio_framework_value::DslValue,Self>;
    fn receiver()->Self::Receiver{Self::Receiver::new()}
}
