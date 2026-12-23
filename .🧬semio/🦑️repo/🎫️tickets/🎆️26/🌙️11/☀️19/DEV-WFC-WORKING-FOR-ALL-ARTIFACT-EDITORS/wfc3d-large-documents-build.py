import glob,os,json,shutil,subprocess
ROOT='/Users/ueli/Documents/semio'; os.chdir(ROOT)
S=glob.glob('✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/*/🪆️subsets/*any')[0]
A=S.split('/🏅️')[0]
W='/private/tmp/claude-501/s/853863778890/scratchpad/patchwork'
shutil.rmtree(W,ignore_errors=True)
def one(p):
    m=glob.glob(p); assert len(m)==1,(p,m); return m[0]
files={}
def load(p): files.setdefault(p,open(p).read())
def sub(p,old,new):
    load(p); assert files[p].count(old)==1,(p,old,files[p].count(old)); files[p]=files[p].replace(old,new)
FD=one(S+'/✏️editor/🎭️modes/✏️edit/🛠️tools/📑️fill')
F=FD+'/🦀️.rs'; P=one(FD+'/🧮️problem/🦀️.rs'); G=one(S+'/✏️editor/🔗️*/🦀️.rs')
T=FD+'/🧪️tests/🔬️unit/🦀️.rs'
H=A+'/🔨️modules/🏠️host/💡️inferences'
JC=one(H+'/🧮️*/🦀️.rs'); FS=one(H+'/🏭️*/🦀️.rs'); IS=S+'/🧬️schema/💡️inferences/🦀️.rs'

# refusal table
R=[]
def r(code,en,de,notice=None):
    R.append((code,notice or 'wfc3d.solve.'+code[len('wfc-'):],en,de))
r('wfc-unsatisfiable','No solution fits these rules. Relax a rule or remove a pin, then solve again.','Keine Lösung erfüllt diese Regeln. Eine Regel lockern oder eine angeheftete Zelle lösen und erneut starten.')
r('wfc-backtrack-budget-exhausted','The search gave up after too many backtracks. Raise the backtrack limit or relax the rules.','Die Suche wurde nach zu vielen Rücksprüngen abgebrochen. Rücksprunggrenze erhöhen oder Regeln lockern.')
r('wfc-attempts-exhausted','Every attempt ran into a contradiction. Allow more attempts or relax the rules.','Jeder Versuch endete in einem Widerspruch. Mehr Versuche erlauben oder Regeln lockern.')
big=('The grid is too large for one result. Reduce its size to at most 262,144 cells.','Das Raster ist zu groß für ein Ergebnis. Auf höchstens 262.144 Zellen verkleinern.')
r('wfc-commit-too-large',*big); r('wfc-commit-byte-limit-exceeded',*big)
r('wfc-memory-exhausted','There is not enough memory to finish. Close other work or reduce the grid.','Der Speicher reicht zum Abschließen nicht aus. Andere Arbeiten schließen oder das Raster verkleinern.')
r('wfc-job-superseded','The document changed while solving. Solve again.','Das Dokument wurde während des Lösens geändert. Erneut lösen.')
internal=('The solver stopped because of an internal error. Solve again.','Der Löser wurde durch einen internen Fehler beendet. Erneut lösen.')
r('wfc-internal-error',*internal); r('wfc-restore-completed-without-job',*internal)
absent=('No saved state exists for this solve, because it was too large to save. Start the solve again.','Für diesen Lösevorgang gibt es keinen gespeicherten Zustand, weil er zum Speichern zu groß war. Den Lösevorgang neu starten.')
r('wfc-checkpoint-state-absent',*absent); r('wfc-checkpoint-byte-limit-exceeded',*absent)
again=(' Start the solve again.',' Den Lösevorgang neu starten.')
for code,en,de in [('input-mismatch','The saved state belongs to another document or rule set.','Der gespeicherte Zustand gehört zu einem anderen Dokument oder Regelsatz.'),('pins-mismatch','The pinned cells changed since the state was saved.','Die angehefteten Zellen wurden seit dem Speichern geändert.'),('restrictions-mismatch','The cell restrictions changed since the state was saved.','Die Zelleinschränkungen wurden seit dem Speichern geändert.'),('scope-mismatch','The selection changed since the state was saved.','Die Auswahl wurde seit dem Speichern geändert.'),('version-mismatch','The saved state is from another version of the solver.','Der gespeicherte Zustand stammt von einer anderen Version des Lösers.')]:
    r('wfc-checkpoint-'+code,en+again[0],de+again[1])
for code in 'admission-exceeded truncated trailing-bytes header-missing header-size-mismatch terminal-invalid terminal-incomplete attempt-out-of-range capacity overflow domain-invalid trail-out-of-range decision-out-of-range observation-out-of-range scope-invalid restore-consumed'.split():
    r('wfc-checkpoint-'+code,'The saved state is damaged.'+again[0],'Der gespeicherte Zustand ist beschädigt.'+again[1])
r('wfc-solve-budget-exhausted','The solve used up its work budget. The decided cells are kept. Solve the open cells again or reduce the grid.','Der Lösevorgang hat sein Arbeitsbudget aufgebraucht. Die entschiedenen Zellen bleiben erhalten. Die offenen Zellen erneut lösen oder das Raster verkleinern.')
r('wfc-solve-deadline-exceeded','The solve ran out of time. The decided cells are kept. Solve the open cells again or reduce the grid.','Die Zeit für den Lösevorgang ist abgelaufen. Die entschiedenen Zellen bleiben erhalten. Die offenen Zellen erneut lösen oder das Raster verkleinern.')
r('wfc-solve-host-refused','The solver could not start. Close other work and solve again.','Der Löser konnte nicht starten. Andere Arbeiten schließen und erneut lösen.')
r('wfc3d-inference-admission-exceeded','The document is too large to solve. Reduce its slots, tiles, rules or adjacencies.','Das Dokument ist zum Lösen zu groß. Slots, Kacheln, Regeln oder Nachbarschaften verringern.','wfc3d.solve.document-too-large')
r('wfc3d-inference-relation-admission-exceeded','The document names too many relations. Use at most 32.','Das Dokument nennt zu viele Relationen. Höchstens 32 verwenden.','wfc3d.solve.too-many-relations')

table='\n'.join(f'    Wfc3dRefusal {{ code: "{c}", notice: "{n}", en: "{e}", de: "{d}" }},' for c,n,e,d in R)
sub(F,'//#region 🔖️Vocabulary\n','''//#region 🚫️Refusals
/// 🚫️ One named stop of a solve: the engine or job code, the notice code an editor publishes and what to do next.
pub struct Wfc3dRefusal {
    pub code: &'static str,
    pub notice: &'static str,
    pub en: &'static str,
    pub de: &'static str,
}

impl Wfc3dRefusal {
    pub fn label(&self) -> LocalizedLabel {
        LocalizedLabel::native(self.en, self.de)
    }

    /// 🔎️ The refusal `code` names; an unknown code reads as an internal error.
    pub fn of(code: &str) -> &'static Self {
        WFC_3D_REFUSALS.iter().find(|refusal| refusal.code == code).unwrap_or_else(|| Self::of("wfc-internal-error"))
    }
}

pub static WFC_3D_REFUSALS: &[Wfc3dRefusal] = &[
'''+table+'''
];
//#endregion 🚫️Refusals

//#region 🔖️Vocabulary
''')
sub(F,'''            Self::Contradiction => LocalizedLabel::native("Contradiction", "Widerspruch"),''','''            Self::Contradiction => Wfc3dRefusal::of(WfcFailureKind::Unsatisfiable.code()).label(),''')
sub(F,'''            Self::Fault => LocalizedLabel::native("Fault", "Fehler"),
            Self::BacktrackBudgetExhausted => LocalizedLabel::native("Backtrack budget exhausted", "Rücksprung-Budget aufgebraucht"),
            Self::AttemptsExhausted => LocalizedLabel::native("Attempts exhausted", "Versuche aufgebraucht"),''','''            Self::Fault => Wfc3dRefusal::of("wfc-internal-error").label(),
            Self::BacktrackBudgetExhausted => Wfc3dRefusal::of(WfcFailureKind::BacktrackBudgetExhausted.code()).label(),
            Self::AttemptsExhausted => Wfc3dRefusal::of(WfcFailureKind::AttemptsExhausted.code()).label(),''')
sub(F,'''/// 🔑 Published ticks between two keyframes; every other tick carries only what changed since the previous one.
pub const KEYFRAME_INTERVAL: u32 = 64;''','''/// 🔑 A run publishes no periodic keyframe: the full list is built at its start and at its end, every other tick carries only what changed.
pub const KEYFRAME_INTERVAL: u32 = u32::MAX;''')

# ledger
sub(F,'''    counts: Vec<u32>,
    sent_counts: Vec<u32>,
    marks: Wfc3dFillMarks,
}

impl Wfc3dFillLedger {''','''    counts: Vec<u32>,
    sent_counts: Vec<u32>,
    recounted: BTreeSet<u32>,
    marks: Wfc3dFillMarks,
}

impl Wfc3dFillLedger {''')
sub(F,'counts: Vec::new(), sent_counts: Vec::new(), marks: Wfc3dFillMarks::default() }','counts: Vec::new(), sent_counts: Vec::new(), recounted: BTreeSet::new(), marks: Wfc3dFillMarks::default() }')
a=files[F].index('    /// 🔢️ Takes the remaining-candidate count of every initialized slot')
b=files[F].index('    fn slot_of(&self, node: u32)')
files[F]=files[F][:a]+'''    /// 🧮️ Records one node the engine reports as changed: its candidate count and, when exactly one is left, its pattern; reports whether its decided value changed.
    pub fn change(&mut self, node: u32, count: u32, pattern: Option<u32>) -> bool {
        if node as usize >= self.slots.len() {
            return false;
        }
        self.recount(node, count);
        let old = self.decided.get(&node).copied();
        let next = pattern.filter(|pattern| (*pattern as usize) < self.tiles.len());
        if old == next {
            return false;
        }
        self.touched.entry(node).or_insert(old);
        match next {
            Some(pattern) => self.decided.insert(node, pattern),
            None => self.decided.remove(&node),
        };
        true
    }

    fn recount(&mut self, node: u32, count: u32) {
        let index = node as usize;
        if index >= self.counts.len() {
            self.counts.resize(index + 1, 1);
        }
        self.counts[index] = count;
        self.recounted.insert(node);
    }

    /// 🖍️ Takes the marks the next tick shows.
    pub fn mark(&mut self, marks: Wfc3dFillMarks) {
        self.marks = marks;
    }

    /// 🔢️ Takes the remaining-candidate count of every listed slot and the marks the next tick shows.
    pub fn observe(&mut self, counts: &[u32], marks: Wfc3dFillMarks) {
        for (node, count) in counts.iter().enumerate() {
            self.recount(node as u32, *count);
        }
        self.mark(marks);
    }

    /// 📋️ The tile of every decided slot: the full list a run builds at its start and at its end.
    pub fn assignments(&self) -> BTreeMap<String, Option<String>> {
        self.decided.iter().filter_map(|(node, pattern)| Some((self.slots.get(*node as usize)?.clone(), Some(self.tile_of(*pattern)?)))).collect()
    }

'''+files[F][b:]
a=files[F].index('        payload.counts = self\n')
b=files[F].index('        payload.active = self.marks.active')
files[F]=files[F][:a]+'''        let recounted = std::mem::take(&mut self.recounted);
        if payload.delta {
            self.sent_counts.resize(self.counts.len(), 1);
            payload.counts = recounted.into_iter().filter(|node| self.counts[*node as usize] != self.sent_counts[*node as usize]).filter_map(|node| Some((self.slot_of(node)?, self.counts[node as usize]))).collect();
            for (slot, count) in self.counts.iter().enumerate().filter(|(slot, count)| self.sent_counts[*slot] != **count).map(|(slot, count)| (slot, *count)).collect::<Vec<_>>() {
                self.sent_counts[slot] = count;
            }
        } else {
            payload.counts = self.counts.iter().enumerate().filter(|(_, count)| **count != 1).filter_map(|(node, count)| Some((self.slot_of(node as u32)?, *count))).collect();
            self.sent_counts.clone_from(&self.counts);
        }
'''+files[F][b:]
# keep delta annotate O(changed)
sub(F,'''            payload.counts = recounted.into_iter().filter(|node| self.counts[*node as usize] != self.sent_counts[*node as usize]).filter_map(|node| Some((self.slot_of(node)?, self.counts[node as usize]))).collect();
            for (slot, count) in self.counts.iter().enumerate().filter(|(slot, count)| self.sent_counts[*slot] != **count).map(|(slot, count)| (slot, *count)).collect::<Vec<_>>() {
                self.sent_counts[slot] = count;
            }''','''            for node in recounted {
                let index = node as usize;
                if self.counts[index] == self.sent_counts[index] {
                    continue;
                }
                self.sent_counts[index] = self.counts[index];
                if let Some(slot) = self.slot_of(node) {
                    payload.counts.insert(slot, self.counts[index]);
                }
            }''')
sub(F,'''            let assignments = self.decided.iter().filter_map(|(node, pattern)| Some((self.slots.get(*node as usize)?.clone(), Some(self.tile_of(*pattern)?)))).collect();
            return self.stamp_key(''','''            let assignments = self.assignments();
            return self.stamp_key(''')

# job
sub(F,'''        let mut flips = Vec::new();
''','''        let mut flips = Vec::new();
        let mut changed = Vec::new();
''')
sub(F,'''            let (observed, _, backtracks) = child.metrics();''','''            child.drain_changed(&mut changed);
            for node in changed.drain(..) {
                let Some(&count) = child.domain_counts().get(node.index()) else { continue };
                let pattern = (count == 1).then(|| child.domain(node).and_then(|domain| domain.first_set()).map(|pattern| pattern.get())).flatten();
                fresh += usize::from(self.ledger.change(node.get(), count, pattern));
            }
            let (observed, _, backtracks) = child.metrics();''')
sub(F,'''                self.backtracks_seen = backtracks;
                fresh += self.ledger.resync(singleton_map(&child, snapshot.slots.len(), tile_ids.len()));
''','''                self.backtracks_seen = backtracks;
''')
sub(F,'''            self.marks.active = None;
            self.ledger.observe(child.domain_counts(), self.marks.clone());''','''            self.marks.active = None;
            self.ledger.mark(self.marks.clone());''')
sub(F,'''        if let FillPhase::Run { child: Some(child), .. } = &self.phase {
            self.ledger.observe(child.domain_counts(), self.marks.clone());
        }
''','''        self.ledger.mark(self.marks.clone());
''')
sub(F,'''    /// 🧯️ Settles the run as failed under `reason`: nothing assigned, the verdict danger, no `SetSolve`.''','''    /// 🧯️ Settles the run as failed under `reason` with the verdict danger; the slots decided so far stay as a preview the user can keep.''')
sub(F,'''        let payload = self.ledger.stamp_key(Wfc3dFillTickPayload { done: true, ..Default::default() });
        let _ = self.writer.step(ToolRunStepKind::Danger, FillRunStage::Complete.index(), reason.code(), None, &[]);
        self.publish(payload, FillRunStage::Complete, ToolRunState::Faulted, Some(reason), Some(FillSettled::Fault))''','''        let assignments = self.ledger.assignments();
        let mut payload = self.ledger.stamp_key(Wfc3dFillTickPayload { assignments, done: true, ..Default::default() });
        payload.source_revision = self.identity.base_revision.to_vec();
        let kept = (!payload.assignments.is_empty()).then(|| (payload.set_solve_mutations(), commit_fill_effect(&payload)));
        let _ = self.writer.step(ToolRunStepKind::Danger, FillRunStage::Complete.index(), reason.code(), None, &[]);
        let run = self.publish(payload, FillRunStage::Complete, ToolRunState::Faulted, Some(reason), Some(FillSettled::Fault));
        if let (Some((mutations, effect)), Some(FillSettled::Fault)) = (kept, &self.settled) {
            self.set_solve = Some(mutations);
            self.port.dispatch(effect);
        }
        run''')
sub(F,'b"wfc3d-fill-payload-capacity".to_vec()','b"wfc-commit-too-large".to_vec()')
a=files[F].index('    /// 📒️ Keeps what this run shows for `keep-preview`')
b=files[F].index('    /// 🖍️ Collects the marks of the unit that just ran')
files[F]=files[F][:a]+'''    /// 📒️ Keeps what this run shows for `keep-preview` and for the next partial collapse of the same revision, one changed slot at a time.
    fn remember_shown(&self, payload: &Wfc3dFillTickPayload) {
        if !matches!(self.phase, FillPhase::Run { .. }) || (payload.done && payload.assignments.is_empty()) {
            return;
        }
        problem::Wfc3dShownAssignments::apply(self.identity.id.app_instance_id, &self.identity.base_revision, payload);
    }

'''+files[F][b:]
sub(F,'self.remember_shown(state);','self.remember_shown(&payload);')
sub(F,'''                            self.ledger.resync(singleton_map(&child, snapshot.slots.len(), tile_ids.len()));
''','''                            self.ledger.resync(singleton_map(&child, snapshot.slots.len(), tile_ids.len()));
                            problem::Wfc3dShownAssignments::set(self.identity.id.app_instance_id, &self.identity.base_revision, self.ledger.assignments().into_iter().filter_map(|(slot, tile)| Some((slot, tile?))).collect());
''')

sub(P,'''    pub fn set(instance: u32, revision: &[u8], assignments: BTreeMap<String, String>) {
        if let Ok(mut shown) = SHOWN.lock() {
            shown.insert(instance, (revision.to_vec(), assignments));
        }
    }''','''    pub fn set(instance: u32, revision: &[u8], assignments: BTreeMap<String, String>) {
        if let Ok(mut shown) = SHOWN.lock() {
            shown.insert(instance, (revision.to_vec(), assignments));
        }
    }

    /// 🎞️ Folds one published tick: a keyframe replaces the record, a delta touches only the slots it names.
    pub fn apply(instance: u32, revision: &[u8], tick: &super::Wfc3dFillTickPayload) {
        let Ok(mut shown) = SHOWN.lock() else { return };
        let entry = shown.entry(instance).or_default();
        if !tick.delta || entry.0 != revision {
            *entry = (revision.to_vec(), BTreeMap::new());
        }
        for slot in &tick.removed {
            entry.1.remove(slot);
        }
        for (slot, tile) in &tick.assignments {
            match tile {
                Some(tile) => entry.1.insert(slot.clone(), tile.clone()),
                None => entry.1.remove(slot),
            };
        }
    }''')

# notices
load(G)
sub(G,'static NOTICES: std::sync::LazyLock<[(&str, LocalizedLabel); 10]>','static NOTICES: std::sync::LazyLock<Vec<(&str, LocalizedLabel)>>')
g=files[G]
start=g.index('            [\n            ("wfc3d.tile.unknown-pin"'); end=g.index('            ]\n        });\n        &*NOTICES',start)
body=g[start:end].replace('            [\n','            let mut notices = vec![\n',1)
files[G]=g[:start]+body+'            ];\n            notices.extend(crate::editor::wfc3d::modes::edit::tools::fill::WFC_3D_REFUSALS.iter().map(|refusal| (refusal.notice, refusal.label())));\n            notices\n        });\n        &*NOTICES'+g[end+len('            ]\n        });\n        &*NOTICES'):]

# budgets
sub(IS,'pub(crate) const MAX_WFC3D_OUTPUT_BYTES: usize = 1 << 20;','''pub(crate) const MAX_WFC3D_OUTPUT_BYTES: usize = 1 << 23;''')
sub(IS,'''pub(crate) const HEADLESS_STEP_BUDGET_US: u64 = 250_000;''','''pub(crate) const HEADLESS_STEP_BUDGET_US: u64 = 250_000;

/// 📏️ The lifetime a headless solve of one document may spend, from its slots times its tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wfc3dHeadlessBudget {
    pub fuel: u64,
    pub items: usize,
    pub bytes: usize,
    pub microseconds: u64,
}

impl Wfc3dHeadlessBudget {
    pub fn of(slots: usize, tiles: usize) -> Self {
        let cells = slots.max(1).saturating_mul(tiles.max(1));
        Self {
            fuel: 100_000_000 + 256 * cells as u64,
            items: 16_000_000 + 64 * cells,
            bytes: (1usize << 30).max(cells.saturating_mul(256)),
            microseconds: 60_000_000 + 16 * cells as u64,
        }
    }
}''')
sub(FS,'''    let job = Wfc3dInferenceJob::new(operation,''','''    let budget = Wfc3dHeadlessBudget::of(snapshot.slots.len(), snapshot.tiles.len());
    let job = Wfc3dInferenceJob::new(operation,''')
sub(FS,'retained_stock: semio_framework_job::RetainedCloneGrant { maximum_items: 16_000_000, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 256 },','retained_stock: semio_framework_job::RetainedCloneGrant { maximum_items: budget.items, maximum_copy_bytes: budget.bytes, maximum_capacity_bytes: budget.bytes, maximum_release_bytes: budget.bytes, maximum_depth: 256 },')
sub(FS,'lifetime_fuel: 100_000_000, lifetime_budget_us: 60_000_000,','lifetime_fuel: budget.fuel, lifetime_budget_us: budget.microseconds,')
load(JC)
sub(JC,'            || snapshot.slots.len() > MAX_WFC3D_SLOTS\n','''            || snapshot.slots.len() > MAX_WFC3D_SLOTS
            || snapshot.slots.iter().map(|slot| slot.id.len() + snapshot.tiles.iter().map(|tile| tile.id.len()).max().unwrap_or(0) + 8).sum::<usize>() > MAX_WFC3D_OUTPUT_BYTES
''')

# fixture, oracle, rust tests
fixture={"refusals":{c:{"notice":n,"en":e,"de":d} for c,n,e,d in R},
 "ledger":{"slots":10000,"tiles":["a","b"],"changes":[{"node":3,"count":1,"pattern":0},{"node":9000,"count":1,"pattern":1},{"node":17,"count":1,"pattern":0},{"node":9000,"count":2,"pattern":None}],"expect":{"assignments":{"slot-3":"a","slot-17":"a"},"counts":{"slot-9000":2},"removed":[]}},
 "budgets":[{"slots":1,"tiles":1,"fuel":100000256,"items":16000064,"bytes":1073741824,"microseconds":60000016},{"slots":65536,"tiles":256,"fuel":4394967296,"items":1089741824,"bytes":4294967296,"microseconds":328435456}]}
FX=FD+'/🧪️tests/🧫️fixtures/📏️large-documents.json'
files[FX]=json.dumps(fixture,indent=2,ensure_ascii=False)+'\n'
TS=FD+'/🧪️tests/📏️large-documents/🟦️.ts'
rel=os.path.relpath('✏️s/🔌️plugins/🀄️wfc/⚙️engine/💼️job',os.path.dirname(TS))
files[TS]='''// 📏️ An independent reading of the large-document vector: every engine stop code has both texts, a tick lists only what changed and the headless budget follows slots times tiles.

import { describe, expect, it } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import law from "../🧫️fixtures/📏️large-documents.json";

const engine = join(import.meta.dir, "'''+rel+'''");

const sources = readdirSync(engine, { withFileTypes: true })
  .filter((entry) => entry.isDirectory())
  .flatMap((entry) => readdirSync(join(engine, entry.name)).filter((name) => name.endsWith(".rs")).map((name) => readFileSync(join(engine, entry.name, name), "utf8")));

describe("wfc3d large documents", () => {
  it("has an English and a German text for every engine stop code", () => {
    const codes = new Set(sources.flatMap((source) => [...source.matchAll(/"(wfc-[a-z-]+)"/g)].map((match) => match[1]!)));
    expect(codes.size).toBeGreaterThan(20);
    const refusals: Record<string, { notice: string; en: string; de: string }> = law.refusals;
    for (const code of codes) {
      expect(refusals[code]?.en, code).toBeTruthy();
      expect(refusals[code]?.de, code).toBeTruthy();
    }
    for (const [code, refusal] of Object.entries(refusals)) expect(refusal.notice, code).toMatch(/^[a-z][a-z0-9-]*(\\.[a-z][a-z0-9-]*){2,}$/);
    expect(new Set(Object.values(refusals).map((refusal) => refusal.notice)).size).toBe(Object.keys(refusals).length);
  });

  it("lists only the changed slots in a tick", () => {
    const decided = new Map<number, number>();
    const counts = new Map<number, number>();
    for (const change of law.ledger.changes) {
      counts.set(change.node, change.count);
      if (change.pattern === null) decided.delete(change.node);
      else decided.set(change.node, change.pattern);
    }
    expect(Object.fromEntries([...decided].map(([node, pattern]) => [`slot-${node}`, law.ledger.tiles[pattern]]))).toEqual(law.ledger.expect.assignments);
    expect(Object.fromEntries([...counts].filter(([, count]) => count !== 1).map(([node, count]) => [`slot-${node}`, count]))).toEqual(law.ledger.expect.counts);
  });

  it("derives the headless budget from slots times tiles", () => {
    for (const { slots, tiles, ...expected } of law.budgets) {
      const cells = Math.max(slots, 1) * Math.max(tiles, 1);
      expect({ fuel: 100_000_000 + 256 * cells, items: 16_000_000 + 64 * cells, bytes: Math.max(2 ** 30, cells * 256), microseconds: 60_000_000 + 16 * cells }).toEqual(expected);
    }
  });
});
'''
load(T)
files[T]=files[T].rstrip('\n')+'''

static LARGE_VECTOR: std::sync::LazyLock<serde_json::Value> = std::sync::LazyLock::new(|| serde_json::from_str(include_str!("../🧫️fixtures/📏️large-documents.json")).expect("the large-document vector parses"));

#[test]
fn every_refusal_has_the_texts_of_the_vector() {
    let law = LARGE_VECTOR["refusals"].as_object().unwrap();
    assert_eq!(WFC_3D_REFUSALS.len(), law.len());
    for refusal in WFC_3D_REFUSALS {
        let expect = &law[refusal.code];
        assert_eq!((expect["notice"].as_str(), expect["en"].as_str(), expect["de"].as_str()), (Some(refusal.notice), Some(refusal.en), Some(refusal.de)), "{}", refusal.code);
    }
}

#[test]
fn a_tick_on_a_large_grid_lists_only_the_changed_slots() {
    let law = &LARGE_VECTOR["ledger"];
    let slots = (0..law["slots"].as_u64().unwrap()).map(|index| format!("slot-{index}")).collect();
    let mut ledger = Wfc3dFillLedger::new(slots, strings(&law["tiles"]), 1, KEYFRAME_INTERVAL);
    ledger.next_tick(false, false);
    for change in law["changes"].as_array().unwrap() {
        ledger.change(change["node"].as_u64().unwrap() as u32, change["count"].as_u64().unwrap() as u32, change["pattern"].as_u64().map(|pattern| pattern as u32));
    }
    let tick = ledger.next_tick(false, false);
    assert!(tick.delta);
    assert_eq!(serde_json::json!(tick.assignments), law["expect"]["assignments"]);
    assert_eq!(serde_json::json!(tick.counts), law["expect"]["counts"]);
    assert_eq!(serde_json::json!(tick.removed), law["expect"]["removed"]);
}

#[test]
fn the_headless_budget_follows_the_document() {
    for case in LARGE_VECTOR["budgets"].as_array().unwrap() {
        let budget = crate::inferences::Wfc3dHeadlessBudget::of(case["slots"].as_u64().unwrap() as usize, case["tiles"].as_u64().unwrap() as usize);
        assert_eq!((budget.fuel, budget.items as u64, budget.bytes as u64, budget.microseconds), (case["fuel"].as_u64().unwrap(), case["items"].as_u64().unwrap(), case["bytes"].as_u64().unwrap(), case["microseconds"].as_u64().unwrap()));
    }
}

/// 🧯️ A run that gives up on its backtrack budget keeps the slots it had decided.
#[test]
fn a_run_out_of_backtracks_keeps_its_partial_result() {
    use crate::schema::snapshot::{GraphRule, Slot3d, SlotEdge, Tile, Wfc3dSolver};
    let snapshot = Arc::new(crate::Wfc3dSnapshot {
        tiles: ["a", "b"].map(|id| Tile { id: id.into(), weight: 1.0, ..Default::default() }).to_vec(),
        slots: (0..4).map(|index| Slot3d { id: format!("s{index}"), width: 1.0, height: 1.0, depth: 1.0, pinned_tile_id: (index == 0).then(|| "a".into()), ..Default::default() }).collect(),
        edges: (0..3).map(|index| SlotEdge { id: format!("e{index}"), from_slot_id: format!("s{}", 1 + index), to_slot_id: format!("s{}", 1 + (index + 1) % 3), relation: "beside".into() }).collect(),
        rules: vec![GraphRule { id: "r".into(), tile_a_id: "a".into(), tile_b_id: "b".into(), relation: None, allowed: true }],
        solver: Wfc3dSolver { max_backtracks: Some(0), ..Default::default() },
        ..Default::default()
    });
    let port = ToolRunJobPort::default();
    let own = ToolRunIdentity::new(ToolRunId { app_instance_id: 90_007, run: 1 }, [7; 32]);
    let mut job = Wfc3dFillRunJob::new(own, snapshot, port.clone());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let last = (0..500_000).find_map(|_| tick_payload(drive_once(&mut job, &mut driver, 64)).filter(|payload| payload.done)).expect("the run ends");
    assert_eq!(last.assignments.get("s0"), Some(&Some("a".to_string())));
    assert!(port.has_effects() && job.take_set_solve().is_some());
    driver.close(&mut job);
}
'''

MIRROR=[FX,TS]
exec(open('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️19/DEV-WFC-WORKING-FOR-ALL-ARTIFACT-EDITORS/wfc3d-large-documents-parts.py').read())
# emit patch
import difflib
out=[]
for p,new in files.items():
    old=open(p).read() if os.path.exists(p) else None
    if old==new: continue
    a_=old.splitlines(True) if old is not None else []
    d=list(difflib.unified_diff(a_,new.splitlines(True),'a/'+p if old is not None else '/dev/null','b/'+p))
    for line in d:
        out.append(line if line.endswith('\n') else line+'\n\\ No newline at end of file\n')
TD=glob.glob('.🧬semio/🦑*/🎫*/🎆*26/🌙*11/☀*19/DEV-WFC-WORKING-FOR-ALL-ARTIFACT-EDITORS')[0]
open(TD+'/wfc3d-large-documents.patch','w').write(''.join(out))
# oracle dry run in a throwaway mirror
for p in MIRROR:
    os.makedirs(os.path.dirname(W+'/'+p),exist_ok=True); open(W+'/'+p,'w').write(files[p])
os.makedirs(os.path.dirname(W+'/✏️s/🔌️plugins/🀄️wfc/⚙️engine/x'),exist_ok=True)
shutil.copytree('✏️s/🔌️plugins/🀄️wfc/⚙️engine/💼️job',W+'/✏️s/🔌️plugins/🀄️wfc/⚙️engine/💼️job')
open(W+'/ts.txt','w').write(W+'/'+TS)
print(TD+'/wfc3d-large-documents.patch',len(out),[p.split('/')[-3:] for p in files])
