//! 🛰️ Long commands: once a command is answered and its operation still runs, the request returns and the pool drives the
//! operation itself, one turn at a time between the requests of its queue. What those turns publish waits for the shell to
//! take it, so progress shows while the operation runs and a cancel reaches the guest between two turns. A command that
//! settles within [`INLINE_SETTLE_SLICE`] never leaves its request.

use super::*;
use std::collections::VecDeque;
use super::publication_barrier::{PublicationLease, PublicationStore};

#[allow(dead_code)]
#[path = "range-escrow.rs"]
mod range_escrow;
#[allow(dead_code)]
#[path = "range-turn-resident.rs"]
mod range_turn_resident;

/// ⏱️ How long a request settles its command before the rest runs in the background.
pub const INLINE_SETTLE_SLICE: std::time::Duration = std::time::Duration::from_millis(50);
const PUBLISHED_FRAMES_MAXIMUM: usize = 256;

/// 🎫️ One exact retained terminal page with its mounted handoff.
pub struct RetainedTerminalPage {
    page: semio_renderer_wgpu_kernel_protocol::TypedOperationResultPage,
    witness: super::operation_custody::RetainedTerminalWitness,
}

impl RetainedTerminalPage {
    /// 📄️ Returns the unchanged page captured with this handoff.
    pub fn page(&self) -> &semio_renderer_wgpu_kernel_protocol::TypedOperationResultPage { &self.page }

    /// 🎯️ Rechecks the original activation and the exact captured token.
    pub fn matches(&self, owner: &std::sync::Arc<()>) -> bool { self.witness.matches(owner, self.page.token) }
}

impl std::fmt::Debug for RetainedTerminalPage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { out.debug_struct("RetainedTerminalPage").field("token", &self.page.token).finish_non_exhaustive() }
}

/// 📬️ What an instance's background turns published since the last take. `resync` says frames were dropped before these,
/// because nobody took them in time.
#[derive(Default)]
pub struct BackgroundPublication {
    pub frames: Vec<protocol::AppFrame>,
    pub typed_results: Vec<semio_renderer_wgpu_kernel_protocol::TypedOperationResultPage>,
    pub retained_handoffs: Vec<RetainedTerminalPage>,
    pub effects: Vec<Effect>,
    pub fault: Option<String>,
    pub resync: bool,
}

/// 🧵️ The turns an instance still owes.
#[derive(Default)]
pub struct BackgroundSettle {
    pub owed: VecDeque<Vec<Event>>,
    quiet: usize,
}

type QueryPublications = PublicationStore<BackgroundPublication, Result<ExchangeOutcome, ProgramFault>>;
static PUBLICATIONS: std::sync::LazyLock<std::sync::Arc<Mutex<QueryPublications>>> = std::sync::LazyLock::new(Default::default);

fn publications() -> std::sync::MutexGuard<'static, PublicationStore<BackgroundPublication, Result<ExchangeOutcome, ProgramFault>>> {
    PUBLICATIONS.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// 🎫 Reserves the exact publication position on the pool thread before a query turn.
pub(super) fn reserve_query_publication(instance: u32) -> bool {
    publications().reserve_if(instance, |older| older.frames.is_empty() && older.typed_results.is_empty() && older.retained_handoffs.is_empty() && older.effects.is_empty() && older.fault.is_none() && !older.resync)
}

/// ⏳ Holds same-turn completion frames inside the admitted query outcome.
pub(super) fn query_publication_awaiting(instance: u32) -> bool {
    publications().awaiting(instance)
}

fn capture_operation_terminals(instance: u32, pages: &[semio_renderer_wgpu_kernel_protocol::TypedOperationResultPage]) {
    for page in pages {
        if page.token.receiver == instance && super::operation_custody::terminal_lane(page.lane) {
            super::operation_custody::terminal(instance, page.token.operation, page.token.generation);
        }
    }
}

fn capture_background_terminals(instance: u32, pages: &[semio_renderer_wgpu_kernel_protocol::TypedOperationResultPage]) -> Vec<RetainedTerminalPage> {
    if pages.len() > PUBLISHED_FRAMES_MAXIMUM {
        capture_operation_terminals(instance, pages);
        super::operation_custody::refuse(instance);
        return Vec::new();
    }
    let mut retained = Vec::new();
    for page in pages {
        if page.token.receiver != instance { continue; }
        if page.lane == 9 {
            if let Some(witness) = super::operation_custody::retained_terminal(page.token) { retained.push(RetainedTerminalPage { page: page.clone(), witness }); }
        } else if super::operation_custody::terminal_lane(page.lane) {
            super::operation_custody::terminal(instance, page.token.operation, page.token.generation);
        }
    }
    retained
}

/// 📥 Retains the complete query result until the owner applies it.
pub(super) fn complete_query_publication(instance: u32, result: Result<ExchangeOutcome, ProgramFault>) -> Result<(), Result<ExchangeOutcome, ProgramFault>> {
    match &result {
        Ok(outcome) => capture_operation_terminals(instance, &outcome.typed_results),
        Err(_) => super::operation_custody::refuse(instance),
    }
    let completed = publications().complete(instance, result);
    if completed.is_ok() { semio_renderer_wgpu_host_base::wake_host(); }
    completed
}

/// 📬 Leases a complete query publication without opening its later-work barrier.
pub fn take_query_publication(instance: u32) -> Option<PublicationLease<BackgroundPublication, Result<ExchangeOutcome, ProgramFault>>> {
    PublicationLease::take(std::sync::Arc::clone(&PUBLICATIONS), instance, semio_renderer_wgpu_host_base::wake_host)
}

/// 🎫️ Holds an instance's background drain until the Shell has applied its publication.
pub struct BackgroundCheckout {
    instance: u32,
    generation: u64,
    query_fence: std::sync::OnceLock<std::sync::Arc<std::sync::atomic::AtomicBool>>,
}

/// 🚧️ Becomes ready only after its exact originating background checkout is returned.
pub struct BackgroundQueryFence {
    instance: u32,
    returned: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl BackgroundQueryFence {
    /// 🔓️ Checks that this exact drain was acknowledged for the requested instance.
    pub fn ready_for(&self, instance: u32) -> bool {
        self.instance == instance && self.returned.load(std::sync::atomic::Ordering::Acquire)
    }
}

impl BackgroundCheckout {
    /// 🪪️ Checks whether this checkout belongs to the mounted instance.
    pub fn owns_instance(&self, instance: u32) -> bool { self.instance == instance }

    /// 🧷️ Captures a query fence while this exact background drain is still held.
    pub fn query_fence(&self, instance: u32) -> Option<BackgroundQueryFence> {
        if self.instance != instance || !publications().background_held(instance, self.generation) {
            return None;
        }
        let returned = self.query_fence.get_or_init(Default::default);
        Some(BackgroundQueryFence { instance, returned: std::sync::Arc::clone(returned) })
    }

    /// ✅️ Releases the exact checkout after the Shell finishes applying its work.
    pub fn finish(self) -> bool {
        let finished = publications().finish_background(self.instance, self.generation);
        if finished {
            if let Some(returned) = self.query_fence.get() {
                returned.store(true, std::sync::atomic::Ordering::Release);
            }
            semio_renderer_wgpu_host_base::wake_host();
        }
        finished
    }
}

/// 🪢️ Holds query admission behind the exact Shell drain, including its async steps.
pub fn begin_background_checkout(instance: u32) -> Option<BackgroundCheckout> {
    let generation = publications().start_background(instance)?;
    Some(BackgroundCheckout { instance, generation, query_fence: Default::default() })
}

pub fn take_background_publication(instance: u32, checkout: &BackgroundCheckout) -> Option<BackgroundPublication> {
    let mut store = publications();
    if checkout.instance != instance || !store.background_held(instance, checkout.generation) { return None; }
    store.take_background(instance)
}

fn publish(instance: u32, frames: Vec<protocol::AppFrame>, typed_results: Vec<semio_renderer_wgpu_kernel_protocol::TypedOperationResultPage>, effects: Vec<Effect>, fault: Option<String>) {
    if frames.is_empty() && typed_results.is_empty() && effects.is_empty() && fault.is_none() {
        return;
    }
    let retained_handoffs = capture_background_terminals(instance, &typed_results);
    if fault.is_some() { super::operation_custody::refuse(instance); }
    {
        let mut held = publications();
        let publication = held.publication_mut(instance);
        publication.frames.extend(frames);
        publication.typed_results.extend(typed_results);
        publication.retained_handoffs.extend(retained_handoffs);
        if publication.typed_results.len() > PUBLISHED_FRAMES_MAXIMUM {
            let excess = publication.typed_results.len() - PUBLISHED_FRAMES_MAXIMUM;
            publication.typed_results.drain(..excess);
            publication.resync = true;
            super::operation_custody::refuse(instance);
            publication.retained_handoffs.clear();
        }
        publication.effects.extend(effects);
        if fault.is_some() { publication.retained_handoffs.clear(); }
        publication.fault = fault.or(publication.fault.take());
        if publication.frames.len() > PUBLISHED_FRAMES_MAXIMUM {
            let excess = publication.frames.len() - PUBLISHED_FRAMES_MAXIMUM;
            publication.frames.drain(..excess);
            publication.resync = true;
        }
    }
    semio_renderer_wgpu_host_base::wake_host();
}

/// 🏁️ Publishes the completions of typed operations a request's turns carried: no reply of that request names them.
pub(super) fn publish_completions(instance: u32, frames: &mut Vec<protocol::AppFrame>) {
    let (completed, kept): (Vec<_>, Vec<_>) = std::mem::take(frames).into_iter().partition(|frame| matches!(frame, protocol::AppFrame::OperationCompleted { .. }));
    *frames = kept;
    publish(instance, completed, Vec::new(), Vec::new(), None);
}

/// 📨️ Whether `frame` answers a request whose work may still run: a command (reserved verbs included), a media export or a
/// document archive load.
fn answers_long_work(frame: &protocol::AppFrame) -> bool {
    match frame {
        protocol::AppFrame::Invocation { in_reply_to, .. } | protocol::AppFrame::MediaExportSubmitted { in_reply_to, .. } | protocol::AppFrame::MediaExportStatus { in_reply_to, .. } | protocol::AppFrame::DocumentArchiveLoad { in_reply_to, .. } => {
            *in_reply_to != 0
        }
        _ => false,
    }
}

/// ✂️ Whether a settle hands its remaining turns to the background: the slice is spent, and either the request these turns
/// run is answered or the instance already has work there.
pub(super) fn hands_over(elapsed: std::time::Duration, frames: &[protocol::AppFrame], in_background: bool) -> bool {
    elapsed >= INLINE_SETTLE_SLICE && (in_background || frames.iter().any(answers_long_work))
}

/// 🫙️ Serves bounded guest blobs and refuses current-snapshot ranges until mounted custody is available.
pub fn serve_guest_blob(effect: &Effect) -> Option<Event> {
    let (req, result, code) = match effect {
        Effect::BlobWrite { req, bytes, .. } => (*req, semio_framework_blob_folder::guest_write(bytes).map(String::into_bytes).map_err(|error| error.to_string()), "os.blob-refused"),
        Effect::BlobLoad { req, hash } => (*req, semio_framework_blob_folder::parse_address(hash)
            .and_then(|address| semio_framework_blob_folder::guest_read_bounded(&address)).map_err(|error| error.to_string()), "os.blob-refused"),
        Effect::CurrentByteRange { req, .. } => (*req, Err("current snapshot range custody is unavailable".to_owned()), "os.current-byte-range-unavailable"),
        _ => return None,
    };
    let result = match result {
        Ok(bytes) => semio_framework::kernel::RequestOutcome::Ok(bytes),
        Err(error) => {
            let fault = semio_framework::Fault::new(semio_framework::FaultOrigin::Os, semio_framework::FaultCode::new(code), error);
            semio_framework::kernel::RequestOutcome::Err(protocol::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&fault)))
        }
    };
    Some(Event::Completed { req, result })
}

/// 🧮️ Separates pool-owned completions while retaining the complete original exchange.
fn split_background_turn(mut outcome: ExchangeOutcome) -> (ExchangeOutcome, Vec<Vec<Event>>) {
    let mut completions = Vec::new();
    outcome.effects.retain(|effect| match serve_guest_blob(effect) {
        Some(completion) => {
            completions.push(vec![completion]);
            false
        }
        None => true,
    });
    (outcome, completions)
}

/// 🧮️ Folds one background turn of `instance`: its blob requests become owed completions, the rest is published. Answers
/// the settle while turns or reserved jobs (`jobs_live`) are still owed.
fn fold_turn(instance: u32, mut settle: BackgroundSettle, later: ExchangeOutcome, next: Option<Vec<Event>>, jobs_live: bool) -> Option<BackgroundSettle> {
    let carried_nothing = later.carries_nothing();
    let (later, completions) = split_background_turn(later);
    let ExchangeOutcome { frames, typed_results, effects, .. } = later;
    settle.quiet = if carried_nothing { settle.quiet + 1 } else { 0 };
    settle.owed.extend(run_turn_continuation_turns(next));
    settle.owed.extend(completions);
    publish(instance, frames, typed_results, effects, None);
    (jobs_live || settle.quiet < run_turn_quiescent_continuations() && !settle.owed.is_empty()).then_some(settle)
}

fn merge_foreign_turn(instance: u32, held: Option<BackgroundSettle>, outcome: ExchangeOutcome, continuation: Option<Vec<Event>>, jobs_live: bool) -> Option<BackgroundSettle> {
    let mut settle = held.unwrap_or_default();
    settle.quiet = 0;
    fold_turn(instance, settle, outcome, continuation, jobs_live)
}

impl KernelPoolState {
    pub(super) fn accept_foreign_turn(&mut self, instance: u32, outcome: ExchangeOutcome, continuation: Option<Vec<Event>>, jobs_live: bool) {
        let held = self.background.iter().position(|(id, _)| *id == instance).and_then(|index| self.background.remove(index).map(|(_, settle)| settle));
        if let Some(settle) = merge_foreign_turn(instance, held, outcome, continuation, jobs_live) { self.background.push_back((instance, settle)); }
    }

    pub(super) fn publish_foreign_fault(&mut self, instance: u32, fault: String) {
        publish(instance, Vec::new(), Vec::new(), Vec::new(), Some(fault));
    }

    pub(super) fn settles_in_background(&self, instance: u32) -> bool {
        self.background.iter().any(|(held, _)| *held == instance)
    }

    pub(super) fn hand_over(&mut self, instance: u32, owed: VecDeque<Vec<Event>>) {
        if let Some((_, settle)) = self.background.iter_mut().find(|(held, _)| *held == instance) {
            settle.owed.extend(owed);
            settle.quiet = 0;
        } else {
            self.background.push_back((instance, BackgroundSettle { owed, quiet: 0 }));
        }
    }

    /// 🗑️ Drops the operation and the untaken publication of a closing instance.
    pub(super) fn forget_background(&mut self, instance: u32) {
        self.background.retain(|(held, _)| *held != instance);
        super::operation_custody::refuse(instance);
        publications().forget(instance);
    }

    fn has_reserved_job(&self, actor: ActorId) -> bool {
        self.reserved_jobs.iter().flatten().any(|job| job.actor == actor)
    }

    /// 👣️ One turn, or one reserved job step, of the background work waiting longest; `false` when there is none.
    pub(super) async fn background_step(&mut self) -> bool {
        let Some((instance, mut settle)) = self.background.pop_front() else { return false };
        let Some(&actor) = self.instances.get(&instance) else { return true };
        let turn = match settle.owed.pop_front() {
            Some(events) => Box::pin(self.run_turn_once(actor, instance, events)).await,
            None if self.has_reserved_job(actor) => Box::pin(self.run_reserved_job_once(actor, instance)).await,
            None => return true,
        };
        match turn {
            Ok((later, next)) => {
                let jobs_live = self.has_reserved_job(actor);
                if let Some(settle) = fold_turn(instance, settle, later, next, jobs_live) {
                    self.background.push_back((instance, settle));
                }
            }
            Err(fault) => publish(instance, Vec::new(), Vec::new(), Vec::new(), Some(fault.to_string())),
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn take_for_test(instance: u32) -> Option<BackgroundPublication> {
        let checkout = begin_background_checkout(instance)?;
        let result = take_background_publication(instance, &checkout);
        checkout.finish();
        result
    }

    #[test]
    fn background_split_keeps_the_turn_and_orders_completions() {
        use semio_framework::kernel::RequestId;
        let fixture: serde_json::Value = serde_json::from_str(include_str!("background-fold.json")).unwrap();
        let first = fixture["requests"][0].as_u64().unwrap();
        let second = fixture["requests"][1].as_u64().unwrap();
        let effect = |req| Effect::CurrentByteRange { req: RequestId(req), operation: 9, generation: 3, revision: [1; 32], url: "semio-blob:test".into(), offset: 0, length: 1 };
        let outcome = ExchangeOutcome { frames: vec![frame_progress()], surfaces: Default::default(), effects: vec![effect(first), effect(second)], command_ingress: semio_framework::kernel::CommandIngressStatus::Idle, typed_results: Vec::new() };
        let (outcome, completions) = split_background_turn(outcome);
        assert_eq!(outcome.frames.len(), 1);
        assert!(outcome.effects.is_empty());
        assert!(matches!(completions.as_slice(), [a, b] if matches!(a.as_slice(), [Event::Completed { req: RequestId(value), .. }] if *value == first) && matches!(b.as_slice(), [Event::Completed { req: RequestId(value), .. }] if *value == second)));
    }

    #[test]
    fn foreign_turn_keeps_existing_work_and_routes_completions_to_its_owner() {
        use semio_framework::kernel::RequestId;
        let row: serde_json::Value = serde_json::from_str(include_str!("foreign-turn.json")).unwrap();
        let instance = row["instance"].as_u64().unwrap() as u32;
        let prior = row["priorRequest"].as_u64().unwrap();
        let next = row["newRequest"].as_u64().unwrap();
        let effect = |req| Effect::CurrentByteRange { req: RequestId(req), operation: 9, generation: 3, revision: [1; 32], url: "semio-blob:test".into(), offset: 0, length: 1 };
        let prior_event = serve_guest_blob(&effect(prior)).unwrap();
        let held = BackgroundSettle { owed: VecDeque::from([vec![prior_event]]), quiet: 0 };
        let later = ExchangeOutcome { frames: vec![frame_progress()], surfaces: Default::default(), effects: vec![effect(next)], command_ingress: semio_framework::kernel::CommandIngressStatus::Idle, typed_results: Vec::new() };
        let merged = merge_foreign_turn(instance, Some(held), later, None, false).unwrap();
        let ids: Vec<_> = merged.owed.iter().flat_map(|batch| batch.iter()).filter_map(|event| match event { Event::Completed { req, .. } => Some(req.0), _ => None }).collect();
        let expected: Vec<_> = row["expectedRequests"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap()).collect();
        assert_eq!(ids, expected);
        assert!(take_for_test(instance + 1).is_none());
        assert_eq!(take_for_test(instance).unwrap().frames.len(), 1);
        publications().forget(instance);
    }

    #[test]
    fn current_range_is_refused_without_storage_authority() {
        use semio_framework::kernel::{RequestId, RequestOutcome};
        use semio_framework_value::FromValue;
        let row: serde_json::Value = serde_json::from_str(include_str!("range-refusal.json")).unwrap();
        let effect = Effect::CurrentByteRange { req: RequestId(row["request"].as_u64().unwrap()), operation: row["operation"].as_u64().unwrap(), generation: row["generation"].as_u64().unwrap(), revision: [1; 32], url: row["url"].as_str().unwrap().into(), offset: row["offset"].as_u64().unwrap(), length: row["length"].as_u64().unwrap() as u32 };
        let Some(Event::Completed { req, result: RequestOutcome::Err(bytes) }) = serve_guest_blob(&effect) else { panic!("range must be refused") };
        assert_eq!(req.0, row["request"].as_u64().unwrap());
        let value = protocol::pack_rt::decode_wire_value(&bytes).unwrap();
        let fault = semio_framework::Fault::from_value(value).unwrap();
        assert_eq!(fault.code.as_str(), row["fault"].as_str().unwrap());
    }

    #[test]
    fn held_checkout_can_drain_later_work_without_opening_query() {
        let instance = 1_940_035;
        let checkout = begin_background_checkout(instance).unwrap();
        publish(instance, vec![frame_progress()], Vec::new(), Vec::new(), None);
        assert_eq!(take_background_publication(instance, &checkout).unwrap().frames.len(), 1);
        publish(instance, vec![frame_progress()], Vec::new(), Vec::new(), None);
        assert_eq!(take_background_publication(instance, &checkout).unwrap().frames.len(), 1);
        assert!(!reserve_query_publication(instance));
        assert!(checkout.finish());
        assert!(reserve_query_publication(instance));
        publications().forget(instance);
    }

    #[test]
    fn background_terminal_closes_custody_before_publication() {
        use semio_renderer_wgpu_kernel_protocol::{TypedOperationResultPage, TypedOperationResultToken};
        let owner = std::sync::Arc::new(());
        let instance = 1_940_031;
        assert!(super::super::operation_custody::activate(instance, &owner, "app"));
        assert!(super::super::operation_custody::birth(instance, &owner, "app", 42, 3));
        let token = TypedOperationResultToken { receiver: instance, operation: 42, generation: 3, sequence: 0, attempt: 1 };
        let page = TypedOperationResultPage::try_copy_from(token, 9, b"retained-byte-range-v1").unwrap();
        publish(instance, Vec::new(), vec![page], Vec::new(), None);
        assert!(!super::super::operation_custody::is_live(instance, &owner, 42, 3));
        assert!(take_for_test(instance).is_some());
        super::super::operation_custody::retire(instance, &owner);
    }

    #[test]
    fn background_retained_terminal_keeps_the_exact_revocable_handoff() {
        use semio_renderer_wgpu_kernel_protocol::{TypedOperationResultPage, TypedOperationResultToken};
        let owner = std::sync::Arc::new(());
        let windows = super::super::window_custody::WindowRegistry::default();
        let instance = 1_940_041;
        assert!(super::super::operation_custody::activate(instance, &owner, "app"));
        assert!(super::super::operation_custody::birth(instance, &owner, "app", 42, 3));
        assert!(super::super::operation_custody::bind_window("plugin", instance, &owner, "app", 42, 3, windows.issue("plugin", instance, "app", "window").unwrap()));
        let token = TypedOperationResultToken { receiver: instance, operation: 42, generation: 3, sequence: 5, attempt: 2 };
        let page = TypedOperationResultPage::try_copy_from(token, 9, b"retained-byte-range-v1").unwrap();
        publish(instance, Vec::new(), vec![page], Vec::new(), None);
        assert!(!super::super::operation_custody::is_live(instance, &owner, 42, 3));
        let publication = take_for_test(instance).unwrap();
        assert_eq!(publication.typed_results.len(), 1);
        assert_eq!(publication.retained_handoffs.len(), 1);
        let handoff = &publication.retained_handoffs[0];
        assert_eq!(handoff.page().token, token);
        assert!(handoff.matches(&owner));
        windows.revoke();
        assert!(!handoff.matches(&owner));
        super::super::operation_custody::retire(instance, &owner);
    }

    fn frame_progress() -> protocol::AppFrame {
        protocol::AppFrame::Invocation { in_reply_to: 0, output: Vec::new(), diagnostics: Vec::new(), ui_scope: Vec::new(), history_patch: Vec::new(), messages: Vec::new(), mutations: Vec::new(), inverse_group: Vec::new() }
    }

    /// 🎭️ A guest whose command needs many turns: it reports progress on each and changes its document on the last.
    struct Guest {
        remaining: usize,
        cancelled: bool,
        document: u32,
    }

    impl Guest {
        fn turn(&mut self) -> (ExchangeOutcome, Option<Vec<Event>>) {
            let mut frames = Vec::new();
            let done = self.cancelled || self.remaining <= 1;
            if done {
                self.document += u32::from(!self.cancelled);
                frames.push(protocol::AppFrame::OperationCompleted { operation: 1, revision: u64::from(self.document), ui_scope: Vec::new(), history_patch: Vec::new() });
            } else {
                self.remaining -= 1;
                frames.push(frame_progress());
            }
            (ExchangeOutcome { frames, surfaces: Default::default(), effects: Vec::new(), command_ingress: semio_framework::kernel::CommandIngressStatus::Idle, typed_results: Vec::new() }, (!done).then(Vec::new))
        }
    }

    fn run(instance: u32, cancel_after: Option<usize>) -> (Guest, usize, usize, Vec<protocol::AppFrame>) {
        let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
        let mut guest = Guest { remaining: law["operationTurns"].as_u64().unwrap() as usize, cancelled: false, document: 0 };
        let mut settle = Some(BackgroundSettle { owed: VecDeque::from([Vec::new()]), quiet: 0 });
        let (mut turns, mut after_cancel, mut taken) = (0, 0, Vec::new());
        while let Some(mut held) = settle.take() {
            if Some(turns) == cancel_after {
                guest.cancelled = true;
            }
            held.owed.pop_front();
            let (later, next) = guest.turn();
            turns += 1;
            after_cancel += usize::from(guest.cancelled);
            settle = fold_turn(instance, held, later, next, false);
            taken.extend(take_for_test(instance).map(|publication| publication.frames).unwrap_or_default());
        }
        (guest, turns, after_cancel, taken)
    }

    #[test]
    fn background_forwards_exact_typed_page_to_its_owner() {
        use semio_renderer_wgpu_kernel_protocol::{TypedOperationResultPage, TypedOperationResultToken};
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/📬️result-page.json")).unwrap();
        let number = |name: &str| fixture[name].as_u64().unwrap();
        let token = TypedOperationResultToken { receiver: number("receiver") as u32, operation: number("operation"), generation: number("generation"), sequence: number("sequence") as u32, attempt: number("attempt") as u8 };
        let page = TypedOperationResultPage::try_copy_from(token, number("lane") as u8, fixture["payload"].as_str().unwrap().as_bytes()).unwrap();
        let later = ExchangeOutcome { frames: Vec::new(), surfaces: Default::default(), effects: Vec::new(), command_ingress: semio_framework::kernel::CommandIngressStatus::Idle, typed_results: vec![page] };
        fold_turn(token.receiver, BackgroundSettle::default(), later, None, false);
        assert!(take_for_test(token.receiver + 1).is_none());
        let received = take_for_test(token.receiver).expect("publication");
        assert!(!received.resync);
        assert_eq!(received.typed_results.len(), 1);
        assert_eq!(received.typed_results[0].token, token);
        assert_eq!(received.typed_results[0].lane, number("lane") as u8);
        assert_eq!(received.typed_results[0].bytes(), fixture["payload"].as_str().unwrap().as_bytes());
    }

    #[test]
    fn typed_page_overflow_reports_resync_instead_of_silent_loss() {
        use semio_renderer_wgpu_kernel_protocol::{TypedOperationResultPage, TypedOperationResultToken};
        let owner = 9_005;
        let pages = (0..=PUBLISHED_FRAMES_MAXIMUM).map(|sequence| TypedOperationResultPage::try_copy_from(TypedOperationResultToken { receiver: owner, operation: 1, generation: 1, sequence: sequence as u32, attempt: 0 }, 10, &[]).unwrap()).collect();
        publish(owner, Vec::new(), pages, Vec::new(), None);
        let received = take_for_test(owner).unwrap();
        assert!(received.resync);
        assert_eq!(received.typed_results.len(), PUBLISHED_FRAMES_MAXIMUM);
        assert_eq!(received.typed_results[0].token.sequence, 1);
    }

    #[test]
    fn progress_arrives_while_a_long_command_runs() {
        let (guest, turns, _, taken) = run(9_001, None);
        assert_eq!(guest.document, 1);
        assert_eq!(taken.len(), turns, "every turn's publication was takeable before the next turn");
        assert!(matches!(taken.first(), Some(protocol::AppFrame::Invocation { .. })));
        assert!(matches!(taken.last(), Some(protocol::AppFrame::OperationCompleted { .. })));
    }

    #[test]
    fn a_cancel_between_two_turns_ends_the_command_and_leaves_the_document() {
        let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
        let (guest, _, after_cancel, _) = run(9_002, Some(law["cancelAfterTurns"].as_u64().unwrap() as usize));
        assert_eq!(guest.document, 0);
        assert!(after_cancel <= law["cancelWithinTurns"].as_u64().unwrap() as usize);
    }

    #[test]
    fn a_media_export_and_an_archive_load_hand_over_like_a_command() {
        let exporting = [protocol::AppFrame::MediaExportSubmitted { in_reply_to: 4, handle: Default::default() }];
        assert!(hands_over(INLINE_SETTLE_SLICE, &exporting, false));
        assert!(!hands_over(std::time::Duration::ZERO, &exporting, false));
    }

    #[test]
    fn a_live_reserved_job_keeps_an_instance_in_the_background_without_owed_turns() {
        let idle = || ExchangeOutcome { frames: Vec::new(), surfaces: Default::default(), effects: Vec::new(), command_ingress: semio_framework::kernel::CommandIngressStatus::Idle, typed_results: Vec::new() };
        assert!(fold_turn(9_003, BackgroundSettle::default(), idle(), None, true).is_some(), "undo, redo, copy and paste run as reserved jobs");
        assert!(fold_turn(9_003, BackgroundSettle::default(), idle(), None, false).is_none());
    }

    #[test]
    fn only_an_answered_command_or_a_backgrounded_instance_hands_over_after_the_slice() {
        let answered = [protocol::AppFrame::Invocation { in_reply_to: 3, output: Vec::new(), diagnostics: Vec::new(), ui_scope: Vec::new(), history_patch: Vec::new(), messages: Vec::new(), mutations: Vec::new(), inverse_group: Vec::new() }];
        assert!(!hands_over(std::time::Duration::ZERO, &answered, false), "a short command stays in its request");
        assert!(hands_over(INLINE_SETTLE_SLICE, &answered, false));
        assert!(!hands_over(INLINE_SETTLE_SLICE, &[frame_progress()], false), "an unanswered request waits for its answer");
        assert!(hands_over(INLINE_SETTLE_SLICE, &[], true));
    }
}

#[cfg(test)]
mod native_background_query_fence_tests {
    use super::*;

    #[test]
    fn native_range_queries_require_the_exact_returned_background_checkout() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("background-query-fence.json")).unwrap();
        for (index, row) in cases["cases"].as_array().unwrap().iter().enumerate() {
            let instance = 1_959_100 + index as u32;
            let checkout = begin_background_checkout(instance).unwrap();
            let fence = checkout.query_fence(instance).unwrap();
            assert!(checkout.query_fence(instance + 100).is_none());
            assert!(!fence.ready_for(instance));
            let action = row["action"].as_str().unwrap();
            let target = match action {
                "held" => { assert!(!fence.ready_for(instance)); drop(checkout); instance },
                "finish" => { assert!(checkout.finish()); instance }
                "foreign" => { assert!(checkout.finish()); instance + 100 }
                "drop" => { drop(checkout); instance }
                "replace" => {
                    publications().forget(instance);
                    let replacement = begin_background_checkout(instance).unwrap();
                    assert!(!checkout.finish());
                    assert!(replacement.finish());
                    instance
                }
                _ => panic!("unknown fixture action"),
            };
            assert_eq!(fence.ready_for(target), row["ready"].as_bool().unwrap(), "{row}");
            publications().forget(instance);
        }
    }
}
