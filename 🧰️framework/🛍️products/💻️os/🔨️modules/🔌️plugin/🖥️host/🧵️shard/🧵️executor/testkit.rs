//! 🧪 A genuine shard event and held range checkout for native integration tests.

use super::{FrameIngress, NativeRangeFrameLease, NativeRangeInspection, OutcomeSink, OutcomeWake, ShardExecutor};
use semio_framework::kernel::{Budget, Effect, RequestId};
use semio_framework_actor::{Lane, PackageHash, PackageId, Payload};
pub use semio_framework_actor::ActorId;
pub use semio_plugin_host_shard::ShardOutcome;
use semio_framework_async::{ProcessKind, WorkerPoolConfig};
use semio_framework_job::{default_now_us, Generation, OperationId, OriginalJobFixtureCaller};
use semio_plugin_host_guest_runtime::{GuestRuntime, MockGuestRuntime, PackageRef};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub use semio_framework_async::WorkerPool as TestWorkerPool;
pub use semio_plugin_host_guest_runtime::GuestRuntimes as TestGuestRuntimes;

#[path = "../🧪️tests/🔬️unit/🧭️kernel-driver/🦀️.rs"]
mod kernel_driver;
use kernel_driver::{kernel_authority, KernelLedgers};

/// 🧪 Holds the executor, mock guest, outcome sink and test-side issued authority for one range.
pub struct NativeRangeTestFixture {
    actor: ActorId,
    executor: Arc<ShardExecutor>,
    outcomes: Arc<OutcomeSink>,
    runtime: Arc<TestGuestRuntimes>,
    pool: Arc<TestWorkerPool>,
    kernel: KernelLedgers,
    actor_clock: Option<OriginalJobFixtureCaller>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum NativeRangeFixtureMode {
    Encoded,
    Fixed,
    FixedWithoutClock,
}

impl NativeRangeTestFixture {
    /// 🧱 Starts the neutral range event under a real shard actor checkout.
    pub async fn new() -> Self { Self::start(NativeRangeFixtureMode::Encoded).await }

    /// 📌 Starts the direct fixed-wire route with a live Source-bound actor clock.
    pub async fn new_fixed() -> Self { Self::start(NativeRangeFixtureMode::Fixed).await }

    /// ⏱️ Starts the direct fixed-wire route with no clock bound to the instance.
    pub async fn new_fixed_without_clock() -> Self {
        Self::start(NativeRangeFixtureMode::FixedWithoutClock).await
    }

    async fn start(mode: NativeRangeFixtureMode) -> Self {
        let law: serde_json::Value = serde_json::from_str(include_str!("range-testkit.json")).expect("range fixture");
        let policy: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🔨️modules/🎭️actor/🎟️retained-turn/📃️policy/🧪️tests/🧫️fixtures/🔣️.json")).expect("policy fixture");
        let original = serde_json::from_value(policy["input"].clone()).expect("retained policy");
        let mock = Arc::new(MockGuestRuntime::new().await);
        let actor = ActorId(181);
        let package = PackageRef { package: PackageId("range-worker".into()), hash: PackageHash([29; 32]) };
        let compiled = mock.compile(&package, &[]).await.expect("mock package");
        let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 32768, maximum_capacity_bytes: 262144, maximum_release_bytes: 1048576, maximum_depth: 256 };
        let mut instance = mock.instantiate(&compiled, actor, &[], &Budget::original(grant, 100000, semio_framework_job::default_now_us().unwrap_or(0), 4, 8, 4096, 1)).await.expect("mock instance");
        let mut authority = kernel_authority();
        let actor_clock = if mode == NativeRangeFixtureMode::Fixed {
            let mut caller = OriginalJobFixtureCaller::admit(
                OperationId(authority.operation), Generation(authority.generation), authority.grant,
                default_now_us, authority.work.absolute_deadline_us, authority.work.fuel,
            );
            caller.turn(authority.grant, |cx| instance.bind_original_clock(cx)).expect("fixed fixture binds the actual caller clock");
            authority.work.clock_binding = caller.original_clock_binding();
            assert!(instance.original_clock_observation(authority.work.clock_binding).is_some());
            Some(caller)
        } else {
            None
        };
        let mut turn = MockGuestRuntime::idle_turn(original).await;
        turn.effects.push(Effect::CurrentByteRange { req: RequestId(law["request"].as_u64().unwrap()), operation: law["operation"].as_u64().unwrap(), generation: law["generation"].as_u64().unwrap(), revision: [law["revisionByte"].as_u64().unwrap() as u8; 32], url: law["url"].as_str().unwrap().into(), offset: law["offset"].as_u64().unwrap(), length: law["length"].as_u64().unwrap() as u32 });
        mock.script_turn(actor, turn).await;
        let pool = Arc::new(TestWorkerPool::new(WorkerPoolConfig::new(ProcessKind::HeadlessBatch, 4)));
        let outcomes = OutcomeSink::new();
        let runtime = Arc::new(TestGuestRuntimes::Mock(mock));
        let executor = ShardExecutor::new(Arc::clone(&pool), Arc::clone(&runtime), vec![(actor, instance)], Arc::clone(&outcomes), semio_plugin_host_shard::test_identity_issuer()).await;
        if mode != NativeRangeFixtureMode::Encoded {
            assert!(executor.enable_test_original_fixed_range_capture());
        } else {
            assert!(executor.enable_test_original_range_capture());
        }
        let mut kernel = KernelLedgers::new();
        let lane = Lane::Interactive;
        kernel.set_authority(actor, lane, authority);
        let event = semio_plugin_host_shard::fixture_instance_close_event();
        let frame = kernel.input(actor, lane, 1, Payload::Event { bytes: serde_json::to_vec(&event).expect("test event") }).await;
        assert!(matches!(executor.send_frame(frame, lane).await, FrameIngress::Admitted));
        Self { actor, executor, outcomes, runtime, pool, kernel, actor_clock }
    }

    /// 📏 Drives continuation grants until the real actor range is held or the test deadline expires.
    pub async fn claim_range(&mut self) -> Option<NativeRangeFrameLease> {
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            match self.outcomes.wait_for_turn_or_range(deadline.saturating_duration_since(Instant::now())) {
                OutcomeWake::RangeReady => {
                    while Instant::now() < deadline {
                        match self.executor.claim_native_range_frame(|view| view.actor() == self.actor.0) {
                            NativeRangeInspection::Current(lease) => return Some(lease),
                            NativeRangeInspection::Busy => std::thread::yield_now(),
                            NativeRangeInspection::Stale => return None,
                        }
                    }
                    return None;
                }
                OutcomeWake::Outcome(outcome) => {
                    let (lane, frame) = self.kernel.observe(&outcome).await.expect("expected original continuation");
                    assert!(matches!(self.executor.send_frame(frame, lane).await, FrameIngress::Admitted));
                }
                OutcomeWake::TimedOut => return None,
            }
        }
        None
    }

    /// 🎭️ Returns the actor used by the retained checkout.
    pub fn actor(&self) -> ActorId { self.actor }

    /// 🎟️ Returns the test-side authority issued for the actor, not a production Kernel witness.
    pub fn issued_input(&mut self) -> super::RetainedTurnInput { self.kernel.adopt(self.actor) }

    /// 🏁 Drives the actual continued shard until its terminal outcome arrives.
    pub async fn finish(mut self) -> ShardOutcome {
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            for outcome in self.outcomes.wait_for(1, Duration::from_millis(10)) {
                if let Some((lane, frame)) = self.kernel.observe(&outcome).await {
                    assert!(matches!(self.executor.send_frame(frame, lane).await, FrameIngress::Admitted));
                } else {
                    self.shutdown();
                    return outcome;
                }
            }
        }
        panic!("native range continuation did not finish")
    }

    /// 🔒 Simulates a contended executor checkout using its actual state mutex.
    pub fn with_executor_state_held<R>(&self, observe: impl FnOnce() -> R) -> R {
        let _hold = self.executor.state.lock().expect("fixture executor state");
        observe()
    }

    /// 🧵 Returns the same executor used by the fixture.
    pub fn executor(&self) -> Arc<ShardExecutor> { Arc::clone(&self.executor) }

    /// 📦 Returns the actual actor and native owners; the test-side ledger is not a production Kernel.
    pub fn into_runtime_parts(self) -> (u64, Arc<ShardExecutor>, Arc<OutcomeSink>, Arc<TestGuestRuntimes>, Arc<TestWorkerPool>) {
        assert!(self.actor_clock.is_none(), "fixed range fixture keeps its original clock owner");
        (self.actor.0, self.executor, self.outcomes, self.runtime, self.pool)
    }

    /// 🛑 Stops the fixture worker pool.
    pub fn shutdown(mut self) {
        let _ = self.pool.shutdown();
        if let Some(clock) = self.actor_clock.take() { clock.retire(kernel_authority().grant); }
    }
}
