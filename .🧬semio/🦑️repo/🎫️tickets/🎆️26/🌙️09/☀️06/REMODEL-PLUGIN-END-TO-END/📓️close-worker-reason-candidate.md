# Close worker fault: bounded identity candidate

The ACK-aware real guest run still reports `worker fault`; the exact owned fault page has not been surfaced. This document is a reviewable candidate only. No Rust source or guest artifact was changed.

The current close owner already provides `worker_reason: AtomicU8`, initialized to zero, and `close_worker_reason` / `close_worker_reason_label` map six authored literals to fixed labels, withholding unknown data. In `cleanup-turns/🦀️.rs`, while `JobOutcomeView::Fault { detail, .. }` is borrowed from the checked-out worker, replace the existing `Fault { .. }` arm with:

```rust
JobOutcomeView::Fault { detail, .. } => {
    let reason = detail.single_page().map_or(0, close_worker_reason);
    state.worker_reason.store(reason, Ordering::SeqCst);
    state.prior_outcome.store(RuntimeClosePriorOutcome::WorkerFault as u8, Ordering::SeqCst);
}
```

Import the existing classifier from `life_cleanup_vocabulary`. The borrow ends at the existing outcome boundary; the only retained information is a fixed `u8`. Do not clone or retain the payload and do not change the existing test-only payload observation.

In `instance-registry/🦀️.rs`, import `close_worker_reason_label`. In the existing `PriorOutcome` branch, retain the current `RuntimeClosePriorOutcome::label` result for every non-worker case. For `WorkerFault` only, render `format!("{reading}: {}", close_worker_reason_label(self.worker_reason.load(Ordering::SeqCst)))` and pass that bounded label to the existing `runtime_cleanup_fault_with_reading`. An absent, multipage, or unrecognized detail maps to `worker detail withheld`; no arbitrary guest string is copied or surfaced. Preserve the existing status, source custody, progress, and terminal sequencing.

Owner regression: extend `close_prior_outcome_discriminator_survives_session_drain` beside the existing `close_worker_reason_matches_fixture`. For every row of existing language-neutral `close-worker.fixture.json`, create `terminal_close_state(true, true, false, cx)`, store `Prior::WorkerFault` and `close_worker_reason(row.detail)` in its existing atomic fields, drive `runtime_close_cleanup_pump_one` to `PriorOutcome`, and assert the emitted fault contains `row.label`, does not contain `untrusted detail`, and the session is drained. Keep the existing continuation/cancellation fixture cases unchanged. Add or adapt a real checked-out worker-Fault fixture to assert the borrow-to-atomic handoff itself, including absent/multipage detail mapping to zero, before claiming the source wiring is tested. The row-by-row post-drain test alone does not establish that handoff.

Read-only fixture audit `20261221T054254872Z-75788-xgplbx` parsed the actual Rust mapping with Python and the checked-in JSON: all seven neutral rows match, the five actual close-job fault literals are covered, and unknown text is withheld. This is a static consistency check, not a Rust execution test. A fresh genuine guest build and ACK-aware browser rerun are necessary to observe which branch actually fired; the previous guest has only the worker-fault discriminator.

React `destroyApp` revokes local UI reads and retires its lifecycle without sending blanket surface-hidden events; the guest close owner drains surface contexts. A retired receipt must later be acknowledged only with the real host `OwnedUiInstanceRetirement` witness. The prepared empty-editor control keeps both ordinary surface requests, document read and close flow while omitting frame import; it stops at a matching retired receipt, reports `sourceClosed: false`, and does not fabricate a host retirement witness. It has not been run.

The ticket-only no-import control bundled successfully (`20261221T054623961Z-82350-npt6zz`). With two fresh warden samples enforcing/calm, normal pressure and 7.19/7.75 GiB physical available, run `20261221T054641133Z-82797-pkwn0s` reached the exact matching retired lifecycle (instance 1, generation 1, request sequence 2, close generation 1) in 26 turns with 61 original receipts. It intentionally stopped at retired with `sourceClosed:false`: a real host UI retirement witness and retired acknowledgement were not manufactured. The matched imported-frame run sent three typed page ACKs and instead produced worker fault before retired after 159 receipts. Thus the failure correlates with the imported-frame state/work rather than basic instance close or merely two mounted surfaces; the specific worker fault cause remains unobserved.


## Checked ticket-only patch, 2026-12-21

`🗑️generated/close-worker-reason.patch` changes three owned files: `⚛️reactor/🏃️runtime/📦️instances/🔁️cleanup-turns/🦀️.rs`, `⚛️reactor/🏃️runtime/📥️staging/♻️reactor-lifecycle/🗃️instance-registry/🦀️.rs`, and `🕹️interaction/📡️live/📨️dispatch/🧪️tests/📨️dispatch/🦀️.rs`, all under `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/`. The first stores only the bounded classifier code while the original fault view is borrowed; the second passes the existing static label directly to the existing fault constructor, without a new formatting allocation. It preserves non-worker outcome labels and source custody. The test extends the existing post-drain fixture to assert each of `close cell authority poisoned`, `close result-page authority poisoned`, `maintenance session authority poisoned`, `app close authority poisoned`, `close terminal witness disagreement`, `worker terminal fault`, and `worker detail withheld`; untrusted text must not appear.

Read-only `repo tools exec --light git -- apply --check -- <patch>` passed, run `20261221T072647568Z-56331-5cccyh`. No production source changed, no Rust compile or test run. The fixture directly sets the atomic reason and therefore does **not** prove the checked-out worker-fault borrow handoff; an actual worker-fault fixture, including unavailable or multipage detail, remains necessary before claiming that coverage. After the patch is approved and applied, run each focused test through the registered Cargo tool with the relevant managed admission:

```text
repo tools exec --light cargo -- test --manifest-path 🧰️framework/Cargo.toml --locked -p semio-plugin-tests-10 close_worker_reason_matches_fixture
repo tools exec --light cargo -- test --manifest-path 🧰️framework/Cargo.toml --locked -p semio-plugin-tests-10 close_prior_outcome_discriminator_survives_session_drain
```

The scheduler may itself publish the exact preallocated `job-session.terminal-fault` on four consecutive over-ceiling nonterminal callbacks, a missing or backward clock, or sequence exhaustion; the captured prior-outcome message cannot identify which payload was emitted.


## Real scheduler fault-handoff candidate

`🗑️generated/close-worker-handoff.patch` adds a separate native test beside the neutral close-worker rows. It first obtains the existing paid `terminal_close_state` and installs a fresh ordinary close pump; an intentionally caught unwind poisons its empty cell mutex. The real `RuntimeCloseCleanupJob::advance_source` emits its authored cell-poison fault, `CleanupPublication` publishes it, and the actual `runtime_close_cleanup_pump_one` admits the original scheduler session, checks out the real fault, acknowledges and drains it. The candidate checks prior-outcome class, reason code 1, the static label and session drain, then retires the fixture caller. This targets the missing borrow-to-atomic handoff: direct assignment to `worker_reason` in the previous test cannot detect a missing or miswired checkout branch. The candidate requires the earlier reason patch and Rust unwinding on the native test target. It is an **uncompiled candidate**, not evidence that the fixture passes; the ordinary admission and paid retirement must be validated on execution. Read-only apply check against the current source passed as `20261221T072854491Z-59457-ucg1qg`.

After both source cuts publish and the patches are reviewed and applied, run `repo tools exec --light cargo -- test --manifest-path 🧰️framework/Cargo.toml --locked -p semio-plugin-tests-10 close_worker_reason_crosses_real_fault_checkout_and_drain` under the admitted build lane.

A genuine multipage payload can be constructed by the existing scheduler example at `🧰️framework/🔨️modules/🧵️job/🏃️headless/🧪️tests/🧭️supervision/🦀️.rs:21–76`: advance, append, seal and publish a `RetainedPayloadBuilder` fault exceeding `JOB_PAYLOAD_PAGE_BYTES` (16 KiB), then admit the fault. The close pump's stored scheduler is specifically `BatchJobSession<RuntimeCloseCleanupJob<PA>>`, whose `CleanupPublication` accepts bounded fault text from that concrete job, so the existing generic supervised job cannot simply be placed in its session. For end-to-end multipage coverage, extract the borrowed-view-to-reason operation into a small shared owner function called by the real close pump, then exercise that same function against the genuine checked-out multipage `JobOutcomeView::Fault` from a fixture scheduler and assert withheld code 0; retain the poisoned-cell test for the concrete pump integration. The payload's `single_page` returns `None` when the count differs from one (`📄️payload-pages-and-ledger/🦀️.rs:239–240`). There is no basis to claim multipage handling tested by the prepared patch.
