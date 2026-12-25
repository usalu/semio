//! 🧷️ The wall sweep tool. The pointer hovers a wall of the storey; the sweep runs along the face of the wall the pointer is on (the left face looking along the axis when the pointer is left of it, else the right one), standing on the
//! wall base. Its profile is the section of the selected beam or column type of the library, else a baseboard; its material is the selected material, else the first of the project. The ghost is the band the sweep covers along the face; it turns to
//! a warning when the model would refuse it. One click writes the sweep.

use super::opening::HostIndex;
use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::{axis_length, axis_point_at, axis_tangent_at, project, P};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{Pointer, Step, Tool, ToolContext, ToolEvent, PICK_PIXELS, REJECTED, TYPE_MISSING};
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::{Mark, Preview, Style};
use semio_s_artifact_bim_model_entities::editor::bim::entities::wall_sweeps::baseboard;
use semio_s_artifact_bim_model_mut_any_186::standards::v1::subsets::any::schema::mutations::create_wall_sweep::CreateWallSweep;
use semio_s_artifact_bim_model_curtain_walls::standards::v1::subsets::any::schema::inferences::element_solids::wall_sweeps::extents_of;
use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::thickness_of;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{ModelSnapshot, Wall, WallSweep};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Profile, WallSide};

/// 📏️ The metres between two samples of the ghost along an arc wall.
const STEP: f64 = 0.25;
/// 🔢️ The most samples the ghost takes along a wall.
const MAX_STEPS: usize = 64;

/// 🔎️ The wall of `storey` closest to `at`, within half its thickness plus `reach` metres, with the side of the pointer (positive left of travel).
pub fn nearest_wall<'a>(snapshot: &'a ModelSnapshot, storey: &str, at: P, reach: f64) -> Option<(&'a String, &'a Wall, f64)> {
    nearest_wall_where(snapshot, storey, at, reach, &|_| true)
}

/// 👁️ [`nearest_wall`] among the walls `keep` admits.
fn nearest_wall_where<'a>(snapshot: &'a ModelSnapshot, storey: &str, at: P, reach: f64, keep: &dyn Fn(&str) -> bool) -> Option<(&'a String, &'a Wall, f64)> {
    snapshot
        .walls
        .iter()
        .filter(|(id, wall)| wall.storey == storey && keep(id))
        .filter_map(|(id, wall)| {
            let found = project(&wall.axis, at);
            (found.distance <= thickness_of(snapshot, wall) / 2.0 + reach).then_some((found.distance, id, wall, found.side))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, id, wall, side)| (id, wall, side))
}

/// 🔎️ [`nearest_wall`] for the context's storey: through the [`HostIndex`] of the model once the context knows its identity, else by scanning.
pub fn nearest_wall_of<'a>(ctx: &ToolContext<'a>, at: P, reach: f64) -> Option<(&'a String, &'a Wall, f64)> {
    let storey = ctx.storey()?;
    if !ctx.hidden.is_empty() || !ctx.isolated.is_empty() {
        let shown = ctx.shown();
        return nearest_wall_where(ctx.snapshot, storey, at, reach, &|id| shown.element(id));
    }
    if ctx.identity.is_none() {
        return nearest_wall(ctx.snapshot, storey, at, reach);
    }
    let hit = ctx.memo("host-index", storey, || HostIndex::of(ctx.snapshot, storey)).nearest(at, reach, true).0?;
    ctx.snapshot.walls.get_key_value(&hit.host).map(|(id, wall)| (id, wall, hit.side))
}

/// ▭️ The profile of a new sweep: the section of the selected beam or column type, else a baseboard.
fn profile_of(ctx: &ToolContext<'_>) -> Profile {
    ctx.library
        .iter()
        .find_map(|id| ctx.snapshot.beam_types.get(id).map(|row| row.profile.clone()).or_else(|| ctx.snapshot.column_types.get(id).map(|row| row.profile.clone())))
        .unwrap_or_else(baseboard)
}

/// 📐️ The samples of the line `offset` metres left of the axis of `wall` (negative: right of it).
fn face_line(wall: &Wall, offset: f64) -> Vec<P> {
    let length = axis_length(&wall.axis);
    let steps = ((length / STEP).ceil() as usize).clamp(1, MAX_STEPS);
    (0..=steps)
        .map(|k| {
            let s = length * k as f64 / steps as f64;
            let (point, tangent) = (axis_point_at(&wall.axis, s), axis_tangent_at(&wall.axis, s));
            [point[0] - tangent[1] * offset, point[1] + tangent[0] * offset]
        })
        .collect()
}

/// 🧷️ A candidate sweep under the pointer: the record that would be written, the distance of its face from the axis and whether the model accepts it.
struct Candidate {
    sweep: WallSweep,
    face: f64,
    valid: bool,
}

/// 🧷️ The state of the sweep tool: the candidate under the pointer.
#[derive(Default)]
pub struct Sweeping {
    hover: Option<Candidate>,
}

impl Sweeping {
    fn candidate(&self, ctx: &ToolContext<'_>, pointer: &Pointer) -> Option<Candidate> {
        let (host, wall, side) = nearest_wall_of(ctx, pointer.at, pointer.tolerance * PICK_PIXELS)?;
        let side = if side < 0.0 { WallSide::Right } else { WallSide::Left };
        let material = ctx.library_type(&ctx.snapshot.materials);
        let sweep = WallSweep { host: host.clone(), side, profile: profile_of(ctx), height: 0.0, inset: 0.0, material: material.clone().unwrap_or_default(), name: ctx.name_of(|labels| labels.kind_wall_sweep, ctx.snapshot.wall_sweeps.len()) };
        let layout = ctx.inference.wall_layout.get(host);
        let half = thickness_of(ctx.snapshot, wall) / 2.0;
        let face = match side {
            WallSide::Left => layout.map_or(half, |layout| layout.offset_left),
            WallSide::Right => -layout.map_or(half, |layout| layout.offset_right),
        };
        let valid = material.is_some() && ctx.accepts(&ModelMutation::CreateWallSweep(CreateWallSweep { id: "probe".into(), wall_sweep: sweep.clone() }));
        Some(Candidate { sweep, face, valid })
    }
}

impl Tool for Sweeping {
    fn event(&mut self, ctx: &mut ToolContext<'_>, event: &ToolEvent) -> Step {
        match event {
            ToolEvent::Move(pointer) => {
                self.hover = self.candidate(ctx, pointer);
                Step::default()
            }
            ToolEvent::Down(pointer) => {
                if ctx.library_type(&ctx.snapshot.materials).is_none() {
                    return Step::refuse(TYPE_MISSING);
                }
                self.hover = self.candidate(ctx, pointer);
                match self.hover.as_ref() {
                    None => Step::default(),
                    Some(Candidate { valid: true, sweep, .. }) => {
                        let wall_sweep = sweep.clone();
                        let id = ctx.mint("sweep");
                        Step::write(ctx, ModelMutation::CreateWallSweep(CreateWallSweep { id, wall_sweep }))
                    }
                    Some(_) => Step::refuse(REJECTED),
                }
            }
            ToolEvent::Escape | ToolEvent::Lost => {
                self.hover = None;
                Step::default()
            }
            ToolEvent::Up(_) | ToolEvent::Double(_) | ToolEvent::Finish => Step::default(),
        }
    }

    fn preview(&self, ctx: &ToolContext<'_>) -> Preview {
        let Some(candidate) = self.hover.as_ref() else { return Preview::default() };
        let Some(wall) = ctx.snapshot.walls.get(&candidate.sweep.host) else { return Preview::default() };
        let style = if candidate.valid { Style::Ghost } else { Style::Warning };
        let outward = if candidate.face < 0.0 { -1.0 } else { 1.0 };
        let profiles = semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::inferences::families::FamilyProfiles::of(ctx.inference.families.iter().map(|(id, family)| (id.as_str(), family)));
        let shown = (extents_of(&profiles.resolve_sweep(&candidate.sweep)).0 - candidate.sweep.inset).max(0.0) * outward;
        let mut ring = face_line(wall, candidate.face);
        ring.extend(face_line(wall, candidate.face + shown).into_iter().rev());
        Preview::of(vec![Mark::path(&ring, true, style)])
    }
}


