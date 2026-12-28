//! 🛰️ Long commands: once a command is answered and its operation still runs, the request returns and the pool drives the
//! operation itself, one turn at a time between the requests of its queue. What those turns publish waits for the shell to
//! take it, so progress shows while the operation runs and a cancel reaches the guest between two turns. A command that
//! settles within [`INLINE_SETTLE_SLICE`] never leaves its request.

use super::*;
use std::collections::VecDeque;
use super::publication_barrier::{PublicationLease, PublicationStore};

/// ⏱️ How long a request settles its command before the rest runs in the background.
pub const INLINE_SETTLE_SLICE: std::time::Duration = std::time::Duration::from_millis(50);
const PUBLISHED_FRAMES_MAXIMUM: usize = 256;

/// 📬️ What an instance's background turns published since the last take. `resync` says frames were dropped before these,
/// because nobody took them in time.
#[derive(Default)]
pub struct BackgroundPublication {
    pub frames: Vec<protocol::AppFrame>,
    pub typed_results: Vec<semio_renderer_wgpu_kernel_protocol::TypedOperationResultPage>,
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
    publications().reserve(instance)
}

/// ⏳ Holds same-turn completion frames inside the admitted query outcome.
pub(super) fn query_publication_awaiting(instance: u32) -> bool {
    publications().awaiting(instance)
}

/// 📥 Retains the complete query result until the owner applies it.
pub(super) fn complete_query_publication(instance: u32, result: Result<ExchangeOutcome, ProgramFault>) -> Result<(), Result<ExchangeOutcome, ProgramFault>> {
    let completed = publications().complete(instance, result);
    if completed.is_ok() { semio_renderer_wgpu_host_base::wake_host(); }
    completed
}

/// 📬 Leases a complete query publication without opening its later-work barrier.
pub fn take_query_publication(instance: u32) -> Option<PublicationLease<BackgroundPublication, Result<ExchangeOutcome, ProgramFault>>> {
    PublicationLease::take(std::sync::Arc::clone(&PUBLICATIONS), instance, semio_renderer_wgpu_host_base::wake_host)
}

pub fn take_background_publication(instance: u32) -> Option<BackgroundPublication> {
    publications().take_background(instance)
}

fn publish(instance: u32, frames: Vec<protocol::AppFrame>, typed_results: Vec<semio_renderer_wgpu_kernel_protocol::TypedOperationResultPage>, effects: Vec<Effect>, fault: Option<String>) {
    if frames.is_empty() && typed_results.is_empty() && effects.is_empty() && fault.is_none() {
        return;
    }
    {
        let mut held = publications();
        let publication = held.publication_mut(instance);
        publication.frames.extend(frames);
        publication.typed_results.extend(typed_results);
        if publication.typed_results.len() > PUBLISHED_FRAMES_MAXIMUM {
            let excess = publication.typed_results.len() - PUBLISHED_FRAMES_MAXIMUM;
            publication.typed_results.drain(..excess);
            publication.resync = true;
        }
        publication.effects.extend(effects);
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

/// 🫙️ The completion of one guest `blob-write` or `blob-load`, served from the content store; `None` for any other effect.
pub fn serve_guest_blob(effect: &Effect) -> Option<Event> {
    let (req, result) = match effect {
        Effect::BlobWrite { req, bytes, .. } => (*req, semio_framework_blob_folder::guest_write(bytes).map(String::into_bytes)),
        Effect::BlobLoad { req, hash } => (*req, semio_framework_blob_folder::parse_address(hash)
            .and_then(|address| semio_framework_blob_folder::guest_read_bounded(&address))),
        _ => return None,
    };
    let result = match result {
        Ok(bytes) => semio_framework::kernel::RequestOutcome::Ok(bytes),
        Err(error) => {
            let fault = semio_framework::Fault::new(semio_framework::FaultOrigin::Os, semio_framework::FaultCode::new("os.blob-refused"), error.to_string());
            semio_framework::kernel::RequestOutcome::Err(protocol::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&fault)))
        }
    };
    Some(Event::Completed { req, result })
}

/// 🧮️ Folds one background turn of `instance`: its blob requests become owed completions, the rest is published. Answers
/// the settle while turns or reserved jobs (`jobs_live`) are still owed.
fn fold_turn(instance: u32, mut settle: BackgroundSettle, later: ExchangeOutcome, next: Option<Vec<Event>>, jobs_live: bool) -> Option<BackgroundSettle> {
    let carried_nothing = later.carries_nothing();
    let ExchangeOutcome { frames, typed_results, mut effects, .. } = later;
    let mut completions = Vec::new();
    effects.retain(|effect| match serve_guest_blob(effect) {
        Some(completion) => {
            completions.push(vec![completion]);
            false
        }
        None => true,
    });
    settle.quiet = if carried_nothing { settle.quiet + 1 } else { 0 };
    settle.owed.extend(run_turn_continuation_turns(next));
    settle.owed.extend(completions);
    publish(instance, frames, typed_results, effects, None);
    (jobs_live || settle.quiet < run_turn_quiescent_continuations() && !settle.owed.is_empty()).then_some(settle)
}

impl KernelPoolState {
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
            taken.extend(take_background_publication(instance).map(|publication| publication.frames).unwrap_or_default());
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
        assert!(take_background_publication(token.receiver + 1).is_none());
        let received = take_background_publication(token.receiver).expect("publication");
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
        let received = take_background_publication(owner).unwrap();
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
