//! 🔮️ The live result of a tool's commit: per window one slot with the edit that is wanted, the one being computed and the
//! last one finished. An input command only says what it wants; the edit advances in slices of about two milliseconds, one
//! short command each, so no pointer move waits for the kernel. A commit takes the finished edit from here, so what was shown
//! is what gets built. A key names the scene revision, the tool and the commit's own evaluated parameters. `window` names a
//! window together with its document, so that two open documents never share a slot.
//! @see [`super::edits`]

use super::edits::{Edit, EditJob, EditProgress, EditRequest, SceneSource};
use super::{at_end, can_commit, compiled_by_id, evaluate_expr, CadEngagementScratch, CommitRefusal, CommitScene};
use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_interaction_spec::{DefinitionPass, DisplayItemSpec, ExprEnv};
use semio_s_artifact_cad_cad_model::geometry::CadObjectName;
use semio_ui_locale::{Locale, Terminology};
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex, OnceLock};

type Outcome = Result<Edit, CommitRefusal>;

/// ⏱️ How long one slice works before it hands the turn back, microseconds.
const SLICE_US: u64 = 2_000;
/// 👣️ How many steps one slice runs at most where the clock does not answer.
const SLICE_STEPS: usize = 64;
/// 🗄️ How many windows keep a slot; the one unused for longest gives way.
const SLOTS: usize = 16;
/// 📶️ In how many parts the progress of an edit is reported.
const PROGRESS_PARTS: usize = 20;

/// 📨️ The edit a window wants to see.
struct Wanted {
    key: u64,
    request: EditRequest,
    typology: String,
    name: CadObjectName,
}

/// 🏁️ A finished edit with the record its display reads.
#[derive(Debug)]
struct Finished {
    key: u64,
    outcome: Outcome,
    record: DslValue,
}

#[derive(Default)]
struct Slot {
    wanted: Option<Wanted>,
    /// 🧮️ The request the held job and shapes belong to.
    request: Option<EditRequest>,
    /// 🌍️ The scene revision the held job reads its operands from.
    revision: Option<u64>,
    job: Option<(u64, EditJob)>,
    /// 📶️ The last phase and bucket that triggered a refresh of the tool status.
    reported: Option<EditProgress>,
    /// 🕰️ When the slot was last used, counted in uses.
    used: u64,
    finished: Option<Arc<Finished>>,
    /// 🖼️ The last edit that produced a shape, still drawn while the next one computes.
    shown: Option<Arc<Finished>>,
    /// 🐇️ Whether a hop is on its way, so that one window never has two.
    hopping: bool,
    /// 🎯️ Whether the tool was committed and waits for its result.
    armed: bool,
}

fn slots() -> &'static Mutex<HashMap<String, Slot>> {
    static SLOTS: OnceLock<Mutex<HashMap<String, Slot>>> = OnceLock::new();
    SLOTS.get_or_init(Default::default)
}

fn with_slot<R>(window: &str, read: impl FnOnce(&mut Slot) -> R) -> Option<R> {
    let mut slots = slots().lock().ok()?;
    if slots.len() >= SLOTS && !slots.contains_key(window) {
        let oldest = slots.iter().min_by_key(|(_, slot)| slot.used).map(|(key, _)| key.clone());
        oldest.and_then(|key| slots.remove(&key));
    }
    let used = slots.values().map(|slot| slot.used).max().unwrap_or(0) + 1;
    let slot = slots.entry(window.to_string()).or_default();
    slot.used = used;
    Some(read(slot))
}

/// 🔮️ What a session knows of its commit's result: held beside its persisted state, never serialised, never part of its identity.
#[derive(Clone, Debug, Default)]
pub struct AttachedResult {
    window: Option<Arc<str>>,
    view: Option<Arc<View>>,
}

#[derive(Debug)]
struct View {
    key: u64,
    finished: Option<Arc<Finished>>,
    shown: Option<Arc<Finished>>,
    record: DslValue,
}

impl PartialEq for AttachedResult {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl AttachedResult {
    /// 🎯️ The finished edit `key` names, for the commit.
    pub(super) fn outcome(&self, key: u64) -> Option<Outcome> {
        self.view.as_ref()?.finished.as_ref().filter(|finished| finished.key == key).map(|finished| finished.outcome.clone())
    }

    /// ⛔️ Why the current requested edit was refused.
    pub(super) fn refusal(&self) -> Option<&CommitRefusal> {
        self.view.as_ref()?.finished.as_ref()?.outcome.as_ref().err()
    }

    /// 🏷️ The value of the path root `result`.
    pub fn record(&self) -> Option<&DslValue> {
        self.view.as_ref().map(|view| &view.record)
    }

    /// 〰️ The edges to draw, and whether they are of an earlier request while the current one computes.
    pub(super) fn lines(&self) -> Option<(&[[[f64; 3]; 2]], bool)> {
        let view = self.view.as_ref()?;
        let shown = view.finished.as_ref().or(view.shown.as_ref())?;
        let edit = shown.outcome.as_ref().ok()?;
        Some((edit.lines.as_slice(), shown.key != view.key))
    }

    /// 🌫️ The objects the shown edit consumes; the view draws them faded.
    pub fn consumed(&self) -> &[String] {
        let shown = self.view.as_ref().and_then(|view| view.finished.as_ref().or(view.shown.as_ref()));
        shown.and_then(|shown| shown.outcome.as_ref().ok()).map_or(&[], |edit| edit.replacement.consumed.as_slice())
    }
}

/// 🔑️ The key of the edit `action` with `params` against the session's scene revision.
pub(super) fn key(session: &CadEngagementScratch, action: &str, params: &HashMap<String, DslValue>) -> u64 {
    let mut hasher = DefaultHasher::new();
    let mut named: Vec<(&String, String)> = params.iter().map(|(name, value)| (name, semio_framework_pack_json::to_json_string(value))).collect();
    named.sort();
    (session.scene.0.as_ref().map(|index| index.revision()), &session.interaction_id, action, named).hash(&mut hasher);
    hasher.finish()
}

/// 📨️ The edit the session's commit would run now, where its tool shows a result.
fn wanted(session: &CadEngagementScratch) -> Option<Wanted> {
    let compiled = compiled_by_id(&session.interaction_id)?;
    let shown = compiled.display(&session.state).iter().any(|item| matches!(item, DisplayItemSpec::Result { .. }));
    if !shown && !can_commit(session) {
        return None;
    }
    let spec = compiled.spec;
    let pass = DefinitionPass::new(&spec.definitions);
    let env = ExprEnv { context: &session.context.0, event: None, definitions: Some(&pass), result: None };
    let params: HashMap<String, DslValue> = spec.commit.operation.params.iter().map(|(name, value)| (name.clone(), evaluate_expr(value, &env, &HashMap::new()))).collect();
    let action = spec.commit.operation.action.as_str();
    Some(Wanted {
        key: key(session, action, &params),
        request: EditRequest::read(action, &params)?,
        typology: spec.produces.typology.clone().unwrap_or_else(|| format!("spatial.shape.{}", spec.id)),
        name: CadObjectName::Interaction { interaction_id: spec.id.clone(), ordinal: 1, part: None },
    })
}

/// 🙋️ Tells the slot of `window` what its session wants to see now. No kernel call. A changed size lets the running edit
/// finish, so that dragging keeps showing results; a changed scene drops the running edit, changed operands also everything
/// of the earlier ones. Only a tool still waiting in its final state keeps its commit pending.
pub fn want(window: &str, session: Option<&CadEngagementScratch>) {
    let Some((session, next)) = session.and_then(|session| Some((session, wanted(session)?))) else { return forget(window) };
    let (revision, waiting) = (session.scene.0.as_ref().map(|index| index.revision()), at_end(session));
    with_slot(window, |slot| {
        slot.armed &= waiting;
        if slot.revision != revision {
            (slot.job, slot.revision) = (None, revision);
        }
        if !slot.request.as_ref().is_some_and(|request| request.same_operands(&next.request)) {
            (slot.job, slot.shown, slot.armed) = (None, None, false);
        }
        slot.request = Some(next.request.clone());
        if slot.finished.as_ref().is_some_and(|finished| finished.key == next.key) {
            slot.wanted = None;
            return;
        }
        slot.finished = None;
        slot.wanted = Some(next);
    });
}

/// 🐇️ Whether a hop has to be sent for `window`: work remains and none is on its way. The caller sends it.
pub fn take_hop(window: &str) -> bool {
    slots().lock().ok().as_mut().and_then(|slots| slots.get_mut(window)).is_some_and(|slot| (slot.wanted.is_some() || slot.job.is_some()) && !std::mem::replace(&mut slot.hopping, true))
}

/// 📶️ Whether the running edit of `window` got visibly further since the last answer.
pub fn progressed(window: &str) -> bool {
    slots().lock().ok().as_mut().and_then(|slots| slots.get_mut(window)).is_some_and(|slot| {
        let part = |done: usize, total| done.saturating_mul(PROGRESS_PARTS).checked_div(total).unwrap_or_default();
        let bucket = slot.job.as_ref().and_then(|(_, job)| job.progress()).map(|progress| match progress {
            EditProgress::Kernel { done, total } => EditProgress::Kernel { done: part(done, total), total: PROGRESS_PARTS },
            EditProgress::LoadingSolids { done, total } => EditProgress::LoadingSolids { done: part(done, total), total },
        });
        std::mem::replace(&mut slot.reported, bucket) != bucket
    })
}

/// 🛬️ The hop of `window` arrived.
pub fn landed(window: &str) {
    if let Some(slot) = slots().lock().ok().as_mut().and_then(|slots| slots.get_mut(window)) {
        slot.hopping = false;
    }
}

/// 🧹️ Drops everything `window` computes and holds: the tool ended, changed or was cancelled.
pub fn forget(window: &str) {
    if let Ok(mut slots) = slots().lock() {
        slots.remove(window);
    }
}

/// 🚦️ What one slice left behind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slice {
    /// 🐇️ Work remains: send the next hop.
    Working,
    /// 🏁️ The wanted edit is finished or refused; `armed` when a commit waits for it.
    Settled { armed: bool },
    /// 💤️ Nothing is wanted any more.
    Idle,
}

/// ⏱️ Advances the wanted edit of `window` by one slice. `scene` is built only when the edit asks for its operands. The slot
/// is free while the kernel works; a window that was forgotten meanwhile gets nothing back.
pub fn run_slice(window: &str, scene: &dyn Fn() -> Arc<CommitScene>, next_id: &impl Fn(&str) -> String) -> Slice {
    let held = |slots: &mut HashMap<String, Slot>| {
        let slot = slots.get_mut(window)?;
        slot.job.take().or_else(|| slot.wanted.as_ref().map(|wanted| (wanted.key, EditJob::new(wanted.request.clone(), &wanted.typology, &wanted.name))))
    };
    let Some((key, mut job)) = slots().lock().ok().and_then(|mut slots| held(&mut slots)) else { return Slice::Idle };
    let source = SceneSource::lazy(scene);
    let started = semio_framework_job::default_now_us();
    let mut outcome = None;
    for step in 1usize.. {
        match job.step(&source, next_id) {
            Ok(None) => {}
            Ok(Some(edit)) => outcome = Some(Ok(edit)),
            Err(refusal) => outcome = Some(Err(refusal)),
        }
        let spent = match started.zip(semio_framework_job::default_now_us()) {
            Some((started, now)) => now.saturating_sub(started) >= SLICE_US,
            None => step >= SLICE_STEPS,
        };
        if outcome.is_some() || spent {
            break;
        }
    }
    let Ok(mut slots) = slots().lock() else { return Slice::Idle };
    let Some(slot) = slots.get_mut(window) else { return Slice::Idle };
    let Some(outcome) = outcome else {
        slot.job.get_or_insert((key, job));
        return Slice::Working;
    };
    let finished = Arc::new(Finished { key, record: record(&outcome), outcome });
    if finished.outcome.is_ok() {
        slot.shown = Some(Arc::clone(&finished));
    }
    if slot.wanted.as_ref().is_none_or(|wanted| wanted.key != key) {
        return if slot.wanted.is_some() { Slice::Working } else { Slice::Idle };
    }
    slot.wanted = None;
    slot.finished = Some(finished);
    Slice::Settled { armed: std::mem::take(&mut slot.armed) }
}

/// 🧷️ Gives `session`, whose scene is attached, what `window` knows about the result of its commit.
pub fn attach(session: &mut CadEngagementScratch, window: &str) {
    let view = wanted(session).and_then(|wanted| {
        with_slot(window, |slot| {
            let finished = slot.finished.clone().filter(|finished| finished.key == wanted.key);
            let record = finished.as_ref().map_or_else(|| computing(slot.job.as_ref().and_then(|(_, job)| job.progress())), |finished| finished.record.clone());
            Arc::new(View { key: wanted.key, finished, shown: slot.shown.clone(), record })
        })
    });
    session.result = AttachedResult { window: Some(window.into()), view };
}

/// 🎯️ Readies the commit of `session`: takes the finished edit, or works on it for one slice. `false` when it is not finished
/// even then; the tool stays committed and its window commits it with the hop that finishes the edit. A commit asked for
/// again while it waits sends a new hop, so that one lost on the way never strands it. A session no window shows commits at
/// once.
pub fn settle(session: &mut CadEngagementScratch, scene: &dyn Fn() -> Arc<CommitScene>, next_id: &impl Fn(&str) -> String) -> bool {
    let Some(window) = session.result.window.clone() else { return true };
    let Some(target) = wanted(session) else { return true };
    want(&window, Some(session));
    attach(session, &window);
    if session.result.outcome(target.key).is_none() {
        while run_slice(&window, scene, next_id) == Slice::Working {
            if with_slot(&window, |slot| slot.job.is_some()).unwrap_or(false) {
                break;
            }
        }
        attach(session, &window);
    }
    let finished = session.result.outcome(target.key).is_some();
    if !finished {
        with_slot(&window, |slot| {
            slot.hopping &= !slot.armed;
            slot.armed = true;
        });
    }
    finished
}

fn computing(progress: Option<EditProgress>) -> DslValue {
    let share = match progress {
        Some(EditProgress::Kernel { done, total }) if total > 0 => done as f64 / total as f64,
        _ => 0.0,
    };
    let mut fields = vec![("status".to_string(), DslValue::String("computing".into())), ("progress".to_string(), DslValue::float(share))];
    if let Some(EditProgress::LoadingSolids { done, total }) = progress {
        fields.extend([("solidsLoaded".to_string(), DslValue::uint(done as u64)), ("solidCount".to_string(), DslValue::uint(total as u64))]);
    }
    DslValue::object(fields)
}

/// 🏷️ The value of `result` for a finished edit: its status, its measures or the reason it is refused.
fn record(outcome: &Outcome) -> DslValue {
    let mut fields = Vec::new();
    match outcome {
        Ok(edit) => {
            fields.push(("status".to_string(), DslValue::String("ready".into())));
            fields.extend(edit.figures.iter().map(|(name, value)| (name.to_string(), DslValue::float(*value))));
        }
        Err(refusal) => {
            let text = |locale| DslValue::String(refusal.text(Terminology::Native, locale));
            fields.push(("status".to_string(), DslValue::String("refused".into())));
            fields.push(("refused".to_string(), DslValue::String(refusal.reason.code().into())));
            fields.push(("reason".to_string(), DslValue::object([("en".to_string(), text(Locale::En)), ("de".to_string(), text(Locale::De))])));
        }
    }
    DslValue::object(fields)
}
