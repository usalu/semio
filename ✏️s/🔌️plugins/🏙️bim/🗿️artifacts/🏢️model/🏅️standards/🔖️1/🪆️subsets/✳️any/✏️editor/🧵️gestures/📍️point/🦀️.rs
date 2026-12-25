//! 📍️ The point tools: the column (one click, a column of the selected library type standing on the storey), the space (one click inside a room: the click is the seed of a
//! bounded space and the number is the next free one of the storey) and the stair (press the foot, drag the direction and release, or click the foot and click the direction).
//! The stair is straight or turns: the options `stair.shape`, `stair.turn`, `stair.split`, `stair.gap` and `stair.landing` choose the flights; while drawing, the next and previous keys step through the shapes and the mirror key swaps the side of an L turn.

use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::{angle, dist, point2, same, P};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{snap_mark, length_label, GestureKey, Pointer, Step, Tool, ToolContext, ToolEvent, STOREY_MISSING, TYPE_MISSING};
use semio_s_artifact_bim_model_storey_levels::standards::v1::subsets::any::schema::inferences::stair_runs::{run_of, StairRun};
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::{Mark, Preview, Style};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{Column, Space, Stair};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Point2, SpaceBoundary, StairFlight, TopConstraint, Turn};
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;

/// 🖱️ How many pixels a press must travel before it counts as a drag.
const DRAG_PIXELS: f64 = 4.0;
/// 🪜️ The clear width of a drawn stair, its largest riser and its smallest tread, in metres.
pub const STAIR_WIDTH: f64 = 1.0;
pub const STAIR_MAX_RISER: f64 = 0.18;
pub const STAIR_MIN_TREAD: f64 = 0.27;
/// 🪜️ The share of the risers in the first flight of an L turn and the well between the flights of a U turn in metres, until the options choose others.
pub const STAIR_SPLIT: f64 = 0.5;
pub const STAIR_GAP: f64 = 0.1;
/// 🪜️ The flight shapes the stair tool steps through.
pub const STAIR_SHAPES: [&str; 3] = ["straight", "l-turn", "u-turn"];
/// 🚫️ The landing of an L turn is shallower than the stair is wide, so its flights would overlap.
pub const LANDING_SHALLOW: &str = "bim.stair.landing";

fn shallow(stair: &Stair) -> bool {
    matches!(stair.flight, StairFlight::LTurn { .. }) && stair.landing_depth < stair.width - 1e-9
}

/// 📍️ Which point tool this is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Column,
    Space,
    Stair,
}

/// 📍️ The state of one point tool: the snapped pointer and, for a stair, the foot already chosen and whether the press is still down.
pub struct Point {
    kind: Kind,
    hover: Option<semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::snap::SnapHit>,
    foot: Option<P>,
    held: bool,
    shape: Option<&'static str>,
    turn: Option<Turn>,
}

impl Point {
    pub fn new(kind: Kind) -> Self {
        Self { kind, hover: None, foot: None, held: false, shape: None, turn: None }
    }

    fn column(&self, ctx: &mut ToolContext<'_>, at: P) -> Step {
        let Some(storey) = ctx.storey().map(str::to_string) else { return Step::refuse(STOREY_MISSING) };
        let Some(column_type) = ctx.library_type(&ctx.snapshot.column_types) else { return Step::refuse(TYPE_MISSING) };
        let count = ctx.snapshot.columns.values().filter(|column| column.storey == storey).count();
        let name = ctx.name_of(|labels| labels.kind_column, count);
        let id = ctx.mint("column");
        let column = Column { storey, column_type, position: point2(at), rotation: 0.0, tilt: None, base_offset: 0.0, top: TopConstraint::StoreyTop { offset: 0.0 }, phase: semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Phase::New, name };
        Step::write(ctx, ModelMutation::CreateColumn(semio_s_artifact_bim_model_mut_any_159::standards::v1::subsets::any::schema::mutations::create_column::CreateColumn { id, column }))
    }

    fn space(&self, ctx: &mut ToolContext<'_>, at: P) -> Step {
        let Some(storey) = ctx.storey().map(str::to_string) else { return Step::refuse(STOREY_MISSING) };
        let number = next_space_number(ctx, &storey);
        let name = ctx.name_of(|labels| labels.kind_space, number.parse::<usize>().unwrap_or_default().saturating_sub(1));
        let id = ctx.mint("space");
        let space = Space { storey, number, name, boundary: SpaceBoundary::Bounded { seed: point2(at) }, usage: String::new(), phase: semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Phase::New, zone: None, floor_finish: None, wall_finish: None, ceiling_finish: None };
        Step::write(ctx, ModelMutation::CreateSpace(semio_s_artifact_bim_model_mut_any_128::standards::v1::subsets::any::schema::mutations::create_space::CreateSpace { id, space }))
    }

    /// 🪜️ The flight the tool draws: the shape and side chosen by key, else by the options of the window.
    fn flight(&self, ctx: &ToolContext<'_>) -> StairFlight {
        let number = |key: &str, fallback: f64, allows: fn(f64) -> bool| ctx.option(key).and_then(|value| value.parse().ok()).filter(|value: &f64| value.is_finite() && allows(*value)).unwrap_or(fallback);
        match self.shape(ctx) {
            "l-turn" => StairFlight::LTurn { split: number("stair.split", STAIR_SPLIT, |split| split > 0.0 && split < 1.0), turn: self.turn(ctx) },
            "u-turn" => StairFlight::UTurn { gap: number("stair.gap", STAIR_GAP, |gap| gap >= 0.0) },
            _ => StairFlight::Straight,
        }
    }

    fn shape(&self, ctx: &ToolContext<'_>) -> &'static str {
        self.shape.unwrap_or_else(|| STAIR_SHAPES.into_iter().find(|shape| ctx.option("stair.shape") == Some(shape)).unwrap_or(STAIR_SHAPES[0]))
    }

    fn turn(&self, ctx: &ToolContext<'_>) -> Turn {
        self.turn.unwrap_or_else(|| if ctx.option("stair.turn") == Some("right") { Turn::Right } else { Turn::Left })
    }

    fn drawn_stair(&self, ctx: &ToolContext<'_>, storey: String, foot: P, end: P, name: String) -> Stair {
        let landing_depth = ctx.option("stair.landing").and_then(|value| value.parse().ok()).filter(|depth: &f64| depth.is_finite() && *depth > 0.0).unwrap_or(STAIR_WIDTH);
        Stair { storey, start: point2(foot), direction: angle(foot, end), width: STAIR_WIDTH, flight: self.flight(ctx), top: TopConstraint::StoreyTop { offset: 0.0 }, max_riser: STAIR_MAX_RISER, min_tread: STAIR_MIN_TREAD, stringer: semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::STANDARD_STRINGER, nosing: 0.0, tread_thickness: semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::STANDARD_TREAD_THICKNESS, riser: semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::STANDARD_RISER, landing_depth, phase: semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Phase::New, name }
    }

    /// 👻️ The flights, risers and landings the stair from `foot` towards `end` will have.
    fn stair_ghost(&self, ctx: &ToolContext<'_>, foot: P, end: P) -> Vec<Mark> {
        let storey = ctx.storey().and_then(|storey| Some((storey.to_string(), ctx.inference.storey_levels.get(storey)?)));
        let Some((storey, level)) = storey else { return vec![Mark::path(&[foot, end], false, Style::Ghost)] };
        let stair = self.drawn_stair(ctx, storey, foot, end, String::new());
        let mut marks = run_marks(&run_of(&stair, level, None));
        if shallow(&stair) {
            marks.iter_mut().for_each(|mark| mark.style = Style::Warning);
        }
        if marks.is_empty() { vec![Mark::path(&[foot, end], false, Style::Ghost)] } else { marks }
    }

    fn stair(&mut self, ctx: &mut ToolContext<'_>, foot: P, end: P) -> Step {
        let Some(storey) = ctx.storey().map(str::to_string) else { return Step::refuse(STOREY_MISSING) };
        let count = ctx.snapshot.stairs.values().filter(|stair| stair.storey == storey).count();
        let name = ctx.name_of(|labels| labels.kind_stair, count);
        let id = ctx.mint("stair");
        let stair = self.drawn_stair(ctx, storey, foot, end, name);
        if shallow(&stair) {
            return Step::refuse(LANDING_SHALLOW);
        }
        let step = Step::write(ctx, ModelMutation::CreateStair(semio_s_artifact_bim_model_mut_any_131::standards::v1::subsets::any::schema::mutations::create_stair::CreateStair { id, stair }));
        if step.refused.is_none() {
            self.foot = None;
            self.held = false;
        }
        step
    }

    fn down(&mut self, ctx: &mut ToolContext<'_>, pointer: &Pointer) -> Step {
        let hit = ctx.snapped(pointer, self.foot, &[], &[]);
        let at = hit.point;
        self.hover = Some(hit);
        match (self.kind, self.foot) {
            (Kind::Column, _) => self.column(ctx, at),
            (Kind::Space, _) => self.space(ctx, at),
            (Kind::Stair, Some(foot)) if !self.held => {
                if same(foot, at) { Step::default() } else { self.stair(ctx, foot, at) }
            }
            (Kind::Stair, _) => {
                self.foot = Some(at);
                self.held = true;
                Step::default()
            }
        }
    }
}

/// ▭️ The rectangle of `length` by `width` metres that starts at `start` and runs towards `direction`.
fn rectangle(start: Point2, direction: f64, length: f64, width: f64) -> [P; 4] {
    let (sin, cos) = direction.sin_cos();
    [(0.0, -0.5), (1.0, -0.5), (1.0, 0.5), (0.0, 0.5)].map(|(u, w)| [start.x + u * length * cos - w * width * sin, start.y + u * length * sin + w * width * cos])
}

/// 🪜️ The plan marks of a stair run: every flight with its risers, then every landing.
pub fn run_marks(run: &StairRun) -> Vec<Mark> {
    let mut marks = Vec::new();
    for flight in &run.flights {
        marks.push(Mark::path(&rectangle(flight.start, flight.direction, flight.length, run.width), true, Style::Ghost));
        for riser in 1..flight.treads {
            let [_, near, far, _] = rectangle(flight.start, flight.direction, f64::from(riser) * flight.tread, run.width);
            marks.push(Mark::path(&[near, far], false, Style::Guide));
        }
    }
    for landing in &run.landings {
        let start = Point2 { x: landing.centre.x - landing.depth / 2.0 * landing.direction.cos(), y: landing.centre.y - landing.depth / 2.0 * landing.direction.sin() };
        marks.push(Mark::path(&rectangle(start, landing.direction, landing.depth, landing.width), true, Style::Ghost));
    }
    marks
}

/// 🔢️ The next free number of a storey's spaces: one above the highest numeric one, starting at 1.
pub fn next_space_number(ctx: &ToolContext<'_>, storey: &str) -> String {
    let highest = ctx.snapshot.spaces.values().filter(|space| space.storey == storey).filter_map(|space| space.number.trim().parse::<u64>().ok()).max();
    highest.map_or(1, |highest| highest + 1).to_string()
}

impl Tool for Point {
    fn anchor(&self) -> Option<P> {
        self.foot
    }

    fn key(&mut self, ctx: &mut ToolContext<'_>, key: GestureKey) -> Option<Step> {
        if self.kind != Kind::Stair {
            return None;
        }
        let at = STAIR_SHAPES.iter().position(|shape| *shape == self.shape(ctx)).unwrap_or(0);
        match key {
            GestureKey::Next => self.shape = Some(STAIR_SHAPES[(at + 1) % STAIR_SHAPES.len()]),
            GestureKey::Previous => self.shape = Some(STAIR_SHAPES[(at + STAIR_SHAPES.len() - 1) % STAIR_SHAPES.len()]),
            GestureKey::Mirror => self.turn = Some(if self.turn(ctx) == Turn::Left { Turn::Right } else { Turn::Left }),
            _ => return None,
        }
        Some(Step::default())
    }

    fn event(&mut self, ctx: &mut ToolContext<'_>, event: &ToolEvent) -> Step {
        match event {
            ToolEvent::Move(pointer) => {
                self.hover = Some(ctx.snapped(pointer, self.foot, &[], &[]));
                Step::default()
            }
            ToolEvent::Down(pointer) => self.down(ctx, pointer),
            ToolEvent::Up(pointer) => {
                if self.kind != Kind::Stair || !self.held {
                    return Step::default();
                }
                self.held = false;
                let hit = ctx.snapped(pointer, self.foot, &[], &[]);
                let at = hit.point;
                self.hover = Some(hit);
                match self.foot {
                    Some(foot) if dist(foot, at) > DRAG_PIXELS * pointer.tolerance => self.stair(ctx, foot, at),
                    _ => Step::default(),
                }
            }
            ToolEvent::Double(_) | ToolEvent::Finish => Step::default(),
            ToolEvent::Escape | ToolEvent::Lost => {
                self.foot = None;
                self.held = false;
                Step::default()
            }
        }
    }

    fn preview(&self, ctx: &ToolContext<'_>) -> Preview {
        let mut marks = Vec::new();
        let hover = self.hover.as_ref().map(|hit| hit.point);
        if let (Some(foot), Some(at)) = (self.foot, hover) {
            if self.kind == Kind::Stair && !same(foot, at) {
                marks.extend(self.stair_ghost(ctx, foot, at));
            }
            marks.push(Mark::path(&[foot, at], false, Style::Guide));
            marks.push(length_label(foot, at));
        }
        marks.extend(self.hover.as_ref().map(snap_mark));
        Preview::of(marks)
    }
}


