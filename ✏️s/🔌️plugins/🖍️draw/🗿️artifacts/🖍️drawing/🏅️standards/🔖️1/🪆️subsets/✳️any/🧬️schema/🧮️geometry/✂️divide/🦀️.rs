//! ✂️ Pathfinder divide, trim, merge and crop as a resumable plan, one Boolean per turn so progress shows and work can stop; twin of `🟦️.ts`.
use crate::face_picking::Rings;

pub const FACE_CAPACITY: usize = 256;
const AREA_TOLERANCE: f64 = 1e-9;

/// 🎛️ Which pathfinder runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum Mode {
    Divide,
    Trim,
    Merge,
    Crop,
}

/// 🧮️ The Boolean operations the plan asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Intersect,
    Subtract,
    Unite,
}

/// 📮️ One Boolean the caller must answer with even-odd rings.
#[derive(Clone, Copy, Debug)]
pub struct Request<'a> {
    pub operation: Operation,
    pub first: &'a Rings,
    pub second: &'a Rings,
}

/// 🧩️ A result region with the shapes it comes from, bottom first; the last one styles it.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::RetireOwned)]
pub struct Face {
    pub region: Rings,
    pub members: Vec<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
enum Step {
    Clip,
    Shared,
    Outside,
    Rest,
    Trim,
    Unite,
    Done,
    Full,
}

/// 🗺️ The resumable plan over shapes given bottom first.
#[derive(Clone, Debug, semio_framework_value::RetireOwned)]
pub struct Plan {
    mode: Mode,
    shapes: Vec<Rings>,
    cutter: Rings,
    keys: Vec<Option<String>>,
    capacity: usize,
    step: Step,
    index: usize,
    at: usize,
    faces: Vec<Face>,
    next: Vec<Face>,
    rest: Rings,
}

fn area(ring: &[[f64; 2]]) -> f64 {
    (0..ring.len()).map(|at| { let (a, b) = (ring[at], ring[(at + 1) % ring.len()]); a[0] * b[1] - b[0] * a[1] }).sum::<f64>() / 2.0
}

fn finite(mut rings: Rings) -> Rings {
    for ring in &mut rings { ring.retain(|point| point.iter().all(|value| value.is_finite())); }
    rings
}

fn blank(rings: &Rings) -> bool {
    !rings.iter().any(|ring| area(ring).abs() > AREA_TOLERANCE)
}

fn bounds(rings: &Rings) -> [f64; 4] {
    rings.iter().flatten().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |all, point| [all[0].min(point[0]), all[1].min(point[1]), all[2].max(point[0]), all[3].max(point[1])])
}

fn trivial(operation: Operation, first: &Rings, second: &Rings) -> Option<Rings> {
    let (none, other) = (blank(first), blank(second));
    let (a, b) = (bounds(first), bounds(second));
    if !(none || other || a[2] < b[0] || b[2] < a[0] || a[3] < b[1] || b[3] < a[1]) { return None; }
    Some(match operation {
        Operation::Intersect => Vec::new(),
        Operation::Subtract => if none { Vec::new() } else { first.clone() },
        Operation::Unite => if none { second.clone() } else if other { first.clone() } else { first.iter().chain(second).cloned().collect() },
    })
}

impl Plan {
    /// 🚀️ Starts a plan; `keys` name each shape's paint for merge, `None` or a missing entry never unites.
    pub fn new(mode: Mode, mut shapes: Vec<Rings>, keys: Vec<Option<String>>, capacity: usize) -> Self {
        shapes = shapes.into_iter().map(finite).collect();
        let cutter = if mode == Mode::Crop { shapes.pop().unwrap_or_default() } else { Vec::new() };
        let mut plan = Self { mode, shapes, cutter, keys, capacity, step: Step::Done, index: 0, at: 0, faces: Vec::new(), next: Vec::new(), rest: Vec::new() };
        plan.begin(match mode { Mode::Divide => Step::Shared, Mode::Crop => Step::Clip, Mode::Trim | Mode::Merge => Step::Trim });
        plan.settle();
        plan
    }

    /// 📮️ The Boolean needed next, `None` once finished; repeats until `accept`.
    pub fn request(&mut self) -> Option<Request<'_>> {
        loop {
            let Some(answer) = self.operands().and_then(|request| trivial(request.operation, request.first, request.second)) else { break };
            self.apply(answer);
        }
        self.operands()
    }

    /// 📬️ Takes the answer to the pending request.
    pub fn accept(&mut self, region: Rings) {
        if self.operands().is_some() { self.apply(finite(region)); }
    }

    /// 📊️ Finished and total work units; the total is fixed per plan.
    pub fn progress(&self) -> (usize, usize) {
        let count = self.shapes.len();
        let total = if matches!(self.mode, Mode::Merge | Mode::Crop) { count * 2 } else { count };
        let done = match self.step {
            Step::Done | Step::Full => total,
            Step::Unite => (count * 2).saturating_sub(1 + self.at.min(count)),
            Step::Trim if self.mode == Mode::Crop => count + self.index,
            _ => self.index,
        };
        (done, total)
    }

    /// 🏁️ The result once no request is left; `None` while running or above the capacity.
    pub fn faces(&self) -> Option<&[Face]> {
        (self.step == Step::Done).then_some(self.faces.as_slice())
    }

    /// 🚧️ Whether the plan stopped because it would exceed its face capacity.
    pub fn full(&self) -> bool {
        self.step == Step::Full
    }

    fn partner(&self) -> Option<usize> {
        let key = |face: &Face| face.members.last().and_then(|&member| self.keys.get(member)).and_then(|key| key.as_deref());
        let own = key(self.faces.get(self.at)?)?;
        self.faces[..self.at].iter().rposition(|face| key(face) == Some(own))
    }

    fn operands(&self) -> Option<Request<'_>> {
        let request = |operation, first, second| Some(Request { operation, first, second });
        match self.step {
            Step::Clip => request(Operation::Intersect, &self.shapes[self.index], &self.cutter),
            Step::Shared => request(Operation::Intersect, &self.faces[self.at].region, &self.shapes[self.index]),
            Step::Outside => request(Operation::Subtract, &self.faces[self.at].region, &self.shapes[self.index]),
            Step::Rest => request(Operation::Subtract, &self.rest, &self.faces[self.at].region),
            Step::Trim => request(Operation::Subtract, &self.rest, &self.shapes[self.at]),
            Step::Unite => request(Operation::Unite, &self.faces[self.at].region, &self.faces[self.partner()?].region),
            Step::Done | Step::Full => None,
        }
    }

    fn apply(&mut self, answer: Rings) {
        match self.step {
            Step::Clip => {
                self.shapes[self.index] = answer;
                self.index += 1;
            }
            Step::Shared => {
                if blank(&answer) {
                    let face = std::mem::take(&mut self.faces[self.at]);
                    self.next.push(face);
                    self.at += 1;
                } else {
                    let mut members = self.faces[self.at].members.clone();
                    members.push(self.index);
                    self.next.push(Face { region: answer, members });
                    self.step = Step::Outside;
                }
            }
            Step::Outside => {
                if !blank(&answer) { self.next.push(Face { region: answer, members: self.faces[self.at].members.clone() }); }
                self.step = Step::Rest;
            }
            Step::Rest => {
                self.rest = answer;
                self.at += 1;
                self.step = Step::Shared;
            }
            Step::Trim => {
                self.rest = answer;
                self.at += 1;
            }
            Step::Unite => {
                let Some(partner) = self.partner() else { return };
                let lower = self.faces.remove(partner);
                self.at -= 1;
                let face = &mut self.faces[self.at];
                face.region = answer;
                face.members.splice(0..0, lower.members);
            }
            Step::Done | Step::Full => return,
        }
        self.settle();
    }

    fn begin(&mut self, step: Step) {
        self.step = step;
        self.index = 0;
        self.at = usize::from(step == Step::Trim);
        self.rest = self.shapes.first().cloned().unwrap_or_default();
    }

    fn keep(&mut self, list_len: usize) {
        if list_len > self.capacity {
            self.step = Step::Full;
            self.faces.clear();
            self.next.clear();
        }
    }

    fn settle(&mut self) {
        loop {
            match self.step {
                Step::Clip if self.index == self.shapes.len() => self.begin(Step::Trim),
                Step::Shared if self.index == self.shapes.len() => self.step = Step::Done,
                Step::Shared if self.at == self.faces.len() => {
                    let rest = std::mem::take(&mut self.rest);
                    if !blank(&rest) { self.next.push(Face { region: rest, members: vec![self.index] }); }
                    self.faces = std::mem::take(&mut self.next);
                    self.index += 1;
                    self.at = 0;
                    self.rest = self.shapes.get(self.index).cloned().unwrap_or_default();
                    self.keep(self.faces.len());
                }
                Step::Trim if self.index == self.shapes.len() => {
                    self.faces = std::mem::take(&mut self.next);
                    self.step = if self.mode == Mode::Merge { Step::Unite } else { Step::Done };
                    self.at = self.faces.len().saturating_sub(1);
                }
                Step::Trim if self.at == self.shapes.len() || blank(&self.rest) => {
                    let rest = std::mem::take(&mut self.rest);
                    if !blank(&rest) { self.next.push(Face { region: rest, members: vec![self.index] }); }
                    self.index += 1;
                    self.at = self.index + 1;
                    self.rest = self.shapes.get(self.index).cloned().unwrap_or_default();
                    self.keep(self.next.len());
                }
                Step::Unite if self.at == 0 => self.step = Step::Done,
                Step::Unite if self.partner().is_none() => self.at -= 1,
                _ => return,
            }
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
