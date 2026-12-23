# several parts: one format for ticks and the finished result
RC=one(S+'/✏️editor/🧵️retained-commands/🦀️.rs')
PV=one(S+'/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️preview/🦀️.rs')
SC=one(S+'/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️preview/🧱️scene/🦀️.rs')
SJ=one(FD+'/🧬️schema/🔣️.json')
ET=one(S+'/✏️editor/🧪️tests/🔬️unit/🦀️.rs')
def cut(p,start,end,new):
    load(p); a=files[p].index(start); b=files[p].index(end,a); files[p]=files[p][:a]+new+files[p][b:]

# payload
sub(F,'''#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct Wfc3dFillTickPayload {''','''#[derive(Clone, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct Wfc3dFillTickPayload {''')
sub(F,'''    #[value(default)]
    pub undone: Vec<String>,
}

impl Wfc3dFillTickPayload {''','''    #[value(default)]
    pub undone: Vec<String>,
    #[value(default)]
    pub part: u32,
    #[value(default)]
    pub parts: u32,
}

impl Wfc3dFillTickPayload {''')
sub(F,'''/// 📦️ Encodes one fill tick payload as UTF-8 JSON.''','''//#region 🧩️Parts
/// 📏️ The most JSON bytes of list entries one part carries; a tick and a finished result split at the same size.
pub const FILL_PART_BYTES: usize = semio_framework_tool_run::TOOL_RUN_TICK_BYTES_MAX / 4;

fn quoted(text: &str) -> usize {
    semio_framework_pack_json::to_json_string(&text.to_string()).len()
}

fn room(parts: &mut Vec<Wfc3dFillTickPayload>, head: &Wfc3dFillTickPayload, used: &mut usize, cost: usize, limit: usize) {
    if *used > 0 && *used + cost > limit {
        parts.push(head.clone());
        *used = 0;
    }
    *used += cost;
}

impl Wfc3dFillTickPayload {
    fn entry_costs(&self) -> usize {
        self.assignments.iter().map(|(slot, tile)| quoted(slot) + tile.as_deref().map_or(4, quoted) + 2).sum::<usize>()
            + self.counts.keys().map(|slot| quoted(slot) + 12).sum::<usize>()
            + self.removed.iter().chain(&self.wave).chain(&self.undone).map(|slot| quoted(slot) + 1).sum::<usize>()
            + self.trace.iter().map(|event| quoted(&event.slot_id) + quoted(&event.tile_id) + 48).sum::<usize>()
    }

    /// ✂️ The payload as parts of at most `limit` bytes of list entries (one oversized entry is a part of its own). A payload that fits stays whole, with `part` and `parts` at zero; otherwise every part repeats the scalar members, numbers itself in `part` of `parts` and carries the next run of `assignments`, `counts`, `removed`, `wave`, `undone` and `trace`, in that order.
    pub fn into_parts(mut self, limit: usize) -> Vec<Self> {
        if self.entry_costs() <= limit {
            return vec![self];
        }
        let assignments = std::mem::take(&mut self.assignments);
        let counts = std::mem::take(&mut self.counts);
        let removed = std::mem::take(&mut self.removed);
        let wave = std::mem::take(&mut self.wave);
        let undone = std::mem::take(&mut self.undone);
        let trace = std::mem::take(&mut self.trace);
        let head = self;
        let mut parts = vec![head.clone()];
        let mut used = 0;
        for (slot, tile) in assignments {
            room(&mut parts, &head, &mut used, quoted(&slot) + tile.as_deref().map_or(4, quoted) + 2, limit);
            parts.last_mut().expect("a part").assignments.insert(slot, tile);
        }
        for (slot, count) in counts {
            room(&mut parts, &head, &mut used, quoted(&slot) + 12, limit);
            parts.last_mut().expect("a part").counts.insert(slot, count);
        }
        for slot in removed {
            room(&mut parts, &head, &mut used, quoted(&slot) + 1, limit);
            parts.last_mut().expect("a part").removed.push(slot);
        }
        for slot in wave {
            room(&mut parts, &head, &mut used, quoted(&slot) + 1, limit);
            parts.last_mut().expect("a part").wave.push(slot);
        }
        for slot in undone {
            room(&mut parts, &head, &mut used, quoted(&slot) + 1, limit);
            parts.last_mut().expect("a part").undone.push(slot);
        }
        for event in trace {
            room(&mut parts, &head, &mut used, quoted(&event.slot_id) + quoted(&event.tile_id) + 48, limit);
            parts.last_mut().expect("a part").trace.push(event);
        }
        let total = parts.len() as u32;
        for (index, part) in parts.iter_mut().enumerate() {
            part.part = index as u32;
            part.parts = total;
        }
        parts
    }
}

/// 🧩️ The receiving side of the parts: it answers the whole payload once the last part arrives. A part 0 starts over; any other part that does not follow the held one drops everything held.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wfc3dFillJoin {
    held: Option<Wfc3dFillTickPayload>,
}

impl Wfc3dFillJoin {
    pub fn take(&mut self, part: Wfc3dFillTickPayload) -> Option<Wfc3dFillTickPayload> {
        if part.parts <= 1 {
            self.held = None;
            return Some(part);
        }
        if part.part == 0 {
            self.held = Some(part);
            return None;
        }
        let mut held = self.held.take().filter(|held| (held.run, held.revision, held.parts, held.part + 1) == (part.run, part.revision, part.parts, part.part) && held.source_revision == part.source_revision)?;
        held.part = part.part;
        held.assignments.extend(part.assignments);
        held.counts.extend(part.counts);
        held.removed.extend(part.removed);
        held.wave.extend(part.wave);
        held.undone.extend(part.undone);
        held.trace.extend(part.trace);
        if held.part + 1 < held.parts {
            self.held = Some(held);
            return None;
        }
        held.part = 0;
        held.parts = 0;
        Some(held)
    }
}
//#endregion 🧩️Parts

/// 📦️ Encodes one fill tick payload as UTF-8 JSON.''')

# fold
sub(F,'''    pub done: bool,
    pub lane: Wfc3dFillLane,
}''','''    pub done: bool,
    pub lane: Wfc3dFillLane,
    pub join: Wfc3dFillJoin,
}''')
sub(F,'''    /// 🧩 Folds one tick; reports whether it was admitted.
    pub fn apply(&mut self, tick: &Wfc3dFillTickPayload) -> bool {
''','''    /// 🧩 Folds one published payload; a part is held until its tick is complete. Reports whether a tick was admitted.
    pub fn apply(&mut self, part: &Wfc3dFillTickPayload) -> bool {
        self.join.take(part.clone()).is_some_and(|tick| self.admit(&tick))
    }

    fn admit(&mut self, tick: &Wfc3dFillTickPayload) -> bool {
''')
sub(F,'''        let fold = Self::get(id).filter(|fold| fold.run == tick.run && fold.revision >= tick.revision);
''','''        if tick.parts > 1 {
            let fold = Self::get(id).filter(|fold| fold.run == tick.run && fold.revision > 0)?;
            return Some((fold.as_payload(), Some(fold.lane.clone())));
        }
        let fold = Self::get(id).filter(|fold| fold.run == tick.run && fold.revision >= tick.revision);
''')

# counters
sub(F,'''    Backtracks,
    Total,
}

impl FillRunCounter {
    pub const ALL: [Self; 4] = [Self::Observations, Self::Decided, Self::Backtracks, Self::Total];''','''    Backtracks,
    Total,
    Part,
    Parts,
}

impl FillRunCounter {
    pub const ALL: [Self; 6] = [Self::Observations, Self::Decided, Self::Backtracks, Self::Total, Self::Part, Self::Parts];''')
sub(F,'''            Self::Total => "total",''','''            Self::Total => "total",
            Self::Part => "part",
            Self::Parts => "parts",''')
sub(F,'''            Self::Total => LocalizedLabel::native("Total", "Gesamt"),''','''            Self::Total => LocalizedLabel::native("Total", "Gesamt"),
            Self::Part => LocalizedLabel::native("List part", "Listenteil"),
            Self::Parts => LocalizedLabel::native("List parts", "Listenteile"),''')

# job
sub(F,'''    set_solve: Option<Vec<Wfc3dTransientMutation>>,
    pending_tick''','''    set_solve: Option<Vec<Wfc3dTransientMutation>>,
    queued: VecDeque<Wfc3dFillTickPayload>,
    verdict: Option<FillVerdict>,
    commit: Option<(Vec<Wfc3dTransientMutation>, Vec<Effect>)>,
    pending_tick''')
sub(F,'''            set_solve: None,
            pending_tick''','''            set_solve: None,
            queued: VecDeque::new(),
            verdict: None,
            commit: None,
            pending_tick''')
sub(F,'''/// 🏁️ The terminal verdict held back until its final tick has been delivered and closed.''','''/// 🧾️ What the last part of a staged tick publishes with it.
struct FillVerdict {
    stage: FillRunStage,
    state: ToolRunState,
    reason: Option<FillRunReason>,
    settled: Option<FillSettled>,
    decided: u64,
}

/// 🏁️ The terminal verdict held back until its final tick has been delivered and closed.''')
cut(F,'    fn publish(&mut self, payload: Wfc3dFillTickPayload','        let (observations, backtracks) = if self.closing {','''    fn publish(&mut self, mut payload: Wfc3dFillTickPayload, stage: FillRunStage, state: ToolRunState, reason: Option<FillRunReason>, settled: Option<FillSettled>) -> FillRun {
        payload.source_revision = self.identity.base_revision.to_vec();
        let decided = payload.decided_count() as u64;
        self.queued = payload.into_parts(FILL_PART_BYTES).into();
        self.verdict = Some(FillVerdict { stage, state, reason, settled, decided });
        self.publish_part()
    }

    /// 📤️ Publishes the next staged part; the run keeps reading as running until the last one, which alone carries the verdict.
    fn publish_part(&mut self) -> FillRun {
        let (Some(payload), Some(verdict)) = (self.queued.pop_front(), self.verdict.take()) else { return FillRun::Yield };
        let FillVerdict { stage, state, reason, settled, decided } = if self.queued.is_empty() {
            verdict
        } else {
            let running = FillVerdict { stage: verdict.stage, state: ToolRunState::Running, reason: None, settled: None, decided: verdict.decided };
            self.verdict = Some(verdict);
            running
        };
''')
sub(F,'''                ToolRunCounter { counter: FillRunCounter::Total.index(), value: self.total_slots },''','''                ToolRunCounter { counter: FillRunCounter::Total.index(), value: self.total_slots },
                ToolRunCounter { counter: FillRunCounter::Part.index(), value: u64::from(payload.part) + 1 },
                ToolRunCounter { counter: FillRunCounter::Parts.index(), value: u64::from(payload.parts.max(1)) },''')
sub(F,'''        let mut payload = payload;
        payload.source_revision = self.identity.base_revision.to_vec();
        if !self.closing {''','''        if !self.closing {''')
sub(F,'''                if settled.is_some() {
                    self.phase = FillPhase::Settled;
                }
                self.settled = settled;''','''                if settled.is_some() {
                    self.phase = FillPhase::Settled;
                }
                if matches!(settled, Some(FillSettled::Complete)) {
                    if let Some((mutations, effects)) = self.commit.take() {
                        self.set_solve = Some(mutations);
                        for effect in effects {
                            self.port.dispatch(effect);
                        }
                    }
                }
                self.settled = settled;''')
sub(F,'''                self.settled = None;
                self.publication''','''                self.queued.clear();
                self.verdict = None;
                self.commit = None;
                self.settled = None;
                self.publication''')
sub(F,'''    fn run(&mut self, cx: &mut StepContext<'_>) -> FillRun {
''','''    fn run(&mut self, cx: &mut StepContext<'_>) -> FillRun {
        if !self.queued.is_empty() {
            self.steps = self.steps.saturating_add(1);
            return self.publish_part();
        }
''')
sub(F,'''        self.pending_finish = None;
        if let FillPhase::Run''','''        self.pending_finish = None;
        self.queued.clear();
        self.verdict = None;
        self.commit = None;
        if let FillPhase::Run''')
cut(F,'    pub fn finish_success(&mut self','    fn drain_child(','''    pub fn finish_success(&mut self, payload: Wfc3dFillTickPayload) -> FillRun {
        let reason = if payload.contradiction { FillRunReason::Contradiction } else { FillRunReason::Collapsed };
        self.complete(payload, reason, true)
    }

    /// 🏁️ Settles the run as complete under `reason`; a stored result is sent in the same parts as a tick and applied once all arrived.
    fn complete(&mut self, payload: Wfc3dFillTickPayload, reason: FillRunReason, store: bool) -> FillRun {
        let mut payload = self.ledger.stamp_key(payload);
        payload.source_revision = self.identity.base_revision.to_vec();
        self.commit = store.then(|| (payload.set_solve_mutations(), payload.clone().into_parts(FILL_PART_BYTES).iter().map(commit_fill_effect).collect()));
        self.publish(payload, FillRunStage::Complete, ToolRunState::Complete, Some(reason), Some(FillSettled::Complete))
    }

    /// 🧯️ Settles a search that ran out of its budget: the slots decided so far are the result and the danger step names why.
    fn finish_exhausted(&mut self, reason: FillRunReason) -> FillRun {
        let assignments = self.ledger.assignments();
        let store = !assignments.is_empty();
        let _ = self.writer.step(ToolRunStepKind::Danger, FillRunStage::Complete.index(), reason.code(), None, &[]);
        self.complete(Wfc3dFillTickPayload { assignments, done: true, ..Default::default() }, reason, store)
    }

''')
cut(F,'    /// 🧯️ Settles the run as failed under','\n}\n\nimpl Wfc3dFillRunJob {\n    /// ⏭️','''    /// 🧯️ Settles the run as failed under `reason`: nothing assigned, the verdict danger, no `SetSolve`.
    fn finish_failed(&mut self, reason: FillRunReason) -> FillRun {
        let payload = self.ledger.stamp_key(Wfc3dFillTickPayload { done: true, ..Default::default() });
        let _ = self.writer.step(ToolRunStepKind::Danger, FillRunStage::Complete.index(), reason.code(), None, &[]);
        self.publish(payload, FillRunStage::Complete, ToolRunState::Faulted, Some(reason), Some(FillSettled::Fault))
    }''')
sub(F,'''            return self.finish_failed(reason);
        }
        if let Some((payload, stage))''','''            return self.finish_exhausted(reason);
        }
        if let Some((payload, stage))''')
sub(F,'''        req: RequestId(FILL_HOP_REQUEST ^ 1),''','''        req: RequestId(semio_framework_job::allocate_operation_id().0),''')

# receiving side of the result
sub(P,'''/// 🚪️ Drops every run record of a closing app instance.''','''static PARTS: Mutex<BTreeMap<u32, super::Wfc3dFillJoin>> = Mutex::new(BTreeMap::new());

/// 🧩️ Joins the parts of one instance's finished result; answers it once complete.
pub fn join_commit(instance: u32, part: super::Wfc3dFillTickPayload) -> Option<super::Wfc3dFillTickPayload> {
    let mut parts = PARTS.lock().ok()?;
    let mut join = parts.remove(&instance).unwrap_or_default();
    let whole = join.take(part);
    if join != super::Wfc3dFillJoin::default() {
        parts.insert(instance, join);
    }
    whole
}

/// 🚪️ Drops every run record of a closing app instance.''')
sub(P,'''SHOWN.lock().is_ok_and(|shown| shown.contains_key(&instance))''','''SHOWN.lock().is_ok_and(|shown| shown.contains_key(&instance)) || PARTS.lock().is_ok_and(|parts| parts.contains_key(&instance))''')
sub(P,'''        shown.remove(&instance);
    }''','''        shown.remove(&instance);
    }
    if let Ok(mut parts) = PARTS.lock() {
        parts.remove(&instance);
    }''')
sub(P,'''        if !tick.delta || entry.0 != revision {''','''        if (!tick.delta && tick.part == 0) || entry.0 != revision {''')
sub(RC,'''                let payload = fill::decode_fill_payload(payload_json.as_bytes()).ok_or_else(|| Fault::from("wfc3d-commit-fill-payload"))?;
                if payload.completed_for(Some(&input.operation.canonical_base_revision)) { payload.set_solve_mutations() } else { Vec::new() }''','''                let part = fill::decode_fill_payload(payload_json.as_bytes()).ok_or_else(|| Fault::from("wfc3d-commit-fill-payload"))?;
                let whole = fill::problem::join_commit(input.operation.app_instance_id, part).filter(|payload| payload.completed_for(Some(&input.operation.canonical_base_revision)));
                whole.map_or_else(Vec::new, |payload| payload.set_solve_mutations())''')
sub(RC,'''/// 📬️ Two complete solve records and their sparse diff fit within the admitted tick carrier.
pub const WFC_3D_RETAINED_OUTPUT_BYTES: usize = 4 * semio_framework_tool_run::TOOL_RUN_TICK_BYTES_MAX + 16_384;''','''/// 📬️ A stored solve of the largest admitted result, its inverse and their diff fit the framework's output cap of 32 MiB.
pub const WFC_3D_RETAINED_OUTPUT_BYTES: usize = 1 << 25;''')
sub(RC,'''    if !WFC_3D_RETAINED_TOOL_IDS.contains(&wfc3d_command_id(command)) {
        return None;
    }
''','''    let id = wfc3d_command_id(command);
    if !WFC_3D_RETAINED_TOOL_IDS.contains(&id) {
        return None;
    }
    if id == "solve" || id == fill::COMMIT_FILL_ACTION_ID {
        return Some(1);
    }
''')
sub(RC,'''/// edit fit inside `WFC_3D_RETAINED_WORK_ITEMS`.''','''/// edit fit inside `WFC_3D_RETAINED_WORK_ITEMS`. Starting a solve and receiving one part of its result do not grow
/// with the document and are admitted at any size.''')

# wire
sub(PV,'''#[serde(default)] conflict: Option<String>, #[serde(default)] undone: Vec<String> }''','''#[serde(default)] conflict: Option<String>, #[serde(default)] undone: Vec<String>, #[serde(default)] part: u32, #[serde(default)] parts: u32 }''')
sub(PV,'conflict: wire.conflict, undone: wire.undone })','conflict: wire.conflict, undone: wire.undone, part: wire.part, parts: wire.parts })')
load(SJ)
d=json.loads(files[SJ]); d['properties']['part']={"type":"integer","minimum":0}; d['properties']['parts']={"type":"integer","minimum":0}
files[SJ]=json.dumps(d,indent=2,ensure_ascii=False)+'\n'
sub(ET,'''conflict: None, undone: vec!["c".into()] };''','''conflict: None, undone: vec!["c".into()], part: 0, parts: 0 };''')

# scene: a record is built again only when what it shows changed
sub(SC,'use std::collections::{BTreeMap, BTreeSet, HashSet};','''use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::hash::{Hash, Hasher};''')
a=None
load(SC)
a=files[SC].index('/// 🧱️ Every instance of the surface: slots in document order, then edges.')
b=files[SC].index('fn text(en: impl Into<String>',a)
files[SC]=files[SC][:a]+'''/// 🗃️ The records of one slot or edge and the fingerprint of everything they were built from.
struct Built {
    look: u64,
    seen: u64,
    records: Vec<(Value, String)>,
}

/// 🗃️ The records of a pane's last render; a slot or edge is built again only when what it shows changed.
#[derive(Default)]
pub struct SceneCache {
    slots: HashMap<String, Built>,
    edges: HashMap<String, Built>,
    round: u64,
    pub built: usize,
}

fn fingerprint(seed: impl Hash, slots: &[&Slot3d]) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    seed.hash(&mut hasher);
    for slot in slots {
        slot.id.hash(&mut hasher);
        [slot.x, slot.y, slot.z, slot.width, slot.height, slot.depth].map(f64::to_bits).hash(&mut hasher);
    }
    hasher.finish()
}

fn hold(held: &mut HashMap<String, Built>, id: &str, look: u64, round: u64, built: &mut usize, build: impl FnOnce() -> Vec<Value>) {
    if let Some(entry) = held.get_mut(id).filter(|entry| entry.look == look) {
        entry.seen = round;
        return;
    }
    *built += 1;
    held.insert(id.to_string(), Built { look, seen: round, records: build().into_iter().map(|record| { let text = record.to_string(); (record, text) }).collect() });
}

fn slot_records(slot: &Slot3d, shown: Option<(&String, bool)>, count: u32, tiles: usize, ghost: bool) -> Vec<Value> {
    let identity = [0.0, 0.0, 0.0, 1.0];
    let corner = [slot.x, slot.y, slot.z];
    let size = extent(slot);
    let mut records = Vec::new();
    match shown {
        Some((tile, has_geometry)) => {
            let mesh = if has_geometry { tile_mesh_id(tile) } else { WFC_3D_PLACEHOLDER_MESH.to_string() };
            records.push(instance(slot.id.clone(), &mesh, corner, identity, size, format!("{} · {tile}", slot.id), slot_target(&slot.id), "node", ghost));
        }
        None => {
            let label = format!("{} · {count}", slot.id);
            records.push(instance(format!("{}#frame", slot.id), FRAME_MESH, corner, identity, size, label.clone(), slot_target(&slot.id), "node", ghost));
            if !ghost {
                let fraction = 0.12 + 0.38 * f64::from(count) / tiles.max(1) as f64;
                let core = size.map(|side| side * fraction.min(0.5));
                let position = [0, 1, 2].map(|axis| corner[axis] + (size[axis] - core[axis]) / 2.0);
                records.push(instance(slot.id.clone(), CORE_MESH, position, identity, core, label, slot_target(&slot.id), "node", false));
            }
        }
    }
    records
}

impl SceneCache {
    /// 🧱️ Every instance of the surface, slots in document order, then edges, beside their JSON array.
    pub fn update(&mut self, document: &Wfc3dSnapshot, marks: &PreviewMarks, selected: &[String], view: PreviewView) -> (Vec<&Value>, String) {
        self.round += 1;
        let round = self.round;
        let kept = focus(document, marks, selected, view);
        let hidden = |id: &str| kept.as_ref().is_some_and(|kept| !kept.contains(id));
        let tiles: BTreeMap<&str, bool> = document.tiles.iter().map(|tile| (tile.id.as_str(), tile_has_geometry(tile))).collect();
        let mut slot_ids = Vec::with_capacity(document.slots.len());
        for slot in &document.slots {
            let ghost = hidden(&slot.id);
            if ghost && view.mode == ViewMode::Isolate {
                continue;
            }
            let shown = marks.shown.get(&slot.id).and_then(|tile| Some((tile, *tiles.get(tile.as_str())?)));
            let count = if shown.is_some() { 1 } else { marks.counts.get(&slot.id).copied().unwrap_or(tiles.len() as u32) };
            let look = fingerprint((shown, count, tiles.len(), ghost), &[slot]);
            hold(&mut self.slots, &slot.id, look, round, &mut self.built, || slot_records(slot, shown, count, tiles.len(), ghost));
            slot_ids.push(slot.id.as_str());
        }
        let by_id: BTreeMap<&str, &Slot3d> = document.slots.iter().map(|slot| (slot.id.as_str(), slot)).collect();
        let mut edge_ids = Vec::with_capacity(document.edges.len());
        for edge in &document.edges {
            let (Some(from), Some(to)) = (by_id.get(edge.from_slot_id.as_str()), by_id.get(edge.to_slot_id.as_str())) else { continue };
            let ghost = hidden(&from.id) || hidden(&to.id);
            if ghost && view.mode == ViewMode::Isolate {
                continue;
            }
            let wave = marks.wave.contains(&from.id) || marks.wave.contains(&to.id);
            let look = fingerprint((&edge.relation, wave, ghost), &[from, to]);
            hold(&mut self.edges, &edge.id, look, round, &mut self.built, || edge_record(edge, from, to, wave, ghost).into_iter().collect());
            edge_ids.push(edge.id.as_str());
        }
        self.slots.retain(|_, entry| entry.seen == round);
        self.edges.retain(|_, entry| entry.seen == round);
        let mut records = Vec::new();
        let mut json = String::from("[");
        for (record, text) in slot_ids.iter().filter_map(|id| self.slots.get(*id)).chain(edge_ids.iter().filter_map(|id| self.edges.get(*id))).flat_map(|entry| &entry.records) {
            if !records.is_empty() {
                json.push(',');
            }
            json.push_str(text);
            records.push(record);
        }
        json.push(']');
        (records, json)
    }
}

/// 🪟️ The most panes whose records are kept.
const PANES: usize = 8;
static CACHES: std::sync::Mutex<VecDeque<(String, SceneCache)>> = std::sync::Mutex::new(VecDeque::new());

/// 🗃️ Renders with the records `pane` kept from its last render, evicting the pane unused longest.
pub fn with_cache<R>(pane: &str, render: impl FnOnce(&mut SceneCache) -> R) -> R {
    let Ok(mut caches) = CACHES.lock() else { return render(&mut SceneCache::default()) };
    let mut cache = caches.iter().position(|(held, _)| held == pane).and_then(|at| caches.remove(at)).map_or_else(SceneCache::default, |(_, cache)| cache);
    let result = render(&mut cache);
    caches.push_back((pane.to_string(), cache));
    if caches.len() > PANES {
        caches.pop_front();
    }
    result
}

/// 🧱️ Every instance of the surface, built from nothing.
pub fn records(document: &Wfc3dSnapshot, marks: &PreviewMarks, selected: &[String], view: PreviewView) -> Vec<Value> {
    SceneCache::default().update(document, marks, selected, view).0.into_iter().cloned().collect()
}

'''+files[SC][b:]
sub(SC,'''    let mut ranked: Vec<(u8, usize, World3dAnnotation)> = Vec::new();
''','''    let mut ranked: Vec<(u8, usize, World3dAnnotation)> = Vec::new();
    let mut ordinary = 0usize;
''')
sub(SC,'''            (.., true) => 3,
            _ => 4,
        };
''','''            (.., true) => 3,
            _ => 4,
        };
        if rank == 4 {
            if ordinary >= WORLD3D_ANNOTATIONS_MAX {
                continue;
            }
            ordinary += usize::from(!marks.shown.contains_key(&slot.id) || slot.pinned_tile_id.is_some());
        }
''')

sub(PV,'pub fn delta_lane(document: &Wfc3dSnapshot, records: &[Value], lane: &fill::Wfc3dFillLane) -> String {','pub fn delta_lane(document: &Wfc3dSnapshot, records: &[&Value], lane: &fill::Wfc3dFillLane) -> String {')
sub(PV,'let changed: Vec<&Value> = records.iter().filter(','let changed: Vec<&Value> = records.iter().copied().filter(')
sub(PV,'fn full_lane(records: &[Value], revision: u64) -> String {','fn full_lane<T: serde::Serialize>(records: &[T], revision: u64) -> String {')
sub(PV,'''    pub live: Option<&'a Wfc3dFillTickPayload>,
}''','''    pub live: Option<&'a Wfc3dFillTickPayload>,
    pub window: &'a str,
}''')
cut(PV,'    let records = scene::records(document, &marks, pane.selected, pane.view);','    let items = scene::annotations(','''    let (instances, delta) = scene::with_cache(pane.window, |cache| {
        let (records, instances) = cache.update(document, &marks, pane.selected, pane.view);
        (instances, lane.map(|lane| delta_lane(document, &records, lane)))
    });
''')
sub(PV,'instances_delta_json: lane.map(|lane| delta_lane(document, &records, lane)),','instances_delta_json: delta,')
sub(PV,'serde_json::to_string(&records).unwrap_or_else(|_| "[]".into()), world3d_selection_json','instances, world3d_selection_json')
sub(G,'''                live: fill.as_ref(),
            };''','''                live: fill.as_ref(),
                window: view.window_id.as_deref().or(view.focused_window_id.as_deref()).unwrap_or_default(),
            };''')
PT=one(S+'/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️preview/🧪️tests/🔬️unit/🦀️.rs')
sub(PT,'''    let delta: Value = serde_json::from_str(&delta_lane(&document, &records, &lane))''','''    let records: Vec<&Value> = records.iter().collect();
    let delta: Value = serde_json::from_str(&delta_lane(&document, &records, &lane))''')

# fixtures, oracle, tests
PF=FD+'/🧪️tests/🧫️fixtures/🧩️parts.json'
base={"sourceRevision":[7,7],"contradiction":False,"done":True,"run":3,"revision":5}
tick={**base,"assignments":{"s0":"a","s1":None,"s2":"b"},"counts":{"s3":2},"removed":["s4"],"wave":["s5"],"undone":[],"trace":[{"slotId":"s0","tileId":"a","discarded":False}]}
empty={**base,"assignments":{},"counts":{},"removed":[],"wave":[],"undone":[],"trace":[]}
def part(i,n,**kw): return {**empty,"part":i,"parts":n,**kw}
limit=30
def cost_parts(t,limit):
    q=lambda s: len(json.dumps(s).encode())
    entries=[('assignments',k,v,q(k)+(4 if v is None else q(v))+2) for k,v in t['assignments'].items()]+[('counts',k,v,q(k)+12) for k,v in t['counts'].items()]+[(f,x,None,q(x)+1) for f in ('removed','wave','undone') for x in t[f]]+[('trace',e,None,q(e['slotId'])+q(e['tileId'])+48) for e in t['trace']]
    groups=[[]]; used=0
    for e in entries:
        if used>0 and used+e[3]>limit: groups.append([]); used=0
        used+=e[3]; groups[-1].append(e)
    out=[]
    for i,g in enumerate(groups):
        p=json.loads(json.dumps(part(i,len(groups))))
        for f,k,v,_ in g:
            if f in ('assignments','counts'): p[f][k]=v
            else: p[f].append(k)
        out.append(p)
    return out
parts=cost_parts(tick,limit)
files[PF]=json.dumps({"limit":limit,"whole":tick,"parts":parts},indent=2,ensure_ascii=False)+'\n'
PTS=FD+'/🧪️tests/🧩️parts/🟦️.ts'
files[PTS]='''// 🧩️ An independent reading of the parts format: splitting at the byte limit gives the committed parts, and only an unbroken run of them joins back to the whole.

import { describe, expect, it } from "bun:test";
import law from "../🧫️fixtures/🧩️parts.json";

type Tick = Record<string, unknown> & { run: number; revision: number; sourceRevision: number[]; part?: number; parts?: number };
type Entry = { field: string; key: unknown; value?: unknown; cost: number };

const bytes = (value: unknown) => new TextEncoder().encode(JSON.stringify(value)).length;
const lists = ["removed", "wave", "undone"] as const;

const entries = (tick: any): Entry[] => [
  ...Object.entries(tick.assignments).map(([key, value]) => ({ field: "assignments", key, value, cost: bytes(key) + bytes(value) + 2 })),
  ...Object.entries(tick.counts).map(([key, value]) => ({ field: "counts", key, value, cost: bytes(key) + 12 })),
  ...lists.flatMap((field) => tick[field].map((key: string) => ({ field, key, cost: bytes(key) + 1 }))),
  ...tick.trace.map((key: any) => ({ field: "trace", key, cost: bytes(key.slotId) + bytes(key.tileId) + 48 })),
];

const blank = (tick: any) => ({ ...tick, assignments: {}, counts: {}, removed: [], wave: [], undone: [], trace: [] });

const split = (tick: any, limit: number): any[] => {
  const groups: Entry[][] = [[]];
  let used = 0;
  for (const entry of entries(tick)) {
    if (used > 0 && used + entry.cost > limit) {
      groups.push([]);
      used = 0;
    }
    used += entry.cost;
    groups[groups.length - 1]!.push(entry);
  }
  if (groups.length === 1) return [tick];
  return groups.map((group, part) => {
    const out: any = { ...blank(tick), part, parts: groups.length };
    for (const { field, key, value } of group) {
      if (field === "assignments" || field === "counts") out[field][key as string] = value;
      else out[field].push(key);
    }
    return out;
  });
};

const join = (received: Tick[]): any[] => {
  let held: any = null;
  const whole: any[] = [];
  for (const part of received) {
    if ((part.parts ?? 0) <= 1) {
      held = null;
      whole.push(part);
      continue;
    }
    if (part.part === 0) {
      held = structuredClone(part);
      continue;
    }
    const follows = held && held.run === part.run && held.revision === part.revision && held.parts === part.parts && held.part + 1 === part.part && String(held.sourceRevision) === String(part.sourceRevision);
    if (!follows) {
      held = null;
      continue;
    }
    held.part = part.part;
    for (const field of ["assignments", "counts"]) Object.assign(held[field], (part as any)[field]);
    for (const field of [...lists, "trace"]) held[field].push(...(part as any)[field]);
    if (held.part + 1 === held.parts) {
      const { part: _, parts: __, ...done } = held;
      whole.push(done);
      held = null;
    }
  }
  return whole;
};

describe("wfc3d parts", () => {
  it("splits at the byte limit", () => {
    expect(split(law.whole, law.limit)).toEqual(law.parts);
    expect(law.parts.length).toBeGreaterThan(2);
  });

  it("joins only an unbroken run of parts", () => {
    const parts = law.parts as unknown as Tick[];
    expect(join(parts)).toEqual([law.whole]);
    expect(join(parts.slice(0, -1))).toEqual([]);
    expect(join([parts[0]!, ...parts.slice(2)])).toEqual([]);
    expect(join([...parts.slice(0, 2), ...parts])).toEqual([law.whole]);
  });
});
'''
load(T)
files[T]=files[T].rstrip('\n')+'''

static PARTS_VECTOR: std::sync::LazyLock<serde_json::Value> = std::sync::LazyLock::new(|| serde_json::from_str(include_str!("../🧫️fixtures/🧩️parts.json")).expect("the parts vector parses"));

#[test]
fn a_large_payload_splits_and_joins_like_the_vector() {
    let decode = |value: &serde_json::Value| decode_fill_payload(value.to_string().as_bytes()).expect("a vector payload");
    let whole = decode(&PARTS_VECTOR["whole"]);
    let parts: Vec<_> = PARTS_VECTOR["parts"].as_array().unwrap().iter().map(decode).collect();
    assert_eq!(whole.clone().into_parts(PARTS_VECTOR["limit"].as_u64().unwrap() as usize), parts);
    assert_eq!(whole.clone().into_parts(FILL_PART_BYTES), vec![whole.clone()]);
    let joined = |received: &[Wfc3dFillTickPayload]| {
        let mut join = Wfc3dFillJoin::default();
        received.iter().filter_map(|part| join.take(part.clone())).collect::<Vec<_>>()
    };
    assert_eq!(joined(&parts), vec![whole.clone()]);
    assert!(joined(&parts[..parts.len() - 1]).is_empty());
    assert!(joined(&[&parts[..1], &parts[2..]].concat()).is_empty());
    assert_eq!(joined(&[&parts[..2], &parts[..]].concat()), vec![whole]);
}

/// 🗺️ The largest document the schema allows lists every slot at the start in parts that each fit one tick.
#[test]
fn the_full_list_of_the_largest_document_is_delivered_in_parts() {
    let counts = (0..65_536).map(|index| (format!("{index:01024}"), 256)).collect();
    let whole = Wfc3dFillTickPayload { source_revision: vec![7; 32], counts, run: 1, revision: 1, ..Default::default() };
    let parts = whole.clone().into_parts(FILL_PART_BYTES);
    assert!(parts.len() > 1);
    let mut join = Wfc3dFillJoin::default();
    let mut joined = None;
    for part in parts {
        assert!(encode_fill_payload(&part).len() < semio_framework_tool_run::TOOL_RUN_TICK_BYTES_MAX / 2);
        joined = join.take(part);
    }
    assert_eq!(joined, Some(whole));
}

/// 🚚️ A result too large for one message is stored only after its last part was published.
#[test]
fn a_large_result_is_committed_in_parts_and_cancel_drops_them() {
    let assignments = (0..300).map(|index| (format!("slot-{index}"), Some("t".repeat(1024)))).collect();
    let payload = Wfc3dFillTickPayload { assignments, done: true, ..Default::default() };
    for cancel in [false, true] {
        let port = ToolRunJobPort::default();
        let mut job = Wfc3dFillRunJob::new(identity(), Arc::new(crate::examples::two_room_corridor::snapshot()), port.clone());
        let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
        job.finish_success(payload.clone());
        assert!(!port.has_effects(), "nothing is stored before the last part");
        if !cancel {
            for _ in 0..1_000 {
                drive_once(&mut job, &mut driver, 64);
                if port.has_effects() {
                    break;
                }
            }
        }
        assert_eq!(port.has_effects(), !cancel);
        driver.close(&mut job);
        assert_eq!(port.has_effects(), !cancel);
    }
}
'''
# the two rows the envelope test expects to change
sub(T,'''        job.finish_success(payload);
        assert_eq!(port.has_effects(), admitted);
        assert_eq!(job.take_set_solve().is_some(), admitted);''','''        job.finish_success(payload);
        for _ in 0..1_000 {
            if port.has_effects() {
                break;
            }
            drive_once(&mut job, &mut driver, 64);
        }
        assert!(port.has_effects() && job.take_set_solve().is_some(), "a result of any size is stored");''')
sub(T,'''assert_eq!(crate::editor::wfc3d::WFC_3D_RETAINED_OUTPUT_BYTES, law["outputMaximumBytes"].as_u64().unwrap() as usize);''','''assert_eq!(crate::editor::wfc3d::WFC_3D_RETAINED_OUTPUT_BYTES, law["wfc3dOutputMaximumBytes"].as_u64().unwrap() as usize);''')
EF=one('✏️s/🔌️plugins/🀄️wfc/🧪️tests/🧫️graph-fill-envelope/🔣️.json')
sub(EF,'"outputMaximumBytes": 1064960,','"outputMaximumBytes": 1064960,\n  "wfc3dOutputMaximumBytes": 33554432,')
# mirror for the oracle
MIRROR+=[PF,PTS]
