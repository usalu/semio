//! 🖌️ `apply-paint-stroke` — one brush or eraser stroke stated as its INTENT rather than as the pixels it left
//! behind: the object and paint layer it lands on, the brush (sRGB colour, radius, hardness, opacity, eraser) and the UV
//! points of its dabs in drawing order. The pixels are derived on every application from the base layer, so the
//! stroke replays onto whatever the layer holds by then and every brush parameter stays editable in history
//! (design `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️30/NON-DESTRUCTIVE-HISTORY-EDITING/📋️design.md` §5).

use semio_s_artifact_lowpoly_lowpoly_model::PixelRun;
use semio_s_artifact_lowpoly_lowpoly_model::paint_texture::{object_uv_chart, paint_brush_stroke, BrushStroke, UvChart};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{LowpolyObject, LowpolySnapshot};
#[cfg(test)]
use serde::{Deserialize, Serialize};

//#region 🔖️Payload
#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(Serialize, Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ApplyPaintStroke {
    pub object_id: String,
    pub layer_index: usize,
    pub eraser: bool,
    pub color: [f32; 3],
    pub radius: f32,
    pub hardness: f32,
    pub opacity: f32,
    pub spacing: f32,
    pub square: bool,
    pub points: Vec<[f32; 2]>,
    /// 🪪️ The id of the layer at the author's `layer_index`, so the edit follows that layer wherever it moves; absent addresses by index.
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, serde(default, skip_serializing_if = "Option::is_none"))]
    pub layer_id: Option<String>,
    /// 🧊️ Whether the dabs were painted on the model: the paint then follows its surface across UV seams and stays off islands
    /// that are only near in the texture.
    #[value(default, skip_serializing_if = "std::ops::Not::not")]
    #[cfg_attr(test, serde(default, skip_serializing_if = "std::ops::Not::not"))]
    pub surface: bool,
}

impl ApplyPaintStroke {
    /// 🧪️ The payload's own invariant, independent of any document: every colour channel, the hardness and the opacity
    /// within `[0, 1]`, a positive finite radius, and at least one dab, every one of them on the texture (`u`, `v` within
    /// `[0, 1]`).
    pub fn invariant_violation(&self) -> Option<String> {
        let unit = |value: f32| value.is_finite() && (0.0..=1.0).contains(&value);
        if !self.color.iter().all(|channel| unit(*channel)) {
            return Some(format!("Every colour channel must lie within [0, 1], got {:?}.", self.color));
        }
        if !(self.radius.is_finite() && self.radius > 0.0) {
            return Some(format!("The brush radius must be positive and finite, got {}.", self.radius));
        }
        if !unit(self.hardness) || !unit(self.opacity) {
            return Some(format!("Brush hardness and opacity must lie within [0, 1], got {} and {}.", self.hardness, self.opacity));
        }
        if !(unit(self.spacing) && self.spacing > 0.0) {
            return Some(format!("The dab spacing must lie within (0, 1], got {}.", self.spacing));
        }
        if self.points.is_empty() {
            return Some("A stroke needs at least one dab.".into());
        }
        self.points.iter().find(|point| !unit(point[0]) || !unit(point[1])).map(|point| format!("Every dab must lie on the texture, got ({}, {}).", point[0], point[1]))
    }

    /// 🎨️ The brush colour as the bytes it writes: every channel scaled to `0..=255` and rounded half away from zero.
    pub fn color_bytes(&self) -> [u8; 3] {
        self.color.map(|channel| (channel.clamp(0.0, 1.0) * 255.0).round() as u8)
    }

    /// 🗺️ The chart of `object` this stroke follows; `None` for a stroke on the flat texture.
    pub fn chart(&self, object: &LowpolyObject) -> Option<UvChart> {
        self.surface.then(|| object_uv_chart(object)).flatten()
    }

    /// 🖌️ This stroke as the brush paints it, over `chart`.
    pub fn brush<'a>(&'a self, chart: Option<&'a UvChart>) -> BrushStroke<'a> {
        BrushStroke { color: self.color_bytes(), radius: self.radius, hardness: self.hardness, opacity: self.opacity, spacing: self.spacing, square: self.square, eraser: self.eraser, points: &self.points, chart }
    }

    /// 🎨️ The pixel runs this stroke writes into `base`'s layer: the whole stroke painted once onto the layer's buffer (a
    /// never-painted layer reads as transparent), then diffed per RGBA pixel against the untouched buffer. `None` when the
    /// object or layer is missing.
    pub fn runs(&self, base: &LowpolySnapshot) -> Result<Option<Vec<PixelRun>>,semio_framework_value::ValueError> {
        let Some(object) = base.objects.iter().find(|object| object.id == self.object_id) else { return Ok(None) };
        let Some(layer) = object.layer_position(self.layer_index, self.layer_id.as_deref()).map(|at| &object.paint_layers[at]) else { return Ok(None) };
        let before = layer.materialized_pixels(object.texture_side())?;
        let mut after = before.clone();
        paint_brush_stroke(&mut after, object.texture_side(), &self.brush(self.chart(object).as_ref()));
        Ok(Some(semio_s_artifact_lowpoly_lowpoly_model::pixel_runs_from_diff(&before, &after).into_iter().map(|(offset, bytes)| PixelRun { offset, bytes }).collect()))
    }

    /// ➕️ This stroke followed by `tick` as ONE stroke — the dabs appended — when both land on the same layer with the
    /// same brush; `None` otherwise.
    pub fn then(&self, tick: &ApplyPaintStroke) -> Option<ApplyPaintStroke> {
        let brush = |stroke: &ApplyPaintStroke| (stroke.object_id.clone(), stroke.layer_index, stroke.eraser, stroke.color.map(f32::to_bits), stroke.radius.to_bits(), stroke.hardness.to_bits(), stroke.opacity.to_bits(), stroke.spacing.to_bits(), stroke.square, stroke.layer_id.clone(), stroke.surface);
        (brush(self) == brush(tick)).then(|| ApplyPaintStroke { points: self.points.iter().chain(&tick.points).copied().collect(), ..self.clone() })
    }
}

impl<Op> protocol::MutationKind<LowpolySnapshot, Op> for ApplyPaintStroke
where
    Op: protocol::Mutation<LowpolySnapshot, Diff = semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "apply", entity: "paint-stroke", kind: "apply-paint-stroke", record: "AppliedPaintStroke" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        let count = self.points.len();
        let (dabs, tupfer) = if count == 1 { ("1 dab".to_string(), "1 Tupfer".to_string()) } else { (format!("{count} dabs"), format!("{count} Tupfern")) };
        if self.eraser {
            semio_ui_locale::LocalizedLabel::native(&format!("Erase a stroke of {dabs} on layer {} of \"{}\"", self.layer_index, self.object_id), &format!("Einen Strich aus {tupfer} auf Ebene {} von \"{}\" radieren", self.layer_index, self.object_id))
        } else {
            semio_ui_locale::LocalizedLabel::native(&format!("Paint a stroke of {dabs} on layer {} of \"{}\"", self.layer_index, self.object_id), &format!("Einen Strich aus {tupfer} auf Ebene {} von \"{}\" malen", self.layer_index, self.object_id))
        }
    }
    fn target(&self) -> Vec<String> {
        vec![self.object_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<LowpolySnapshot, Op> for ApplyPaintStroke
where
    Op: protocol::ColdMutation<LowpolySnapshot, ReferenceDiff = semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff> + From<crate::edit_paint_layer::EditPaintLayer>,
{
    fn diff(&self, base: &LowpolySnapshot) -> protocol::MutationOutcome<<Op as protocol::ColdMutation<LowpolySnapshot>>::ReferenceDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &LowpolySnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
        super::inverse::inverse(self, base)?
    
    })
}
}
//#endregion 🔖️Payload

//#region 🧪️Laws
//#endregion 🧪️Laws
