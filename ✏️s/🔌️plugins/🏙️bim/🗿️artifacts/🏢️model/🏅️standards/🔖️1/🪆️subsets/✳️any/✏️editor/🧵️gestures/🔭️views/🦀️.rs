//! 🔭️ The section and elevation tools of the plan: two clicks draw the line the view stands on, the depth follows the pointer on the side it looks to and a third click (or Enter) creates the view. The mirror key turns the
//! viewing direction. Escape and Backspace take the last step back. The view is one ordinary `create-view`; it is selected, and the gesture owner opens it in a section window.

use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::{dist, point2, P};
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::{Mark, Preview, Style};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{GestureKey, Pointer, Step, Tool, ToolContext, ToolEvent, STOREY_MISSING};
use semio_s_artifact_bim_model_entities::editor::bim::entities::views::unique_name;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{ViewKind, ViewPlane};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::View;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;

/// 📏️ The shortest view line and the least depth, in metres.
pub const MIN_LENGTH: f64 = 0.1;

/// 🔭️ The plane and depth of a view drawn from `start` to `end` with the pointer at `pointer`: it looks to the side the pointer is on (the other side when `flipped`), as far as the pointer is from the line.
/// The plane looks to the left of its own start to end, so looking right of the drawn line swaps its ends.
pub fn placed(start: P, end: P, pointer: P, flipped: bool) -> (ViewPlane, f64) {
    let length = dist(start, end).max(f64::EPSILON);
    let across = ((end[0] - start[0]) * (pointer[1] - start[1]) - (end[1] - start[1]) * (pointer[0] - start[0])) / length;
    let (from, to) = if (across >= 0.0) != flipped { (start, end) } else { (end, start) };
    (ViewPlane { start: point2(from), end: point2(to) }, across.abs().max(MIN_LENGTH))
}

/// 🔭️ The state of a view tool: the kind it makes, the two ends of the line and the point the depth reaches to.
pub struct ViewLine {
    kind: ViewKind,
    start: Option<P>,
    end: Option<P>,
    pointer: Option<P>,
    flipped: bool,
}

impl ViewLine {
    pub fn new(kind: ViewKind) -> Self {
        Self { kind, start: None, end: None, pointer: None, flipped: false }
    }

    fn reset(&mut self) {
        *self = Self::new(self.kind);
    }

    fn back(&mut self) {
        if self.end.take().is_none() {
            self.start = None;
        }
    }

    fn down(&mut self, ctx: &mut ToolContext<'_>, pointer: &Pointer) -> Step {
        let at = ctx.snapped(pointer, self.start.filter(|_| self.end.is_none()), &[], &[]).point;
        match (self.start, self.end) {
            (None, _) => self.start = Some(at),
            (Some(start), None) => self.end = Some(at).filter(|end| dist(start, *end) >= MIN_LENGTH),
            (Some(_), Some(_)) => {
                self.pointer = Some(at);
                return self.create(ctx);
            }
        }
        self.pointer = Some(at);
        Step::default()
    }

    fn create(&mut self, ctx: &mut ToolContext<'_>) -> Step {
        let (Some(start), Some(end), Some(pointer)) = (self.start, self.end, self.pointer) else { return Step::default() };
        let Some(building) = ctx.building().map(str::to_string) else { return Step::refuse(STOREY_MISSING) };
        let (plane, depth) = placed(start, end, pointer, self.flipped);
        let count = ctx.snapshot.views.values().filter(|view| view.building == building && view.kind == self.kind).count();
        let section = self.kind == ViewKind::Section;
        let base = if section { ctx.name_of(|labels| labels.name_section, count) } else { ctx.name_of(|labels| labels.name_elevation, count) };
        let name = unique_name(ctx.snapshot, &building, &base);
        let id = ctx.mint("view");
        let view = View { depth, ..View::through(&building, &name, self.kind, plane) };
        let step = Step::write(ctx, ModelMutation::CreateView(semio_s_artifact_bim_model_mut_any_137::standards::v1::subsets::any::schema::mutations::create_view::CreateView { id: id.clone(), view }));
        if step.refused.is_some() {
            return step;
        }
        self.reset();
        step.then(Step::select(vec![("view".to_string(), id)], "replace"))
    }
}

impl Tool for ViewLine {
    fn event(&mut self, ctx: &mut ToolContext<'_>, event: &ToolEvent) -> Step {
        match event {
            ToolEvent::Move(pointer) => {
                self.pointer = Some(ctx.snapped(pointer, self.start.filter(|_| self.end.is_none()), &[], &[]).point);
                Step::default()
            }
            ToolEvent::Down(pointer) => self.down(ctx, pointer),
            ToolEvent::Finish => self.create(ctx),
            ToolEvent::Escape => {
                self.back();
                Step::default()
            }
            ToolEvent::Lost => {
                self.reset();
                Step::default()
            }
            ToolEvent::Up(_) | ToolEvent::Double(_) => Step::default(),
        }
    }

    fn preview(&self, _ctx: &ToolContext<'_>) -> Preview {
        let Some(start) = self.start else { return Preview::default() };
        let Some(pointer) = self.pointer else { return Preview::of(vec![Mark::dot(start, Style::Handle)]) };
        let Some(end) = self.end else { return Preview::of(vec![Mark::path(&[start, pointer], false, Style::Ghost), Mark::dot(start, Style::Handle)]) };
        let (plane, depth) = placed(start, end, pointer, self.flipped);
        let (from, to) = ([plane.start.x, plane.start.y], [plane.end.x, plane.end.y]);
        let length = dist(from, to).max(f64::EPSILON);
        let look = [-(to[1] - from[1]) / length, (to[0] - from[0]) / length];
        let far = |p: P, reach: f64| [p[0] + look[0] * reach, p[1] + look[1] * reach];
        let arrow = |p: P| Mark::path(&[p, far(p, depth.min(0.7))], false, Style::Ghost);
        let middle = [(from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0];
        Preview::of(vec![
            Mark::path(&[from, to], false, Style::Ghost),
            arrow(from),
            arrow(to),
            Mark::path(&[from, far(from, depth), far(to, depth), to], false, Style::Guide),
            Mark::label(far(middle, depth), format!("{depth:.2} m")),
        ])
    }

    fn anchor(&self) -> Option<P> {
        self.start.filter(|_| self.end.is_none())
    }

    fn busy(&self) -> bool {
        self.start.is_some()
    }

    fn stage(&self) -> u8 {
        u8::from(self.start.is_some()) + u8::from(self.end.is_some())
    }

    fn key(&mut self, _ctx: &mut ToolContext<'_>, key: GestureKey) -> Option<Step> {
        match key {
            GestureKey::Mirror if self.start.is_some() => self.flipped = !self.flipped,
            GestureKey::Back if self.start.is_some() => self.back(),
            _ => return None,
        }
        Some(Step::default())
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
