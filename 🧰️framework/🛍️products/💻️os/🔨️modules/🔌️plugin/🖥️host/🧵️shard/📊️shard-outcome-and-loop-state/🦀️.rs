//! 📊️ Shard outcome and loop state: the shard outcome with its wire pack, the shard loop record and the job authority. See [`super`].

use super::*;

/// 📏 One in-place close step for an exact retained fixed range owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FixedNativeRangeCloseStep { Empty, Pending, Advanced, Retired { actor: u64 } }

/// 🧵️ design-runtime.md §2. One `ShardLoop` per shard (an OS thread today, a `[[bin]]` process in
/// P1) — never shared across shards, since [`super::GuestRuntime`] instances are `Send + Sync` but a
/// [`GuestInstance`] is pinned to whichever shard activated it (`ShardTable`'s own pinning rule).
pub struct ShardLoop {
    pub(super) exact_close: Option<ExactCloseLane>,
    pub(super) fixed_native_range: crate::original_event::range_source::FixedNativeRangeSlot,
    #[cfg(any(test, feature = "testkit"))]
    pub(super) test_range_route: bool,
    #[cfg(any(test, feature = "testkit"))]
    pub(super) test_fixed_range_route: bool,
    pub(super) identity_issuer:OriginalShardIdentityIssuer,
    pub(super) identities:HashMap<ShardActorAllocation,OriginalShardIdentity>,
    pub runtime: Arc<GuestRuntimes>,
    pub(super) transport: ShardTransports,
    pub instances: HashMap<u64, GuestInstance>,
    pub allocations: HashMap<u64, ShardActorAllocation>,
    pub next_registration: u64,
    /// 💼️ `(actor, job)` pairs admitted from an `Effect::SpawnJob` and not yet `Done`/`Failed` —
    /// MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME J1, the generic host-side executor
    /// `📓️terra-M5-report.md` §4(a) found missing entirely: nothing previously read a
    /// `TurnResult.effects` entry matching `Effect::SpawnJob{kind, ..}` and spawned/drove a job
    /// for it outside the three hardcoded kinds `PluginInstanceHandle::run_job_to_completion`
    /// calls directly. `pump()` steps every entry here exactly once per call — never loops a job
    /// to completion internally — so a job needing N steps needs N `pump()` calls, which is what
    /// proves resumability rather than a single-shot call.
    pub running_jobs: BTreeSet<(u64, u64)>,
    /// 🪪️ Active replay identity and sequence cursor for every running job.
    pub job_turns: HashMap<(u64, u64), JobTurn>,
    /// 🛰️ The last live-job snapshot a child-process shard told its parent, so an unchanged ledger is not sent again.
    pub sent_job_snapshot: Option<Vec<u8>>,
    /// 📰️ Independently minted operation identity retained from spawn until terminal outcome.
    pub job_authorities: HashMap<(u64, u64), JobAuthority>,
    /// 📄️ Fixed, generation-qualified original spawn owners retained for live restart and replay.
    pub replay_seeds: Box<[Option<MountedReplaySeed>]>,
    pub replay_seed_refusals: Box<[Option<ReplaySpawnRefusal>]>,
    pub(super) replay_seed_cursor: usize,
    pub(super) next_job_operation: u64,
    /// 🚦 `JobPlacement` (inline/isolated/exclusive) captured per `running_jobs` entry at
    /// `Effect::SpawnJob` admission — MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME K1: `placement` used
    /// to be matched and immediately discarded (`_` in the `Effect::SpawnJob` arm). `Exclusive`
    /// entries are routed to the FRONT of `to_step`'s per-pump order (see that construction site's
    /// doc comment) — the honest, in-shard-only approximation of "dedicated" access a single
    /// `ShardLoop` can give without a cross-shard/`Kernel`-level job-forwarding mechanism, which
    /// this packet's report flags as a `lease-request` rather than faking. Entries are removed
    /// alongside their matching `running_jobs` entry everywhere the latter is removed.
    pub job_placement: HashMap<(u64, u64), JobPlacement>,
    /// 📨️ `Event::JobCompleted` synthesized when a `running_jobs` entry reaches `Done`/`Failed`,
    /// queued per originating actor and delivered at the TOP of the NEXT `pump()` call (merged
    /// into that call's `events_by_actor`) — so a job's own actor sees the completion on its next
    /// turn even if no other envelope ever arrives for it, exactly the way a real `Event::
    /// Completed` would reach the guest's `RequestRegistry` (`job == req.0`, see `🌐host/
    /// 🦀️.rs`'s `Host::spawn_job` / `⚛️reactor/🦀️.rs`'s `Event::JobCompleted`
    /// routing step).
    pub(super) terminal_authorities: FixedOwnerRing<DeferredAuthority, SHARD_DEFERRED_ITEMS>,
    /// ⚖️ Each actor retains one original issued batch ledger; resource views borrow its Budget.
    pub granted_budgets: HashMap<u64, IssuedShardTurn>,
    /// 🚦 terra-shard-lane (piece 1, `📓️terra-shard-lane-report.md`): the lane from the LAST
    /// [`Envelope`] this shard has dispatched for each actor (`Self::dispatch_envelope`, which
    /// sees every envelope bundled in a `ShardFrame::Grant` as well as every standalone
    /// `ShardFrame::Envelope`). The kernel's DRR `Scheduler` fixes one lane per actor at
    /// registration, so every envelope it ever routes to a given actor already carries that SAME
    /// lane — this recovers the classification `pump_primed`'s two priority queues need WITHOUT a
    /// breaking `ShardFrame::Grant` wire change (see [`Self::actor_lane`]'s own doc for why no
    /// field was added). Read by [`Self::actor_lane`]; an actor with no entry (never seen an
    /// envelope) falls back to Maintenance for queue classification.
    pub actor_lanes: HashMap<u64, semio_framework_actor::Lane>,
    pub pending_interactive: FixedOwnerRing<AdmittedAuthority, SHARD_DEFERRED_ITEMS>,
    pub pending_background: FixedOwnerRing<AdmittedAuthority, SHARD_DEFERRED_ITEMS>,
    pub rejected_frame: Option<(u64, Vec<u8>)>,
    pub terminal_frames: FixedOwnerRing<Vec<u8>, SHARD_DEFERRED_ITEMS>,
    pub terminal_frame_overflow: FixedOwnerRing<TerminalFrameOverflow, 1>,
    pub(super) next_frame_epoch: u64,
    pub(super) last_drive_consumed_epoch: Option<u64>,
}

#[derive(Clone, Copy)]
pub struct JobAuthority {
    pub turn: JobTurn,
    pub request: JobReplayRequest,
}
