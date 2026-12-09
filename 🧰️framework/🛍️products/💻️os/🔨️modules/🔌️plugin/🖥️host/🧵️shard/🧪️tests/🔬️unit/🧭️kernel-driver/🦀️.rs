//! 🧭️ Kernel driver: the test-side Kernel that issues one input per grant and answers every `OriginalCall { continuation: true }` with the `ContinueOriginalCall` grant the real Kernel issues next.

use semio_framework::kernel::Event;
use semio_framework_actor::{ActorId, Envelope, JobPublication, Lane, Origin, OriginalActorTurnLoan, OriginalActorTurnWork, Payload, RetainedTurnInput};
use semio_framework_value::RetainedCloneGrant;
use semio_plugin_guest_contract::PluginHostError;
use semio_plugin_host_shard::{IssuedShardTurn, LoopbackProbe, ShardFrame, ShardLoop, ShardOutcome};
use std::collections::HashMap;

/// 🎟️ The original authority a test Kernel issues to an actor it has not met: operation 1, generation 1, epoch 1, the native frame-root grant and fuel of `NativeFrameRootPolicyV1::initiating_event` and no deadline.
pub fn kernel_authority() -> RetainedTurnInput {
    RetainedTurnInput { operation: 1, generation: 1, epoch: 1, work: OriginalActorTurnWork { clock_binding: 1, absolute_deadline_us: u64::MAX, fuel: 67_108_864 }, grant: RetainedCloneGrant { maximum_items: 33_554_432, maximum_copy_bytes: 536_870_912, maximum_capacity_bytes: 268_435_456, maximum_release_bytes: 536_870_912, maximum_depth: 256 } }
}

/// 📒️ One actor's scheduler entry: `Scheduler::drain_original_call` issues from it and `Kernel::receive_original_call` settles into it.
struct KernelActor {
    retained: RetainedTurnInput,
    loan: OriginalActorTurnLoan,
    issued: Option<RetainedTurnInput>,
    returned: bool,
    continuation: bool,
    lane: Lane,
    budget: semio_framework_actor::Budget,
}

impl KernelActor {
    fn new(lane: Lane) -> Self {
        let retained = kernel_authority();
        Self { retained, loan: OriginalActorTurnLoan { retained_policy: retained.grant, work_fuel: retained.work.fuel, deadline_us: retained.work.absolute_deadline_us }, issued: None, returned: false, continuation: false, lane, budget: semio_framework_actor::lane_defaults::budget_for(lane) }
    }

    fn issue(&mut self) -> RetainedTurnInput {
        let epoch = if self.returned { self.retained.epoch.checked_add(1).expect("kernel epoch") } else { self.retained.epoch };
        let retained = RetainedTurnInput { epoch, ..self.retained };
        self.retained = retained;
        self.issued = Some(retained);
        retained
    }

    async fn grant(&mut self, actor: ActorId, original: Option<Envelope>) -> Vec<u8> {
        let retained = self.issue();
        let envelope = match original.filter(|_| !self.continuation) {
            Some(envelope) => envelope,
            None => Envelope { to: actor, from: Origin::Kernel, lane: self.lane, seq: retained.epoch, deadline_ms: None, coalesce: None, cancel_of: None, payload: Payload::ContinueOriginalCall },
        };
        let budget = self.budget.scaled(1.0).await;
        let mut bytes = Vec::new();
        ShardFrame::Grant { actor, budget, retained, retained_policy: self.loan.retained_policy, work_fuel: self.loan.work_fuel, deadline_us: self.loan.deadline_us, envelopes: vec![envelope] }.pack_encode(&mut bytes).await.expect("kernel grant frame");
        bytes
    }

    fn receive(&mut self, returned: semio_framework_actor::OriginalActorGuestReturn, continuation: bool) {
        let issued = self.issued.take().unwrap_or(returned.input);
        let receipt = issued.return_original(returned.spent, returned.work_units_spent).expect("the raw return fits the issued authority");
        assert_eq!(returned.input, issued, "the raw return names the issued input");
        assert!(returned.claimed_remaining.is_none_or(|remaining| remaining == receipt.remaining) && returned.claimed_remaining_fuel.is_none_or(|fuel| fuel == receipt.remaining_fuel), "the claimed remaining authority is the conserved one");
        self.loan = self.loan.remaining(returned.spent, returned.work_units_spent).expect("the raw return fits the held loan");
        self.retained = RetainedTurnInput { grant: receipt.remaining, work: OriginalActorTurnWork { fuel: receipt.remaining_fuel, ..issued.work }, ..issued };
        self.returned = true;
        self.continuation = continuation;
    }
}

/// 📚️ The Kernel side of every actor a test drives, independent of how its frames travel.
#[derive(Default)]
pub struct KernelLedgers {
    actors: HashMap<u64, KernelActor>,
}

impl KernelLedgers {
    pub fn new() -> Self {
        Self::default()
    }

    /// 🪙️ Replaces the budget every later grant of `actor` carries.
    pub fn set_budget(&mut self, actor: ActorId, lane: Lane, budget: semio_framework_actor::Budget) {
        self.actors.entry(actor.0).or_insert_with(|| KernelActor::new(lane)).budget = budget;
    }

    /// 🤝️ Returns the input the Kernel already holds issued for `actor`, issuing one when none is outstanding, for inputs the test enqueues without a grant frame.
    pub fn adopt(&mut self, actor: ActorId) -> RetainedTurnInput {
        let entry = self.actors.entry(actor.0).or_insert_with(|| KernelActor::new(Lane::Interactive));
        entry.issued.unwrap_or_else(|| entry.issue())
    }

    /// 🎟️ Replaces the whole original authority of `actor` before its next grant: its grant, work fuel and loan.
    pub fn set_authority(&mut self, actor: ActorId, lane: Lane, retained: RetainedTurnInput) {
        let entry = self.actors.entry(actor.0).or_insert_with(|| KernelActor::new(lane));
        entry.retained = retained;
        entry.loan = OriginalActorTurnLoan { retained_policy: retained.grant, work_fuel: retained.work.fuel, deadline_us: retained.work.absolute_deadline_us };
    }

    /// 🎫️ Issues one input as the grant frame the Kernel sends: the actor's next epoch, its remaining authority and exactly one envelope.
    pub async fn input(&mut self, actor: ActorId, lane: Lane, seq: u64, payload: Payload) -> Vec<u8> {
        let envelope = Envelope { to: actor, from: Origin::Kernel, lane, seq, deadline_ms: None, coalesce: None, cancel_of: None, payload };
        self.actors.entry(actor.0).or_insert_with(|| KernelActor::new(lane)).grant(actor, Some(envelope)).await
    }

    /// 🧾️ Settles one shard outcome like the Kernel does and returns the continuation grant when the shard asked for one.
    pub async fn observe(&mut self, outcome: &ShardOutcome) -> Option<(Lane, Vec<u8>)> {
        match outcome {
            ShardOutcome::OriginalCall { actor, returned, continuation, .. } => {
                let entry = self.actors.get_mut(actor)?;
                entry.receive(*returned, *continuation);
                if *continuation { Some((entry.lane, entry.grant(ActorId(*actor), None).await)) } else { None }
            }
            ShardOutcome::Turn { actor, result, .. } => {
                let entry = self.actors.get_mut(actor).filter(|entry| entry.issued.is_some())?;
                let receipt = result.retained_receipt;
                entry.receive(semio_framework_actor::OriginalActorGuestReturn { input: receipt.input, spent: receipt.spent, work_units_spent: receipt.work_units_spent, claimed_remaining: Some(receipt.remaining), claimed_remaining_fuel: Some(receipt.remaining_fuel) }, false);
                None
            }
            _ => None,
        }
    }
}

/// 📜️ Everything one driven input produced: the outcomes in arrival order and the pump opportunities it took.
#[derive(Debug, Default)]
pub struct KernelRun {
    pub driven: usize,
    pub outcomes: Vec<ShardOutcome>,
}

impl KernelRun {
    fn is_continuation(outcome: &ShardOutcome) -> bool {
        matches!(outcome, ShardOutcome::OriginalCall { continuation: true, .. })
    }

    /// 🔁️ How many times the shard asked the Kernel to continue the original call.
    pub fn calls(&self) -> usize {
        self.outcomes.iter().filter(|outcome| Self::is_continuation(outcome)).count()
    }

    /// 🚪️ The `ready` flag of each admission crossing the run continued, in order.
    pub fn admissions(&self) -> Vec<bool> {
        self.outcomes.iter().filter_map(|outcome| match outcome {
            ShardOutcome::OriginalCall { call: Some(call), .. } => match &call.kind {
                semio_plugin_guest_contract::original_actor_context::OriginalActorFixedKind::Admission { ready, .. } => Some(*ready),
                _ => None,
            },
            _ => None,
        }).collect()
    }

    /// 🏁️ Every outcome that is not a continuation request.
    pub fn terminals(&self) -> impl Iterator<Item = &ShardOutcome> {
        self.outcomes.iter().filter(|outcome| !Self::is_continuation(outcome))
    }

    /// 🎯️ The one terminal outcome of the run.
    pub fn terminal(&self) -> &ShardOutcome {
        let mut terminals = self.terminals();
        let terminal = terminals.next().unwrap_or_else(|| panic!("the run ended without a terminal outcome: {:?}", self.outcomes));
        assert!(terminals.next().is_none(), "the run ended with more than one terminal outcome: {:?}", self.outcomes);
        terminal
    }

    /// 🧮️ Every job publication of the run, with the crossing count of its turn.
    pub fn publications(&self) -> Vec<&JobPublication> {
        self.terminals().filter_map(|outcome| match outcome { ShardOutcome::Job { publication, .. } => Some(publication), _ => None }).collect()
    }
}

/// 🧭️ A Kernel in front of one loopback shard: it feeds inputs, pumps, and continues every original call exactly like the real Kernel.
pub struct KernelDriver {
    pub probe: LoopbackProbe,
    ledgers: KernelLedgers,
    terminals: Vec<ShardOutcome>,
}

impl KernelDriver {
    pub fn new(probe: LoopbackProbe) -> Self {
        Self { probe, ledgers: KernelLedgers::new(), terminals: Vec::new() }
    }

    /// 🪙️ Sets the budget the next grants of `actor` carry.
    pub fn set_budget(&mut self, actor: ActorId, lane: Lane, budget: semio_framework_actor::Budget) {
        self.ledgers.set_budget(actor, lane, budget);
    }

    /// 🎟️ Replaces the whole original authority the next grants of `actor` carry.
    pub fn set_authority(&mut self, actor: ActorId, lane: Lane, retained: RetainedTurnInput) {
        self.ledgers.set_authority(actor, lane, retained);
    }

    /// 🎫️ Queues one Kernel input for `actor` as a one-envelope grant.
    pub async fn input(&mut self, actor: ActorId, lane: Lane, seq: u64, payload: Payload) {
        let bytes = self.ledgers.input(actor, lane, seq, payload).await;
        self.probe.push_inbound(bytes).await;
    }

    /// 📨️ Queues one Event input on the interactive lane.
    pub async fn event(&mut self, actor: ActorId, seq: u64, event: &Event) {
        self.input(actor, Lane::Interactive, seq, Payload::Event { bytes: serde_json::to_vec(event).expect("encode event") }).await;
    }

    /// 🔌️ Queues a raw frame the Kernel does not own, such as a bare job step envelope.
    pub async fn push(&self, bytes: Vec<u8>) {
        self.probe.push_inbound(bytes).await;
    }

    async fn collect(&mut self, run: &mut KernelRun) -> Vec<Vec<u8>> {
        let mut continuations = Vec::new();
        for bytes in self.probe.take_outbound().await {
            let mut pos = 0;
            let outcome = ShardOutcome::pack_decode(&bytes, &mut pos).await.expect("decode outcome");
            assert_eq!(pos, bytes.len());
            continuations.extend(self.ledgers.observe(&outcome).await.map(|(_, bytes)| bytes));
            if !KernelRun::is_continuation(&outcome) {
                self.terminals.push(outcome.clone());
            }
            run.outcomes.push(outcome);
        }
        continuations
    }

    /// 🤝️ Hands every registered actor without an issued batch the input its Kernel entry holds, for inputs a test enqueues straight into the shard.
    pub fn grant_registered(&mut self, shard: &mut ShardLoop) {
        for actor in shard.instances.keys().copied().collect::<Vec<_>>() {
            if !shard.granted_budgets.contains_key(&actor) {
                let issued = self.ledgers.adopt(ActorId(actor));
                shard.granted_budgets.insert(actor, IssuedShardTurn::whole(semio_framework_actor::lane_defaults::budget_for(Lane::Interactive), issued, 1).expect("kernel-issued test authority"));
            }
        }
    }

    /// 🌀️ Pumps the shard once per Kernel input and keeps continuing the original call until the shard stops asking.
    pub async fn pump(&mut self, shard: &mut ShardLoop) -> Result<KernelRun, PluginHostError> {
        let mut run = KernelRun::default();
        loop {
            assert!(run.driven < 512, "the shard kept asking for continuations: {:?}", run.outcomes.iter().rev().take(3).collect::<Vec<_>>());
            self.grant_registered(shard);
            run.driven += shard.pump().await?;
            let continuations = self.collect(&mut run).await;
            if continuations.is_empty() {
                return Ok(run);
            }
            for continuation in continuations {
                self.probe.push_inbound(continuation).await;
            }
        }
    }

    /// 📥️ Returns every terminal outcome not yet taken, including what the shard sent outside a pump.
    pub async fn take_terminals(&mut self) -> Vec<ShardOutcome> {
        let mut run = KernelRun::default();
        self.collect(&mut run).await;
        std::mem::take(&mut self.terminals)
    }
}
