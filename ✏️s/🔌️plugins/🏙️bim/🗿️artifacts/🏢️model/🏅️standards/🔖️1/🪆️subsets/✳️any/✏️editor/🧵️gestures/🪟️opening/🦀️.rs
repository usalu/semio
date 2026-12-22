//! 🪟️ The opening tools: window, door and void. The pointer hovers a wall (or curtain wall) of the storey; the opening stands centred on the pointer's foot on the host axis, kept
//! inside the host, with the facing taken from the side of the wall the pointer is on. The ghost is the opening's cut across the wall; it turns to a warning when the model would
//! refuse the placement (it leaves the host or overlaps a neighbour). One click writes the opening. The same host search places an existing opening that is dragged along or onto
//! another wall. While placing, the distances from both ends of the host to the opening are dimensioned: a typed number places the opening that far from the focused end, Tab moves to
//! the other end, and Space turns the hand and the side of the leaf.

use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::{axis_bounds, axis_length, axis_point_at, axis_tangent_at, project, P};
use semio_framework_geometry::spatial_grid::{QueryCost, SpatialGrid};
use semio_framework_geometry::Rect;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{GestureKey, Pointer, Step, Tool, ToolContext, ToolEvent, REJECTED, TYPE_MISSING};
use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::opening_frames::{plan_strokes, PlanShape};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{DoorLeaves, Swing};
use semio_framework_geometry::{Point, Vec2};
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::{Mark, Preview, Style};
use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::{offsets_of, thickness_of};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Axis, OpeningKind};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{ModelSnapshot, Opening};
use semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::placement::{occupants, placement_issue_among};
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;

/// 🪟️ The size of a void opening, in metres.
pub const VOID_WIDTH: f64 = 1.0;
pub const VOID_HEIGHT: f64 = 2.1;
/// 📏️ The thickness a curtain wall counts as when looking for a host, in metres.
const CURTAIN_DEPTH: f64 = 0.1;
/// 📏️ How far beyond the face a dimension line of an opening stands, in metres.
const DIMENSION_GAP: f64 = 0.25;

/// 🪟️ Which opening this tool places.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Window,
    Door,
    Void,
}

/// 🧱️ A host under the pointer: its id, the axis arc length of the pointer's foot, the side of the host the pointer is on (positive left of travel), its length and thickness.
#[derive(Clone, Debug, PartialEq)]
pub struct HostHit {
    pub host: String,
    pub offset: f64,
    pub side: f64,
    pub length: f64,
    pub thickness: f64,
    pub axis: Axis,
}

/// 🔎️ The wall or curtain wall of `storey` closest to `at`, within half its thickness plus `reach` metres (the earlier of equals); scans every wall of the storey, the oracle of [`HostIndex`].
pub fn nearest_host(snapshot: &ModelSnapshot, storey: &str, at: P, reach: f64) -> Option<HostHit> {
    nearest_host_where(snapshot, storey, at, reach, &|_| true)
}

/// 👁️ [`nearest_host`] among the hosts `keep` admits.
fn nearest_host_where(snapshot: &ModelSnapshot, storey: &str, at: P, reach: f64, keep: &dyn Fn(&str) -> bool) -> Option<HostHit> {
    let walls = snapshot.walls.iter().filter(|(_, wall)| wall.storey == storey).map(|(id, wall)| (id, &wall.axis, thickness_of(snapshot, wall)));
    let curtains = snapshot.curtain_walls.iter().filter(|(_, wall)| wall.storey == storey).map(|(id, wall)| (id, &wall.axis, CURTAIN_DEPTH));
    walls
        .chain(curtains)
        .filter(|(id, ..)| keep(id))
        .filter_map(|(id, axis, thickness)| {
            let found = project(axis, at);
            (found.distance <= thickness / 2.0 + reach).then(|| (found.distance, HostHit { host: id.clone(), offset: found.offset, side: found.side, length: axis_length(axis), thickness, axis: axis.clone() }))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, hit)| hit)
}

/// 🔎️ The walls and curtain walls of one storey in a spatial grid, built once per model: [`nearest`](Self::nearest) answers what [`nearest_host`] answers from the few hosts near the pointer.
pub struct HostIndex {
    rows: Vec<(String, Axis, f64, bool)>,
    grid: SpatialGrid,
    widest: f64,
}

impl HostIndex {
    pub fn of(snapshot: &ModelSnapshot, storey: &str) -> Self {
        let walls = snapshot.walls.iter().filter(|(_, wall)| wall.storey == storey).map(|(id, wall)| (id.clone(), wall.axis.clone(), thickness_of(snapshot, wall), false));
        let curtains = snapshot.curtain_walls.iter().filter(|(_, wall)| wall.storey == storey).map(|(id, wall)| (id.clone(), wall.axis.clone(), CURTAIN_DEPTH, true));
        let rows: Vec<(String, Axis, f64, bool)> = walls.chain(curtains).collect();
        let widest = rows.iter().fold(0.0_f64, |widest, row| widest.max(row.2));
        let grid = SpatialGrid::build(rows.iter().map(|row| { let [x0, y0, x1, y1] = axis_bounds(&row.1); Rect::new(x0, y0, x1, y1) }).collect(), None);
        Self { rows, grid, widest }
    }

    /// 🔎️ The host nearest to `at` within its half thickness plus `reach`; `walls_only` leaves the curtain walls out.
    pub fn nearest(&self, at: P, reach: f64, walls_only: bool) -> (Option<HostHit>, QueryCost) {
        let slack = self.widest / 2.0 + reach;
        let mut best: Option<(f64, u32, semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::OnAxis)> = None;
        let cost = self.grid.query(Rect::new(at[0] - slack, at[1] - slack, at[0] + slack, at[1] + slack), |index| {
            let (_, axis, thickness, curtain) = &self.rows[index as usize];
            if walls_only && *curtain {
                return;
            }
            let found = project(axis, at);
            if found.distance <= thickness / 2.0 + reach && best.as_ref().is_none_or(|(held, ordinal, _)| found.distance.total_cmp(held).then(index.cmp(ordinal)).is_lt()) {
                best = Some((found.distance, index, found));
            }
        });
        let hit = best.map(|(_, index, found)| {
            let (id, axis, thickness, _) = &self.rows[index as usize];
            HostHit { host: id.clone(), offset: found.offset, side: found.side, length: axis_length(axis), thickness: *thickness, axis: axis.clone() }
        });
        (hit, cost)
    }
}

/// 🔎️ [`nearest_host`] for the context's storey: through the [`HostIndex`] of the model once the context knows its identity, else by scanning.
pub fn nearest_host_of(ctx: &ToolContext<'_>, at: P, reach: f64) -> Option<HostHit> {
    let storey = ctx.storey()?;
    if !ctx.hidden.is_empty() || !ctx.isolated.is_empty() {
        let shown = ctx.shown();
        return nearest_host_where(ctx.snapshot, storey, at, reach, &|id| shown.element(id));
    }
    if ctx.identity.is_none() {
        return nearest_host(ctx.snapshot, storey, at, reach);
    }
    ctx.memo("host-index", storey, || HostIndex::of(ctx.snapshot, storey)).nearest(at, reach, false).0
}

/// 📐️ The centre offset along a host that keeps an opening of `width` inside it, nearest to `wanted`; none when the host is too short.
pub fn fitted_offset(length: f64, width: f64, wanted: f64) -> Option<f64> {
    (length >= width).then(|| wanted.clamp(width / 2.0, length - width / 2.0))
}

/// 🔷️ The cut of an opening across its host as a closed outline: `width` along the axis, a little deeper than the host.
pub fn cut_outline(host: &HostHit, offset: f64, width: f64) -> Vec<P> {
    let centre = axis_point_at(&host.axis, offset);
    let tangent = axis_tangent_at(&host.axis, offset);
    let normal = [-tangent[1], tangent[0]];
    let (half_width, half_depth) = (width / 2.0, host.thickness / 2.0 + 0.03);
    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(along, across)| [centre[0] + tangent[0] * half_width * along + normal[0] * half_depth * across, centre[1] + tangent[1] * half_width * along + normal[1] * half_depth * across]).to_vec()
}

/// 🔎️ The wall or curtain wall `id` as the host of an opening centred `offset` metres along it.
pub fn host_of(snapshot: &ModelSnapshot, id: &str, offset: f64) -> Option<HostHit> {
    let (axis, thickness) = snapshot.walls.get(id).map(|wall| (&wall.axis, thickness_of(snapshot, wall))).or_else(|| snapshot.curtain_walls.get(id).map(|wall| (&wall.axis, CURTAIN_DEPTH)))?;
    Some(HostHit { host: id.to_string(), offset, side: 0.0, length: axis_length(axis), thickness, axis: axis.clone() })
}

/// 🕳️ The step that creates `opening` under a fresh id.
pub fn create_step(ctx: &mut ToolContext<'_>, opening: Opening) -> Step {
    let id = ctx.mint("opening");
    Step::write(ctx, ModelMutation::CreateOpening(semio_s_artifact_bim_model_mut_any_175::standards::v1::subsets::any::schema::mutations::create_opening::CreateOpening { id, opening }))
}

/// 📐️ The centre offset that leaves `distance` metres between an opening of `width` and the start of a host of `length`, or its end when `far`.
pub fn offset_at_distance(length: f64, width: f64, distance: f64, far: bool) -> f64 {
    if far { length - distance - width / 2.0 } else { distance + width / 2.0 }
}

/// 📏️ The two dimensions of an opening on its host: from the start of the host to its near jamb and from its far jamb to the end, beside the host, the focused one in brackets.
pub fn dimension_marks(host: &HostHit, offset: f64, width: f64, focus: Option<bool>) -> Vec<Mark> {
    let beside = |along: f64| {
        let (at, tangent) = (axis_point_at(&host.axis, along), axis_tangent_at(&host.axis, along));
        let gap = host.thickness / 2.0 + DIMENSION_GAP;
        [at[0] - tangent[1] * gap, at[1] + tangent[0] * gap]
    };
    [(false, 0.0, offset - width / 2.0), (true, offset + width / 2.0, host.length)]
        .into_iter()
        .filter(|(_, from, to)| to - from > 1e-6)
        .flat_map(|(far, from, to)| {
            let line: Vec<P> = (0..=8).map(|step| beside(from + (to - from) * f64::from(step) / 8.0)).collect();
            let text = format!("{:.2} m", to - from);
            let text = if focus == Some(far) { format!("[{text}]") } else { text };
            [Mark::path(&line, false, Style::Guide), Mark::label(beside((from + to) / 2.0), text)]
        })
        .collect()
}

/// 🚪️ The leaf and swing a placed door or window shows in the plan, from the same strokes the plan linework draws.
fn symbol_marks(snapshot: &ModelSnapshot, host: &HostHit, width: f64, opening: &Opening) -> Vec<Mark> {
    let door = match &opening.kind {
        OpeningKind::Door { door_type } => snapshot.door_types.get(door_type),
        _ => None,
    };
    let hand = door.map(|door| match (door.swing, opening.flip_hand) {
        (Swing::Left, false) | (Swing::Right, true) => Swing::Left,
        (Swing::Right, false) | (Swing::Left, true) => Swing::Right,
    });
    let (at, tangent) = (axis_point_at(&host.axis, opening.offset), axis_tangent_at(&host.axis, opening.offset));
    let facing = if opening.flip_facing { -1.0 } else { 1.0 };
    let (left, right) = snapshot.walls.get(&opening.host).map_or((host.thickness / 2.0, host.thickness / 2.0), |wall| {
        let offsets = offsets_of(snapshot, wall);
        (offsets.left, offsets.right)
    });
    let x = Vec2::new(tangent[0] * facing, tangent[1] * facing);
    let y = Vec2::new(-tangent[1] * facing, tangent[0] * facing);
    plan_strokes(&opening.kind, door.map_or(DoorLeaves::Single, |door| door.leaves), hand, Point::new(at[0], at[1]), x, y, width, if opening.flip_facing { right } else { left })
        .into_iter()
        .map(|stroke| match stroke.shape {
            PlanShape::Line { from, to } => Mark::path(&[[from.x, from.y], [to.x, to.y]], false, Style::Ghost),
            PlanShape::Arc { centre, radius, start_angle, sweep } => Mark::path(&(0..=16).map(|step| {
                let angle = start_angle + sweep * f64::from(step) / 16.0;
                [centre.x + radius * angle.cos(), centre.y + radius * angle.sin()]
            }).collect::<Vec<P>>(), false, Style::Ghost),
        })
        .collect()
}

/// 🪟️ A candidate placement of the tool's opening: the host, the fitted offset, the facing, the opening that would be written and whether it fits the host clear of its neighbours (the rule `create-opening` applies; the model's full acceptance is asked once, on the click).
struct Candidate {
    host: HostHit,
    offset: f64,
    width: f64,
    opening: Option<Opening>,
    valid: bool,
}

/// 🪟️ The state of one opening tool: the candidate under the pointer.
pub struct Placing {
    kind: Kind,
    hover: Option<Candidate>,
    far: bool,
    touched: bool,
    flip: u8,
}

impl Placing {
    pub fn new(kind: Kind) -> Self {
        Self { kind, hover: None, far: false, touched: false, flip: 0 }
    }

    fn opening_kind(&self, ctx: &ToolContext<'_>) -> Option<(OpeningKind, f64)> {
        match self.kind {
            Kind::Window => ctx.library_type(&ctx.snapshot.window_types).and_then(|id| ctx.snapshot.window_types.get(&id).map(|row| (OpeningKind::Window { window_type: id.clone() }, row.width))),
            Kind::Door => ctx.library_type(&ctx.snapshot.door_types).and_then(|id| ctx.snapshot.door_types.get(&id).map(|row| (OpeningKind::Door { door_type: id.clone() }, row.width))),
            Kind::Void => Some((OpeningKind::Void { width: VOID_WIDTH, height: VOID_HEIGHT }, VOID_WIDTH)),
        }
    }

    fn candidate(&self, ctx: &ToolContext<'_>, pointer: &Pointer) -> Option<Candidate> {
        let host = nearest_host_of(ctx, pointer.at, pointer.tolerance * semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::PICK_PIXELS)?;
        let Some((kind, width)) = self.opening_kind(ctx) else { return Some(Candidate { offset: host.offset, host, width: 0.0, opening: None, valid: false }) };
        let Some(offset) = fitted_offset(host.length, width, host.offset) else { return Some(Candidate { offset: host.offset, host, width, opening: None, valid: false }) };
        let name = ctx.name_of(|labels| labels.kind_opening, ctx.snapshot.openings.len());
        let opening = Opening { host: host.host.clone(), kind, offset, sill_override: None, width: None, height: None, flip_hand: self.flip & 1 != 0, flip_facing: (host.side < 0.0) != (self.flip & 2 != 0), reveal_depth: None, reveal_material: None, name };
        let occupants = ctx.memo("occupants", &host.host, || occupants(ctx.snapshot, None, &host.host));
        let valid = placement_issue_among(&occupants, host.length, offset, width).is_none();
        Some(Candidate { host, offset, width, opening: Some(opening), valid })
    }
}

impl Tool for Placing {
    fn event(&mut self, ctx: &mut ToolContext<'_>, event: &ToolEvent) -> Step {
        match event {
            ToolEvent::Move(pointer) => {
                self.hover = self.candidate(ctx, pointer);
                Step::default()
            }
            ToolEvent::Down(pointer) => {
                if self.opening_kind(ctx).is_none() {
                    return Step::refuse(TYPE_MISSING);
                }
                self.hover = self.candidate(ctx, pointer);
                match self.hover.as_ref() {
                    None => Step::default(),
                    Some(Candidate { valid: true, opening: Some(opening), .. }) => {
                        let opening = opening.clone();
                        create_step(ctx, opening)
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
        let Some(candidate) = self.hover.as_ref().filter(|candidate| candidate.width > 0.0) else { return Preview::default() };
        let style = if candidate.valid { Style::Ghost } else { Style::Warning };
        let mut marks = vec![Mark::path(&cut_outline(&candidate.host, candidate.offset, candidate.width), true, style)];
        marks.extend(candidate.opening.iter().flat_map(|opening| symbol_marks(ctx.snapshot, &candidate.host, candidate.width, opening)));
        marks.extend(dimension_marks(&candidate.host, candidate.offset, candidate.width, self.touched.then_some(self.far)));
        Preview::of(marks)
    }

    fn key(&mut self, _ctx: &mut ToolContext<'_>, key: GestureKey) -> Option<Step> {
        match key {
            GestureKey::Next | GestureKey::Previous => {
                self.far = self.touched && !self.far;
                self.touched = true;
            }
            GestureKey::Mirror => {
                self.flip = (self.flip + 1) % 4;
                if let Some(Candidate { host, opening: Some(opening), .. }) = self.hover.as_mut() {
                    opening.flip_hand = self.flip & 1 != 0;
                    opening.flip_facing = (host.side < 0.0) != (self.flip & 2 != 0);
                }
            }
            _ => return None,
        }
        Some(Step::default())
    }

    fn line(&mut self, ctx: &mut ToolContext<'_>, line: &str) -> Option<Step> {
        let distance = crate::editor::bim::gestures::typed::number(line)?;
        let candidate = self.hover.as_ref()?;
        let Some(mut opening) = candidate.opening.clone() else { return Some(Step::refuse(REJECTED)) };
        opening.offset = offset_at_distance(candidate.host.length, candidate.width, distance, self.far);
        let occupants = occupants(ctx.snapshot, None, &opening.host);
        if placement_issue_among(&occupants, candidate.host.length, opening.offset, candidate.width).is_some() {
            return Some(Step::refuse(REJECTED));
        }
        Some(create_step(ctx, opening))
    }
}


