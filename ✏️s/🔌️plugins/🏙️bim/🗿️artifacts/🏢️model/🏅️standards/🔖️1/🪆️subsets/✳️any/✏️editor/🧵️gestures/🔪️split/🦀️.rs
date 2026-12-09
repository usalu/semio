//! ✂️ The split tool: the pointer hovers a wall of the storey, the cut across it shows where the wall would part, and one click writes the `split-wall` that parts it there, the new
//! half getting an id minted from the authoring seed. A cut at an end of the wall (or one the model would refuse) shows as a warning and writes nothing. Curtain walls do not split.

use semio_s_artifact_bim_model_coordination::editor::bim::gestures::opening::nearest_host_of;
use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::{axis_point_at, axis_tangent_at, P};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{Pointer, Step, Tool, ToolContext, ToolEvent, PICK_PIXELS, REJECTED};
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::{Mark, Preview, Style};
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;

/// 📏️ How far past the face of the wall the cut mark reaches, in metres.
const CUT_REACH: f64 = 0.15;

/// ✂️ A cut under the pointer: the wall, the fraction of its axis, the two ends of the mark across it and whether the model accepts it.
struct Cut {
    wall: String,
    t: f64,
    mark: [P; 2],
    valid: bool,
}

/// ✂️ The state of the split tool: the cut under the pointer.
#[derive(Default)]
pub struct Split {
    hover: Option<Cut>,
}

/// ✂️ The split of `wall` at `t` as the preview asks the model about it.
pub fn probe(wall: &str, t: f64) -> ModelMutation {
    ModelMutation::SplitWall(semio_s_artifact_bim_model_mut_any_177::standards::v1::subsets::any::schema::mutations::split_wall::SplitWall { id: wall.to_string(), t, new_id: "probe".into() })
}

/// 🛡️ Whether the model accepts the split of `wall` at `t`, asked without a pass over the model's openings, sweeps and components on every move: what does not depend on `t` (no component carried by the wall, no id taken) is asked once per model
/// at the middle of the wall and kept, what does (both parts keep a length) is asked of the wall alone. A wall that cannot be split at its middle cannot be split anywhere, so the middle stands for the host.
pub fn splits(ctx: &ToolContext<'_>, wall: &str, t: f64) -> bool {
    if ctx.identity.is_none() {
        return ctx.accepts(&probe(wall, t));
    }
    let Some(row) = ctx.snapshot.walls.get(wall) else { return false };
    let hosted = *ctx.memo("split-host", wall, || ctx.accepts(&probe(wall, 0.5)));
    let mut alone = semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot::default();
    alone.walls.cold_insert(wall.to_string(), row.clone());
    hosted && semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::accepts_on(&alone, &probe(wall, t))
}

impl Split {
    fn cut(ctx: &ToolContext<'_>, pointer: &Pointer) -> Option<Cut> {
        let host = nearest_host_of(ctx, pointer.at, pointer.tolerance * PICK_PIXELS).filter(|host| ctx.snapshot.walls.contains_key(&host.host))?;
        let t = if host.length > 0.0 { host.offset / host.length } else { 0.0 };
        let (at, tangent) = (axis_point_at(&host.axis, host.offset), axis_tangent_at(&host.axis, host.offset));
        let reach = host.thickness / 2.0 + CUT_REACH;
        let mark = [[at[0] - tangent[1] * reach, at[1] + tangent[0] * reach], [at[0] + tangent[1] * reach, at[1] - tangent[0] * reach]];
        Some(Cut { valid: splits(ctx, &host.host, t), wall: host.host, t, mark })
    }
}

impl Tool for Split {
    fn event(&mut self, ctx: &mut ToolContext<'_>, event: &ToolEvent) -> Step {
        match event {
            ToolEvent::Move(pointer) => {
                self.hover = Self::cut(ctx, pointer);
                Step::default()
            }
            ToolEvent::Down(pointer) => {
                self.hover = Self::cut(ctx, pointer);
                match self.hover.as_ref() {
                    None => Step::default(),
                    Some(Cut { valid: false, .. }) => Step::refuse(REJECTED),
                    Some(cut) => {
                        let (id, t) = (cut.wall.clone(), cut.t);
                        let new_id = ctx.mint("wall");
                        Step::write(ctx, ModelMutation::SplitWall(semio_s_artifact_bim_model_mut_any_177::standards::v1::subsets::any::schema::mutations::split_wall::SplitWall { id, t, new_id }))
                    }
                }
            }
            ToolEvent::Escape | ToolEvent::Lost => {
                self.hover = None;
                Step::default()
            }
            ToolEvent::Up(_) | ToolEvent::Double(_) | ToolEvent::Finish => Step::default(),
        }
    }

    fn preview(&self, _ctx: &ToolContext<'_>) -> Preview {
        let Some(cut) = self.hover.as_ref() else { return Preview::default() };
        Preview::of(vec![Mark::path(&cut.mark, false, if cut.valid { Style::Ghost } else { Style::Warning })])
    }
}


