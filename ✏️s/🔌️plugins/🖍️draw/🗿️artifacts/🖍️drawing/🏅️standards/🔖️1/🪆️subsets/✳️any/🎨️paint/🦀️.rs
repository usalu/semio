//! 🎨️ Authored appearance values of drawing layers: fills, strokes, text styling and compositing.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;

pub use semio_s_artifact_draw_drawing_shapes::PathSegment;

use crate::stroke::{StrokeAlignment, StrokeArrowhead, StrokeCap, StrokeJoin};

#[path = "../🧬️schema/🖊️stroke/🦀️.rs"]
pub mod stroke;
#[path = "../🧬️schema/🎨️fill/🦀️.rs"]
pub mod fill;
#[path = "../🧬️schema/🎨️fill/🌀️rule/🦀️.rs"]
pub mod fill_rule;
#[path = "../🧬️schema/📝️text/🔤️family/🦀️.rs"]
pub mod font_family;
#[path = "../🧬️schema/✨️compositing/🦀️.rs"]
pub mod compositing;
#[path = "../🧬️schema/📝️text/📐️typography/🦀️.rs"]
pub mod typography;
#[path = "../🧬️schema/📝️text/🧵️path/🦀️.rs"]
pub mod text_path;

// No keyword either: reached only through `semio_framework_value_persistent::list::PagedList<GradientStop, {usize::MAX}>` (a plain, un-tagged list) —
// `parse_record_body` self-terminates on the first unrecognized key regardless, the same reasoning
// verified for `note`'s `NoteImageAsset` nested inside a `Map` value slot.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
pub struct GradientStop {
    pub offset: f64,
    pub color: [f64; 4],
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(tag = "kind", rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(tag = "kind", rename_all = "camelCase"))]
pub enum FillStyle {
    Solid {
        color: [f64; 4],
    },
    LinearGradient {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        #[dsl(table)]
        stops: semio_framework_value_persistent::list::PagedList<GradientStop, {usize::MAX}>,
    },
    RadialGradient {
        cx: f64,
        cy: f64,
        r: f64,
        #[dsl(table)]
        stops: semio_framework_value_persistent::list::PagedList<GradientStop, {usize::MAX}>,
    },
    ConicGradient {
        cx: f64,
        cy: f64,
        angle: f64,
        #[dsl(table)]
        stops: semio_framework_value_persistent::list::PagedList<GradientStop, {usize::MAX}>,
    },
    Pattern {
        asset: semio_framework_value::paged::PagedUtf8<{usize::MAX}>,
        width: f64,
        height: f64,
        transform: [f64; 6],
        #[value(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
        opacity: Option<f64>,
    },
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
pub struct StrokeStyle {
    pub color: [f64; 4],
    pub width: f64,
    pub cap: StrokeCap,
    pub join: StrokeJoin,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    pub dash: Option<semio_framework_value_persistent::list::PagedList<f64, {usize::MAX}>>,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    pub miter_limit: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    pub dash_offset: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    pub align: Option<StrokeAlignment>,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    pub start_arrow: Option<StrokeArrowhead>,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    pub end_arrow: Option<StrokeArrowhead>,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    #[dsl(statements)]
    pub paint: Option<FillStyle>,
}

impl StrokeStyle {
    /// 🖊️ A centred, undashed, undecorated stroke.
    pub fn solid(color: [f64; 4], width: f64, cap: StrokeCap, join: StrokeJoin) -> Self {
        Self { color, width, cap, join, dash: None, miter_limit: None, dash_offset: None, align: None, start_arrow: None, end_arrow: None, paint: None }
    }
    /// 📐️ The authored miter limit or the default.
    pub fn miter_limit_or_default(&self) -> f64 {
        self.miter_limit.unwrap_or(crate::stroke::DEFAULT_MITER_LIMIT)
    }
    /// 🧭️ Whether this stroke needs resolved outline geometry because no vector format or canvas states it natively.
    pub fn decorated(&self) -> bool {
        self.align.is_some() || self.start_arrow.is_some() || self.end_arrow.is_some()
    }
}
