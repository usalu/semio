//! 🧮️ The edits whose result the kernel has to compute: booleans, split, trim, fillet and chamfer. Each one is a job of small
//! units. The commit runs it to its end, the live preview a slice at a time, so what is previewed is what gets built.
//! @see [`super::perform`]

use super::construct::bodies;
use super::curves;
use super::edge_blends::{self, Blended};
use super::results::{derived_results, shape_bounds, CreatedObject, Replacement};
use super::scene::{add, dot, operand_kind, rotate, sub, CommitScene, OperandKind, Point};
use super::solid_tools::{self, Staged, Step as ToolStep};
use super::solids::{crosses, cutting_planes, half_space};
use super::{target_id, CommitOutcome, CommitRefusal, RefusalReason};
use semio_framework_3d_brep_engine::{Brep, BrepKernel, BrepOperation, BrepOperationAdmission, BrepOperationJob, BrepOperationStep, GeometryHandle};
use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_interaction_spec::EdgeBlendShape;
use semio_s_artifact_cad_cad_model::geometry::CadObjectName;
use std::cell::OnceCell;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::Arc;

/// 🧮️ How many kernel units one step of an edit runs; each takes microseconds.
const KERNEL_UNITS: usize = 24;
/// 🛑️ The number of steps after which an edit is given up, so that no input keeps one running forever.
const STEP_LIMIT: usize = 4_000_000;
/// 〰️ How many segments of a result are drawn at most.
const DRAWN_SEGMENTS: usize = 4_096;

/// 🔀️ Which of the three solid booleans an edit runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Boolean {
    Union,
    Intersection,
    Difference,
}

/// 📨️ One edit with its operands, as the parameters of its commit action name them.
#[derive(Clone, Debug, PartialEq)]
pub enum EditRequest {
    Boolean { kind: Boolean, sets: [Vec<String>; 2] },
    Cut { targets: Vec<String>, cutters: Vec<String>, trim: bool },
    Blend { edges: Vec<String>, size: Option<f64>, shape: EdgeBlendShape },
    /// 🧰️ A modelling tool whose commit the kernel builds in one call, previewed as that call.
    Tool { action: String, params: HashMap<String, DslValue> },
}

/// 🧰️ The commit actions previewed by running them.
const PREVIEWED_TOOLS: &[&str] = &["solid.shell", "solid.offset", "solid.draft", "solid.revolve", "solid.pipe", "solid.cone", "solid.torus", "solid.pyramid", "solid.prism", "solid.tube", "surface.planar", "surface.trim", "curve.offset", "curve.helix"];

/// 🎯️ The parameters that name the operands of a tool; every other one only sizes or places it.
const TOOL_OPERANDS: &[&str] = &["faces", "targets", "curves", "path", "cutters"];

impl EditRequest {
    /// 📖️ The edit `action` names, none for an action whose result is computed at once.
    pub fn read(action: &str, params: &HashMap<String, DslValue>) -> Option<Self> {
        let ids = |key: &str| params.get(key).and_then(DslValue::as_array).unwrap_or_default().iter().filter_map(target_id).collect::<Vec<_>>();
        let size = |key: &str| params.get(key).and_then(DslValue::as_f64);
        Some(match action {
            "solid.union" => Self::Boolean { kind: Boolean::Union, sets: [ids("targets"), Vec::new()] },
            "solid.intersection" => Self::Boolean { kind: Boolean::Intersection, sets: [ids("first"), ids("second")] },
            "solid.difference" => Self::Boolean { kind: Boolean::Difference, sets: [ids("base"), ids("cutters")] },
            "edit.split" => Self::Cut { targets: ids("targets"), cutters: ids("cutters"), trim: false },
            "edit.trim" => Self::Cut { targets: ids("targets"), cutters: ids("cutters"), trim: true },
            "edit.fillet" => Self::Blend { edges: ids("edges"), size: size("radius"), shape: EdgeBlendShape::Fillet },
            "edit.chamfer" => Self::Blend { edges: ids("edges"), size: size("distance"), shape: EdgeBlendShape::Chamfer },
            _ if PREVIEWED_TOOLS.contains(&action) => Self::Tool { action: action.into(), params: params.clone() },
            _ => return None,
        })
    }
}

impl EditRequest {
    /// 🎚️ Whether `other` is the same edit but for its size.
    pub fn same_operands(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Blend { edges, shape, .. }, Self::Blend { edges: others, shape: same, .. }) => edges == others && shape == same,
            (Self::Tool { action, params }, Self::Tool { action: same, params: others }) => action == same && TOOL_OPERANDS.iter().all(|key| params.get(*key) == others.get(*key)),
            _ => self == other,
        }
    }
}

/// 🌍️ The scene an edit reads its operands from, built only when a step asks for it.
pub enum SceneSource<'a> {
    Held(&'a CommitScene),
    Built { build: &'a dyn Fn() -> Arc<CommitScene>, cell: OnceCell<Arc<CommitScene>> },
}

impl<'a> SceneSource<'a> {
    pub fn lazy(build: &'a dyn Fn() -> Arc<CommitScene>) -> Self {
        Self::Built { build, cell: OnceCell::new() }
    }

    pub fn get(&self) -> &CommitScene {
        match self {
            Self::Held(scene) => scene,
            Self::Built { build, cell } => cell.get_or_init(build),
        }
    }
}

/// 🏁️ A finished edit: what it does to the document, its measures and its edges as drawn segments.
#[derive(Clone, Debug, PartialEq)]
pub struct Edit {
    pub replacement: Replacement,
    pub figures: Vec<(&'static str, f64)>,
    pub lines: Vec<[Point; 2]>,
}

impl Edit {
    /// 🏷️ The same edit with its new names counted from `name`, since the document may have grown while it was shown.
    pub fn named(mut self, name: &CadObjectName) -> Self {
        let CadObjectName::Interaction { interaction_id: tool, ordinal: first, .. } = name else { return self };
        for created in &mut self.replacement.created {
            if let CadObjectName::Interaction { interaction_id, ordinal, .. } = &mut created.object.label {
                if interaction_id == tool {
                    *ordinal += first.saturating_sub(1);
                }
            }
        }
        self
    }
}

/// ✂️ A piece being cut in two: by the kernel's plane split, or against the two half spaces of its plane.
struct Splitting {
    piece: GeometryHandle,
    plane: usize,
    exact: bool,
    below: Option<GeometryHandle>,
    halves: Vec<GeometryHandle>,
}

/// 🎯️ The target being cut: its pieces with the next plane each one meets, and the finished ones.
struct Target {
    id: String,
    reference: Option<Point>,
    certified: bool,
    pieces: VecDeque<(GeometryHandle, usize)>,
    kept: Vec<GeometryHandle>,
    cut: bool,
    splitting: Option<Splitting>,
}

enum Work {
    Start,
    Boolean { kind: Boolean, sets: [Vec<String>; 2], loaded: [Vec<GeometryHandle>; 2], taken: [usize; 2], volumes: [f64; 2] },
    Cut { planes: Vec<(Point, Point)>, trim: bool, queue: VecDeque<String>, target: Option<Target> },
    Blend(Box<Blended>),
    Tool(Box<Staged>),
    Done,
}

/// 📊️ Measured progress of loading operands or running a kernel operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EditProgress {
    LoadingSolids { done: usize, total: usize },
    Kernel { done: usize, total: usize },
}

/// 🧮️ One edit under way, with the kernel its shapes live in.
pub struct EditJob {
    request: EditRequest,
    typology: String,
    name: CadObjectName,
    kernel: Brep,
    running: Option<BrepOperationJob>,
    work: Work,
    created: Vec<CreatedObject>,
    consumed: Vec<String>,
    figures: Vec<(&'static str, f64)>,
    steps: usize,
}

fn distinct(ids: impl IntoIterator<Item = String>) -> Vec<String> {
    ids.into_iter().fold(Vec::new(), |mut out, id| {
        if !out.contains(&id) {
            out.push(id);
        }
        out
    })
}

fn figure(figures: &mut Vec<(&'static str, f64)>, name: &'static str, value: f64) {
    match figures.iter_mut().find(|(held, _)| *held == name) {
        Some((_, held)) => *held += value,
        None => figures.push((name, value)),
    }
}

impl EditJob {
    pub fn new(request: EditRequest, typology: &str, name: &CadObjectName) -> Self {
        Self { request, typology: typology.into(), name: name.clone(), kernel: Brep::new(), running: None, work: Work::Start, created: Vec::new(), consumed: Vec::new(), figures: Vec::new(), steps: 0 }
    }

    /// 📈️ Finished and planned units of the phase under way.
    pub(super) fn progress(&self) -> Option<EditProgress> {
        if let Some(job) = &self.running {
            let progress = job.progress();
            return Some(EditProgress::Kernel { done: progress.done, total: progress.total });
        }
        let Work::Boolean { sets, loaded, taken, .. } = &self.work else { return None };
        let done = taken.iter().sum();
        let total = sets.iter().map(Vec::len).sum();
        (loaded.iter().map(Vec::len).sum::<usize>() == done).then_some(EditProgress::LoadingSolids { done, total })
    }

    /// ♾️ Runs every remaining step.
    pub fn finish(mut self, scene: &CommitScene, next_id: &impl Fn(&str) -> String) -> Result<Edit, CommitRefusal> {
        let source = SceneSource::Held(scene);
        loop {
            if let Some(edit) = self.step(&source, next_id)? {
                return Ok(edit);
            }
        }
    }

    /// 👣️ One small step; the finished edit once nothing is left.
    pub fn step(&mut self, scene: &SceneSource<'_>, next_id: &impl Fn(&str) -> String) -> Result<Option<Edit>, CommitRefusal> {
        self.steps += 1;
        if self.steps > STEP_LIMIT {
            return Err(RefusalReason::Kernel.of("step limit"));
        }
        if let Some(job) = self.running.as_mut() {
            let stepped = self.kernel.step_operation_job_sync(job, KERNEL_UNITS);
            if matches!(stepped, Ok(BrepOperationStep::Working(_))) {
                return Ok(None);
            }
            self.running = None;
            let answer = match stepped {
                Ok(BrepOperationStep::Ready(handles)) => Ok(handles),
                Ok(_) => Err(RefusalReason::Kernel.of("cancelled")),
                Err(error) => Err(CommitRefusal::from(error)),
            };
            return self.receive(answer, next_id).map(|()| None);
        }
        match std::mem::replace(&mut self.work, Work::Done) {
            Work::Start => self.start(scene.get(), next_id)?,
            Work::Boolean { kind, sets, loaded, taken, volumes } => self.combine(scene, kind, sets, loaded, taken, volumes, next_id)?,
            Work::Cut { planes, trim, queue, target } => self.cut(scene, planes, trim, queue, target, next_id)?,
            Work::Blend(blended) => self.work = Work::Blend(blended),
            Work::Tool(staged) => self.work = Work::Tool(staged),
            Work::Done => return self.edit().map(Some),
        }
        Ok(None)
    }

    fn run(&mut self, operation: BrepOperation) -> Result<Option<Vec<GeometryHandle>>, CommitRefusal> {
        match self.kernel.operation_job_sync(operation)? {
            BrepOperationAdmission::Answered(handles) => Ok(Some(handles)),
            BrepOperationAdmission::Job(job) => {
                self.running = Some(job);
                Ok(None)
            }
        }
    }

    fn start(&mut self, scene: &CommitScene, next_id: &impl Fn(&str) -> String) -> Result<(), CommitRefusal> {
        match self.request.clone() {
            EditRequest::Boolean { kind, sets } => {
                let mut sets = sets.map(|ids| scene.operand_objects(ids));
                let [first, second] = &mut sets;
                second.retain(|id| !first.contains(id));
                if kind == Boolean::Union && first.len() < 2 {
                    return Err(RefusalReason::UnionNeedsTwo.into());
                }
                if kind != Boolean::Union && sets.iter().any(Vec::is_empty) {
                    return Err(RefusalReason::SelectSolidOperand.into());
                }
                self.work = Work::Boolean { kind, sets, loaded: Default::default(), taken: [0; 2], volumes: [0.0; 2] };
            }
            EditRequest::Cut { targets, cutters, trim } => {
                let targets = scene.operand_objects(targets);
                let planes = cutting_planes(scene, &cutters)?;
                let length = |ids: &[String]| scene.runs(ids).iter().map(|(_, run)| super::wires::run_length(run)).sum::<f64>();
                let on_curves = if trim { curves::trim_wires(scene, &targets, &planes, &self.name, next_id)? } else { curves::split_wires(scene, &targets, &planes, &self.name, next_id)? };
                if let Some((consumed, created)) = on_curves {
                    let before = length(&consumed);
                    let after = length_of(&created);
                    figure(&mut self.figures, "length", after);
                    if trim {
                        figure(&mut self.figures, "removedLength", before - after);
                    }
                    self.consumed.extend(consumed);
                    self.created.extend(created);
                }
                let queue: VecDeque<String> = targets.into_iter().filter(|id| scene.object(id).is_some_and(|object| operand_kind(object) != OperandKind::Curve)).collect();
                if queue.is_empty() && self.consumed.is_empty() {
                    return Err(RefusalReason::SelectToCut.into());
                }
                self.work = Work::Cut { planes, trim, queue, target: None };
            }
            EditRequest::Tool { action, params } => {
                let context = HashMap::new();
                let request = super::Request { scene, context: &context, params: &params, typology: &self.typology, name: &self.name, next_id };
                if solid_tools::STAGED.contains(&action.as_str()) {
                    let step = solid_tools::begin(&mut self.kernel, &action, &request)?;
                    return self.advance(step, next_id);
                }
                match super::perform(&mut self.kernel, &action, &request) {
                    Some(CommitOutcome::Replace(replacement)) => (self.created, self.consumed) = (replacement.created, replacement.consumed),
                    Some(CommitOutcome::Curves(created)) => self.created = created,
                    Some(CommitOutcome::Rejected(refusal)) => return Err(refusal),
                    _ => return Err(RefusalReason::NothingToCommit.into()),
                }
            }
            EditRequest::Blend { edges, size, shape } => {
                if edge_blends::blends_solid(scene, &edges) {
                    let (blended, operation) = edge_blends::begin(&mut self.kernel, scene, &edges, size, shape)?;
                    self.work = Work::Blend(Box::new(blended));
                    if let Some(handles) = self.run(operation)? {
                        self.receive(Ok(handles), next_id)?;
                    }
                    return Ok(());
                }
                let [first, second] = edges.as_slice() else {
                    return Err(if edges.is_empty() { RefusalReason::NoEdges } else { RefusalReason::PickSolidEdges }.into());
                };
                let replacement = curves::corner_wire(scene, (std::slice::from_ref(first), std::slice::from_ref(second)), size, &self.name, next_id, shape == EdgeBlendShape::Fillet)?;
                figure(&mut self.figures, "length", length_of(&replacement.created));
                self.created = replacement.created;
                self.consumed = replacement.consumed;
            }
        }
        Ok(())
    }

    /// 🪜️ Starts the operation a staged tool names next, or takes what it built.
    fn advance(&mut self, step: ToolStep, next_id: &impl Fn(&str) -> String) -> Result<(), CommitRefusal> {
        match step {
            ToolStep::Done(replacement) => {
                (self.created, self.consumed) = (replacement.created, replacement.consumed);
                self.work = Work::Done;
                Ok(())
            }
            ToolStep::Run(operation, staged) => {
                self.work = Work::Tool(Box::new(staged));
                match self.run(operation)? {
                    Some(handles) => self.receive(Ok(handles), next_id),
                    None => Ok(()),
                }
            }
        }
    }

    /// 🔀️ Loads the operands one at a time, folds each set into one shape pair by pair, then runs the boolean between the sets.
    #[allow(clippy::too_many_arguments)]
    fn combine(&mut self, scene: &SceneSource<'_>, kind: Boolean, sets: [Vec<String>; 2], mut loaded: [Vec<GeometryHandle>; 2], mut taken: [usize; 2], mut volumes: [f64; 2], next_id: &impl Fn(&str) -> String) -> Result<(), CommitRefusal> {
        let mut operation = None;
        if let Some(set) = (0..2).find(|set| taken[*set] < sets[*set].len()) {
            let id = &sets[set][taken[set]];
            let solid = scene.get().solid_operands(&mut self.kernel, std::slice::from_ref(id))?.pop().ok_or_else(|| RefusalReason::NoKernelSolid.of(id))?;
            volumes[set] += self.kernel.volume(&solid)?;
            loaded[set].push(solid);
            taken[set] += 1;
        } else if let Some(set) = (0..2).find(|set| loaded[*set].len() > 1) {
            operation = Some(BrepOperation::Fuse { a: loaded[set][0].clone(), b: loaded[set][1].clone() });
        } else if kind == Boolean::Union {
            let united = loaded[0].clone();
            return self.combined(kind, &sets, volumes, united, next_id);
        } else {
            let (first, second) = (loaded[0][0].clone(), loaded[1][0].clone());
            operation = Some(if kind == Boolean::Difference { BrepOperation::CompoundCut { target: first, tools: vec![second] } } else { BrepOperation::Intersect { a: first, b: second } });
        }
        self.work = Work::Boolean { kind, sets, loaded, taken, volumes };
        match operation {
            Some(operation) => match self.run(operation)? {
                Some(handles) => self.receive(Ok(handles), next_id),
                None => Ok(()),
            },
            None => Ok(()),
        }
    }

    fn combined(&mut self, kind: Boolean, sets: &[Vec<String>; 2], volumes: [f64; 2], result: Vec<GeometryHandle>, next_id: &impl Fn(&str) -> String) -> Result<(), CommitRefusal> {
        let volume = result.first().map_or(Ok(0.0), |solid| self.kernel.volume(solid))?;
        if volume <= 0.0 {
            return Err(RefusalReason::EmptyShape.into());
        }
        figure(&mut self.figures, "volume", volume);
        match kind {
            Boolean::Union => figure(&mut self.figures, "overlapVolume", (volumes[0] - volume).max(0.0)),
            Boolean::Difference => figure(&mut self.figures, "removedVolume", volumes[0] - volume),
            Boolean::Intersection => {}
        }
        self.created = derived_results(&mut self.kernel, &result, &self.typology, &self.name, next_id)?;
        self.consumed = distinct(sets.iter().flatten().cloned());
        self.work = Work::Done;
        Ok(())
    }

    fn cut(&mut self, scene: &SceneSource<'_>, planes: Vec<(Point, Point)>, trim: bool, mut queue: VecDeque<String>, target: Option<Target>, next_id: &impl Fn(&str) -> String) -> Result<(), CommitRefusal> {
        let Some(mut target) = target else {
            let Some(id) = queue.pop_front() else { return Ok(()) };
            let target = self.load_target(scene.get(), id, &planes, trim)?;
            self.work = Work::Cut { planes, trim, queue, target: Some(target) };
            return Ok(());
        };
        let Some((piece, plane)) = target.pieces.pop_front() else {
            self.close_target(target, trim, next_id)?;
            self.work = Work::Cut { planes, trim, queue, target: None };
            return Ok(());
        };
        let mut answered = None;
        match planes.get(plane) {
            None => target.kept.push(piece),
            Some((origin, normal)) if !crosses(shape_bounds(&self.kernel, &piece)?, *origin, *normal) => target.pieces.push_front((piece, plane + 1)),
            Some((origin, normal)) => {
                let exact = if target.certified { self.run(BrepOperation::Split { solid: piece.clone(), plane_origin: *origin, plane_normal: *normal }).ok() } else { None };
                let mut splitting = Splitting { piece, plane, exact: exact.is_some(), below: None, halves: Vec::new() };
                answered = match exact {
                    Some(answer) => answer,
                    None => self.against_half_spaces(&mut splitting, *origin, *normal)?,
                };
                target.splitting = Some(splitting);
            }
        }
        self.work = Work::Cut { planes, trim, queue, target: Some(target) };
        match answered {
            Some(handles) => self.receive(Ok(handles), next_id),
            None => Ok(()),
        }
    }

    fn load_target(&mut self, scene: &CommitScene, id: String, planes: &[(Point, Point)], trim: bool) -> Result<Target, CommitRefusal> {
        let object = scene.object(&id).ok_or(RefusalReason::TargetVanished)?;
        let solids = scene.solids(&mut self.kernel, &id);
        if solids.is_empty() {
            return Err(RefusalReason::NoKernelSolid.of(&id));
        }
        for solid in &solids {
            let volume = self.kernel.volume(solid).unwrap_or(0.0);
            figure(&mut self.figures, if trim { "removedVolume" } else { "volume" }, volume);
        }
        let clear = planes.iter().all(|(origin, normal)| dot(sub(object.origin, *origin), *normal).abs() > 1e-7);
        let reference = trim.then(|| if clear { object.origin } else { scene.center(&id).unwrap_or(object.origin) });
        let certified = matches!(object.typology.as_str(), "spatial.shape.primitive.box" | "spatial.shape.solid.cylinder" | "spatial.shape.solid.cone");
        Ok(Target { id, reference, certified, pieces: solids.into_iter().map(|solid| (solid, 0)).collect(), kept: Vec::new(), cut: false, splitting: None })
    }

    fn against_half_spaces(&mut self, splitting: &mut Splitting, origin: Point, normal: Point) -> Result<Option<Vec<GeometryHandle>>, CommitRefusal> {
        let bounds = shape_bounds(&self.kernel, &splitting.piece)?;
        let above = half_space(&mut self.kernel, bounds, origin, normal, 1.0)?;
        splitting.below = Some(half_space(&mut self.kernel, bounds, origin, normal, -1.0)?);
        splitting.exact = false;
        self.run(BrepOperation::Intersect { a: splitting.piece.clone(), b: above })
    }

    fn close_target(&mut self, target: Target, trim: bool, next_id: &impl Fn(&str) -> String) -> Result<(), CommitRefusal> {
        if !target.cut {
            return Err(RefusalReason::CuttersMiss.into());
        }
        if trim {
            for piece in &target.kept {
                let volume = self.kernel.volume(piece).unwrap_or(0.0);
                figure(&mut self.figures, "volume", volume);
                figure(&mut self.figures, "removedVolume", -volume);
            }
        }
        self.created.extend(derived_results(&mut self.kernel, &target.kept, &self.typology, &self.name, next_id)?);
        self.consumed.push(target.id);
        Ok(())
    }

    /// 📥️ Takes what the kernel answered to the operation the current work was waiting for.
    fn receive(&mut self, answer: Result<Vec<GeometryHandle>, CommitRefusal>, next_id: &impl Fn(&str) -> String) -> Result<(), CommitRefusal> {
        match std::mem::replace(&mut self.work, Work::Done) {
            Work::Boolean { kind, sets, mut loaded, taken, volumes } => {
                let mut answer = answer?;
                match (0..2).find(|set| loaded[*set].len() > 1) {
                    Some(set) => {
                        loaded[set].splice(..2, answer.drain(..).take(1));
                        self.work = Work::Boolean { kind, sets, loaded, taken, volumes };
                        Ok(())
                    }
                    None => self.combined(kind, &sets, volumes, answer, next_id),
                }
            }
            Work::Cut { planes, trim, queue, target: Some(mut target) } => {
                let mut splitting = target.splitting.take().ok_or(RefusalReason::LostSolid)?;
                let (origin, normal) = planes[splitting.plane];
                let next = match answer {
                    Err(_) if splitting.exact => self.against_half_spaces(&mut splitting, origin, normal)?,
                    Err(refusal) => return Err(refusal),
                    Ok(handles) => {
                        splitting.halves.extend(handles);
                        match splitting.below.take() {
                            Some(below) => self.run(BrepOperation::Intersect { a: splitting.piece.clone(), b: below })?,
                            None => None,
                        }
                    }
                };
                let waiting = self.running.is_some();
                if !waiting && splitting.halves.len() >= 2 {
                    target.cut = true;
                    for half in splitting.halves.drain(..).rev() {
                        let side = dot(sub(self.kernel.center_of_mass(&half)?, origin), normal);
                        if !target.reference.is_some_and(|reference| dot(sub(reference, origin), normal) * side > 0.0) {
                            target.pieces.push_front((half, splitting.plane + 1));
                        }
                    }
                } else {
                    target.splitting = Some(splitting);
                }
                self.work = Work::Cut { planes, trim, queue, target: Some(target) };
                match next {
                    Some(handles) => self.receive(Ok(handles), next_id),
                    None => Ok(()),
                }
            }
            Work::Tool(staged) => {
                let shape = answer?.into_iter().next().ok_or(RefusalReason::EmptyShape)?;
                let step = solid_tools::proceed(&mut self.kernel, *staged, shape, &self.name, next_id)?;
                self.advance(step, next_id)
            }
            Work::Blend(blended) => {
                let solid = answer?.pop().ok_or(RefusalReason::LostSolid)?;
                let volume = self.kernel.volume(&solid)?;
                figure(&mut self.figures, "volume", volume);
                figure(&mut self.figures, "volumeChange", volume - blended.volume);
                self.consumed = vec![blended.owner.id.clone()];
                self.created = edge_blends::settle(&mut self.kernel, &blended, &solid, next_id)?;
                Ok(())
            }
            work => {
                self.work = work;
                answer.map(|_| ())
            }
        }
    }

    fn edit(&mut self) -> Result<Edit, CommitRefusal> {
        let created = std::mem::take(&mut self.created);
        let parts = created.iter().map(|created| created.geometry.as_ref().filter(|geometry| !geometry.solids.is_empty()).map_or(1, bodies)).sum::<usize>();
        let mut figures = std::mem::take(&mut self.figures);
        figures.push(("parts", parts as f64));
        let lines = preview_segments(created.iter().map(drawn), DRAWN_SEGMENTS);
        Ok(Edit { replacement: Replacement::new(created, std::mem::take(&mut self.consumed)), figures, lines })
    }
}

/// 📏️ The total length of created curves.
fn length_of(created: &[CreatedObject]) -> f64 {
    let ids: Vec<String> = created.iter().map(|created| created.object.id.clone()).collect();
    CommitScene::default().with_created(created).runs(&ids).iter().map(|(_, run)| super::wires::run_length(run)).sum()
}

/// 〰️ The edges of a created object in the edit's scene frame, placed as needed.
fn drawn(created: &CreatedObject) -> impl Iterator<Item = [Point; 2]> {
    let edge_positions = created.geometry.as_ref().and_then(|geometry| semio_s_artifact_cad_cad_model::geometry::mesh_from_owned_brep(geometry).ok()).map_or_else(Vec::new, |mesh| mesh.edge_positions);
    let origin = created.object.origin;
    let orientation = created.object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let place = move |at: &[f32]| add(origin, rotate(orientation, std::array::from_fn(|axis| f64::from(at[axis]))));
    (0..edge_positions.len() / 6).map(move |segment| {
        let pair = &edge_positions[segment * 6..][..6];
        [place(&pair[..3]), place(&pair[3..])]
    })
}

/// ⚖️ Takes one segment from each object before a second competes, then returns the chosen outline in its original drawing order.
fn preview_segments(objects: impl IntoIterator<Item = impl IntoIterator<Item = [Point; 2]>>, limit: usize) -> Vec<[Point; 2]> {
    if limit == 0 {
        return Vec::new();
    }
    let mut chosen = BTreeMap::new();
    for (object, segments) in objects.into_iter().enumerate() {
        for (ordinal, segment) in segments.into_iter().enumerate() {
            let priority = (ordinal, object);
            if chosen.len() == limit {
                if chosen.last_key_value().is_some_and(|(last, _)| priority >= *last) {
                    break;
                }
                chosen.pop_last();
            }
            chosen.insert(priority, segment);
        }
    }
    let mut chosen: Vec<_> = chosen.into_iter().collect();
    chosen.sort_unstable_by_key(|&((ordinal, object), _)| (object, ordinal));
    chosen.into_iter().map(|(_, segment)| segment).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod preview_segment_tests;
