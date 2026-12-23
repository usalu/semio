//! 📐️ Trim or extend two walls to a corner: press the first wall on the side that stays, then the second one the same way. Each wall that does not already end where the two meet gets one
//! `trim-extend-wall`, both in one history row. Parallel walls and a pair that already meets are refused. Escape drops the first wall.

use semio_s_artifact_bim_model_coordination::editor::bim::gestures::transform::outline;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{Pointer, Step, Tool, ToolContext, ToolEvent, PICK_PIXELS};
use semio_s_artifact_bim_model_modify::standards::v1::subsets::any::schema::mutations::modify::cut::{locate, meeting, trim_extend};
use semio_s_artifact_bim_model_modify::standards::v1::subsets::any::schema::mutations::modify::WallEnd;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Axis;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::{axis_ends, flatten, point2, P};
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::{Mark, Preview, Style};

/// 🚫️ The two walls never meet, or already end in their corner.
pub const NO_CORNER: &str = "bim.corner.none";
/// 📏️ The flattening tolerance of a previewed arc, in metres.
const FLATTEN_TOLERANCE: f64 = 0.01;

/// 📐️ The first wall of a corner with the point it was pressed at, and the pointer.
#[derive(Default)]
pub struct Corner {
    held: Option<(String, P)>,
    pointer: Option<Pointer>,
}

/// ✂️ The end of the wall that moves so the part under `at` stays and reaches the line of `other`, with the axis it then has; none when it already ends there or never meets it.
fn turned(snapshot: &ModelSnapshot, wall: &str, other: &str, at: P) -> Option<(WallEnd, Axis)> {
    let (row, target) = (snapshot.walls.get(wall)?, snapshot.walls.get(other)?);
    let meet = meeting(&row.axis, &target.axis, point2(at))?;
    let end = if locate(&row.axis, point2(at)) < meet { WallEnd::End } else { WallEnd::Start };
    trim_extend(&row.axis, end, &target.axis).ok().map(|trimmed| (end, trimmed.axis))
}

/// 📐️ The `trim-extend-wall` mutations that bring `first` and `second`, pressed at the two points, into one corner.
pub fn cornered(snapshot: &ModelSnapshot, first: (&str, P), second: (&str, P)) -> Result<Vec<ModelMutation>, &'static str> {
    let mutations: Vec<ModelMutation> = [(first, second), (second, first)]
        .into_iter()
        .filter_map(|((wall, at), (other, _))| {
            turned(snapshot, wall, other, at).map(|(end, _)| ModelMutation::TrimExtendWall(semio_s_artifact_bim_model_mut_any_183::standards::v1::subsets::any::schema::mutations::trim_extend_wall::TrimExtendWall { id: wall.to_string(), end, target: other.to_string() }))
        })
        .collect();
    if mutations.is_empty() { Err(NO_CORNER) } else { Ok(mutations) }
}

fn wall_at(ctx: &ToolContext<'_>, pointer: &Pointer) -> Option<String> {
    ctx.pick_element(pointer.at, pointer.tolerance * PICK_PIXELS).filter(|id| ctx.snapshot.walls.contains_key(id))
}

fn path(axis: &Axis) -> Vec<P> {
    let (start, end) = axis_ends(axis);
    match axis {
        Axis::Line { .. } => vec![start, end],
        Axis::Arc { bulge, .. } => flatten(start, end, *bulge, FLATTEN_TOLERANCE),
    }
}

impl Tool for Corner {
    fn busy(&self) -> bool {
        self.held.is_some()
    }

    fn event(&mut self, ctx: &mut ToolContext<'_>, event: &ToolEvent) -> Step {
        match event {
            ToolEvent::Down(pointer) => {
                self.pointer = Some(*pointer);
                let Some(wall) = wall_at(ctx, pointer) else { return Step::default() };
                let Some((first, at)) = self.held.as_ref().filter(|(first, _)| *first != wall) else {
                    self.held = Some((wall, pointer.at));
                    return Step::default();
                };
                match cornered(ctx.snapshot, (first, *at), (&wall, pointer.at)) {
                    Ok(mutations) if mutations.iter().all(|mutation| ctx.accepts(mutation)) => {
                        self.held = None;
                        Step::mutate(mutations)
                    }
                    Ok(_) => Step::refuse(semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::REJECTED),
                    Err(code) => Step::refuse(code),
                }
            }
            ToolEvent::Move(pointer) => {
                self.pointer = Some(*pointer);
                Step::default()
            }
            ToolEvent::Escape | ToolEvent::Lost => {
                self.held = None;
                Step::default()
            }
            ToolEvent::Up(_) | ToolEvent::Double(_) | ToolEvent::Finish => Step::default(),
        }
    }

    fn preview(&self, ctx: &ToolContext<'_>) -> Preview {
        let hover = self.pointer.and_then(|pointer| wall_at(ctx, &pointer).map(|wall| (wall, pointer.at)));
        let Some((first, at)) = &self.held else { return Preview::of(hover.map_or_else(Vec::new, |(wall, _)| outline(ctx, &[wall]))) };
        let mut marks = outline(ctx, std::slice::from_ref(first));
        if let Some((second, there)) = hover.filter(|(second, _)| second != first) {
            for (wall, other, press) in [(first, &second, *at), (&second, first, there)] {
                if let Some((_, axis)) = turned(ctx.snapshot, wall, other, press) {
                    marks.push(Mark::path(&path(&axis), false, Style::Ghost));
                }
            }
        }
        Preview::of(marks)
    }
}
