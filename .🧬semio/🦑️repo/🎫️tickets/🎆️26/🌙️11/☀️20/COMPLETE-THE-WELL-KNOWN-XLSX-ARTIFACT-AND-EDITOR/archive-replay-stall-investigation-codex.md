# Archive Replay Stall Investigation

The observed terminal stall had an archive fault target while the replacement was still initializing and uncancelled. The archive owns the cancellation and acknowledgement of that replacement in `drive_document_archive_terminal`; it cannot finish fault cleanup until that stage runs. The reported zero-item grant was sampled after maintenance and does not prove that the replacement began the turn unfunded.

The host stall observer uses completed records and hydration sequence, but not separately paid replacement progress. It faults after 64 unchanged polls. Whether that policy is implicated in this case requires the actual retained fault and the maintenance trail. The initial diagnostic omitted the retained fault bytes; a diagnostic probe adds them.

The capacity regression was rebuilt successfully and is running.

## Captured original fault and change

The diagnostic replay reproduced 2 numeric passes and the shared-text failure. The original fault was the 64-poll starvation policy, not a document decoder refusal: the trace showed a one-item loan, archive stage 24 starved at its 16-item floor, and an earlier replacement stage 14 posting paid progress. The bounded trail does not establish that the replacement continued moving for all 64 polls; the status witness did not track that work independently.

The selected archive and its exact replacement now restart both stall witnesses on nonempty paid progress. Terminal archive cleanup uses a one-item floor only while a faulted or cancelled load retains its replacement handle; normal archive phases retain the 16-item floor and all other quoted currencies. Diagnostic fault bytes are bounded to 4096 bytes.

The neutral fixture covers exact terminal item admission, paid archive and selected-replacement progress, unrelated and unpaid work, and existing unchanged-poll expiry. The independent SQLite oracle passed all seven added checks. The focused Rust/mounted run is queued behind other native builds and has not yet verified the implementation.

## Mounted retest and phase floor

The first change compiled and the 512-cell shared-text archive passed, but the maximum case reproduced the same original 64-poll starvation fault and 45,000-turn cleanup stall. The first change alone is therefore insufficient. In the exact `AwaitingMembers` phase with a still-initializing matching replacement, the archive turn only records replacement progress and returns empty; it now has a one-item floor for that exact state. The same floor remains in force when a faulted or cancelled archive must ask its replacement to cancel. All other phases retain the prior 16-item floor. The runnable check and starvation diagnosis use the same phase-specific floor. A focused policy plus mounted retest has been queued.

The replacement initializer was in worker `Idle`; the silent gate named `receiving:quantum-clipped-by-turn-limit`. A subsequent real worker progress receipt must be distinguished from historic trail entries. No evidence yet establishes that the phase-floor adjustment fixes the replacement admission.

## Receiving scope follow-up

The floor retest still failed at 16,384 shared-text cells: the retained fault shows the matching replacement initializing and `receiving:quantum-clipped-by-turn-limit`; subsequent terminal cleanup had zero remaining items and never requested replacement cancellation. In `🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs`, `admit_scope` posts its setup receipt before the second `native_scope_quantum()` check, so a paid top-up can be followed by this refusal without entering the scope body. The retained trace does not establish whether repeated top-ups or another stage exhausted the enclosing grant. A correction needs the exact owner and receipt evidence; changing the floor alone cannot mint a cancellation grant. No accounting change or successful mounted verification was made in this follow-up.

A bounded runtime diagnostic now captures the exact clipping check after admission: whether the scope was newly claimed, the actual setup receipt and work, held and wanted stock, quoted quantum, remaining native limit, and physical and reserved progress. It runs only with runtime diagnostics enabled and samples every 1,024 occurrences. A fresh focused mounted run is required to establish which receipt consumes the grant; no fix has yet been inferred from historic trail entries.

## Deterministic scope planning edge

A staged regression uses 64 fresh items, 50 held items and insufficient held work. The soft physical quote with exact work requires a one-item top-up, but the prior `OriginalReturnScopePlan` may still plan a 64-item body: it counted held stock when funding the body without also bounding that body by fresh items after setup. The post-admission `native_scope_quantum` sees at most 63 items after the posted receipt and can reject the body. An independent SQLite calculation gives 64 items for the old expression and 63 for the staged expression. The staged correction bounds only a soft body quote by the fresh item and copy-byte limits after setup; exact physical quotes and pending-recovery behavior are untouched. It does not establish that the mounted case used this quote mode or that this correction resolves the observed replay.

`repo stage test` was cancelled while building its initial overlay; it produced no test result. Capacity status showed 3,164 MB available against a 3,276 MB floor, swap pressure, and hard disk reclaim. The correction and neutral fixture remain staged under `🗑️generated/archive-scope-stage` and require a successful focused scope test and mounted trace before landing.

## Staged native policy and preparation refinement

The staged scope plan now keeps Source stock availability separate from the native body limit and subtracts the prospective setup receipt and work from the latter. It clamps soft axes and work only while the indivisible floor remains funded. A quote that fits the original native limit but cannot share the turn with setup yields a preparation-only turn: the actual stock admission and reserved-control receipt remain accounted, and the producer is not invoked. A truly oversized exact physical or work quote waits before stock admission. Pending recovery bypasses this body constraint, and held scopes with zero setup retain their fast path. Adaptive work-refusal observations are left to the actual callback.

Staged neutral cases and Rust laws cover a narrower native policy, all setup axes, work, zero-setup held scopes, floor preparation, exact physical and work preparation/refusal, and pending recovery. Independent SQLite calculations reproduced the staged expected all-axis values (39, 790, 78, 67, 85) and unchanged held values (64, 1000, 100, 100, 100). These are not a compile or mounted replay result; no heavy test was launched while the host remained under the previously recorded capacity pressure. The implementation and laws remain staged for review and verification.

## One-item and one-work preparation

The fuller isolated candidate applies the native policy independently of stock. The preparation-only path also covers a soft quote when a valid receipt uses the last available item or Work unit. It checks every setup axis against the native limit before issuing the receipt. An already-funded scope can run on a single item without a separate setup turn. SQLite independently reproduced all six preparation, run and denial cases. The native scope and mounted replay verifications remain outstanding.
