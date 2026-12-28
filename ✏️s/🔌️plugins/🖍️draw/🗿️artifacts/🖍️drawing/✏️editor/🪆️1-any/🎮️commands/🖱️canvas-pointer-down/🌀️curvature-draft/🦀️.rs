//! 🌀️ The curvature tool on the canvas: its press, the statechart guards and actions over the geometry draft, the layer a
//! finished draft yields and what is painted meanwhile.

use super::*;
use semio_s_artifact_draw_drawing_geometry::curvature::curvature_path;

/// 🖱️ One press of the curvature tool: the pointer and the point hit radius in world units.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawingCurvePress {
    pub pointer: DrawingPointer,
    pub tolerance: f64,
}

fn press_of(event: Option<&canvas_tool::Event>) -> Option<&DrawingCurvePress> {
    match event {
        Some(canvas_tool::Event::CurveDown(press)) => Some(press),
        _ => None,
    }
}

/// 🌱️ The first press of a curvature draft.
pub(super) fn start_curve(ctx: &mut DrawingToolContext, event: Option<&canvas_tool::Event>, sink: &mut Vec<Command<canvas_tool::CanvasTool>>) {
    ctx.curve = Default::default();
    press_curve(ctx, event, sink);
}

pub(super) fn press_curve(ctx: &mut DrawingToolContext, event: Option<&canvas_tool::Event>, _sink: &mut Vec<Command<canvas_tool::CanvasTool>>) {
    let Some(press) = press_of(event) else { return };
    ctx.utility = press.pointer.utility.clone();
    ctx.cursor = press.pointer.world;
    ctx.curve.press(press.pointer.world, press.tolerance, press.pointer.alt);
}

pub(super) fn drag_curve(ctx: &mut DrawingToolContext, event: Option<&canvas_tool::Event>, _sink: &mut Vec<Command<canvas_tool::CanvasTool>>) {
    let Some(canvas_tool::Event::PointerMove(sample)) = event else { return };
    ctx.curve.drag(sample.world, sample.threshold);
    ctx.cursor = sample.world;
}

pub(super) fn release_curve(ctx: &mut DrawingToolContext, _event: Option<&canvas_tool::Event>, _sink: &mut Vec<Command<canvas_tool::CanvasTool>>) {
    ctx.curve.release();
}

pub(super) fn curve_closing(ctx: &DrawingToolContext, _event: Option<&canvas_tool::Event>) -> bool {
    ctx.curve.closing()
}

pub(super) fn curve_keeps_points(ctx: &DrawingToolContext, _event: Option<&canvas_tool::Event>) -> bool {
    ctx.curve.points.len() > 1
}

pub(super) fn remove_curve_point(ctx: &mut DrawingToolContext, _event: Option<&canvas_tool::Event>, _sink: &mut Vec<Command<canvas_tool::CanvasTool>>) {
    ctx.curve.remove_last();
}

pub(super) fn discard_curve(ctx: &mut DrawingToolContext, _event: Option<&canvas_tool::Event>, _sink: &mut Vec<Command<canvas_tool::CanvasTool>>) {
    ctx.curve = Default::default();
}

fn publish_curve(ctx: &mut DrawingToolContext, document: &DrawingSnapshot, closed: bool, identity: Option<semio_s_artifact_draw_drawing_model::identity::DrawingIdentity>, sink: &mut Vec<Command<canvas_tool::CanvasTool>>) {
    if let Some(identity) = identity.filter(|_| ctx.curve.points.len() > 1) {
        let mut layer = create_drawing_path_layer(identity, "", curvature_path(&ctx.curve.points, closed).into_iter().collect());
        crate::initialize_appearance(&mut layer);
        let leaf = semio_s_artifact_draw_drawing_structure::create_layer::mutation::create_layer(None, Some(document.layers.len()), layer);
        sink.push(Command::Effect(ToolYield::upsert(DRAWING_TOOL_LEAF_KEY, leaf)));
        sink.push(Command::Effect(ToolYield::Commit));
    }
    ctx.curve = Default::default();
}

/// ✅️ Enter or a double click commits the open path.
pub(super) fn yield_curve(ctx: &mut DrawingToolContext, event: Option<&canvas_tool::Event>, sink: &mut Vec<Command<canvas_tool::CanvasTool>>) {
    let Some(canvas_tool::Event::CommitDraft(commit)) = event else { return };
    publish_curve(ctx, &commit.base.document, false, commit.identity.clone(), sink);
}

/// 🔁️ The release on the first point commits the closed path.
pub(super) fn close_curve(ctx: &mut DrawingToolContext, event: Option<&canvas_tool::Event>, sink: &mut Vec<Command<canvas_tool::CanvasTool>>) {
    let Some(canvas_tool::Event::PointerUp(release)) = event else { return };
    publish_curve(ctx, &release.base.document, true, release.identity.clone(), sink);
}

/// 👁️ The draft as the canvas paints it.
pub fn curve_preview_segments(ctx: &DrawingToolContext, pressed: bool) -> Vec<PathSegment> {
    ctx.curve.path((!pressed).then_some(ctx.cursor))
}
