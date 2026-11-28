# VCS law crates compile and run again

Packages: `semio-os-vcs` (lib tests, 7 laws) and `semio-os-vcs-tests` (companion, 46 laws), both native, private `C:\t\vt`, `-j 3`. Scripts here: `vcs-law-run.sh`, `vcs-law-store-run.sh`, `vcs-law-errors.py`, `vcs-law-failures.py`.

## Result
- `semio-os-vcs` lib: 7 of 7. `semio-os-vcs-tests`: 46 of 46 (first compile: 21 and 71 errors, no law ran).
- Store bin-01 / bin-05: see the status block at the end.

## 1. Compile errors (all stale tests, no product API was wrong)
Categories: grant-shaped calls where owners now take `&mut RetainedAllocationEffect` (`close_step`, `advance`, `begin_granted`, `step_granted`, `ControlledRetirement::step`); `RetainedWorkOutcome` vs `RetainedWorkPoll`; `work` is `u128`; ledger read API renamed to `*_into` with a reply and an explicit `body`; `retain_read` projections replaced by `RetainedOwnedProjectionAdmission` and `RetainedNativeFieldProjection`; `RetireOwned` is `retirement_seed`/cursor based; the `ArtifactOwnedValueRetirementFactory` impl gained `retire_owned_demands` and reply-shaped methods; `SharedControlledRetirement::lease` is gone (a group view retires through `FactoryAuthority::new`); `NativeEncodeAllocationPort` no longer exists.

## 2. Rewrite
Shared harness: `vcs/🧪️tests/⏱️effect/🦀️.rs` re-exports the tool-run `paid`/`bank` harness (one copy) and adds `effected`, `closed`, `advanced` (effect-shaped owner turns run inside a real original producer invocation, heap and Work observed). The tool-run harness gained `paid_bounded` (explicit Work bound; `paid` delegates). Mounted in the lib and the companion; dev-dependencies added (`effect-bank`, `clone-source-testing`).
Rewritten: history-ledger retirement, page-stack push, group visibility, replacements, the whole `🔗️read/🧪️tests`, checkpoint-identity original laws (tests, commit-facts, repin-facts, repin-alternative), entity-identity control receiving laws, and the two companion wrapper imports.

## 3. Decisions (law or product wrong)
- Unit law `fixed_history_ledger_vacancies...`: hard-coded slot 3 as interior. The page now holds 4 slots (slot size grew), so slot 3 is the last. Law was wrong; interior index is derived.
- Ledger retirement `grant()` summed copy and capacity against 4096. They are independent grant currencies and sibling laws check per axis. Law was wrong; now per axis.
- Entity identity retirement-frame law asserted `capacity > 0` for an 8-byte `Vec<u8>`. Cold owners (`❄️`) now retire in one release item with no frame, by design. Law split: cold (capacity 0) and a new warm `Vec<String>` leg that must charge the frame to `received_retirement`.
- Read-birth loops of 10 turns: a birth now takes about 34 turns. Bounds raised to 1000, cancelled-birth cutoffs widened.
- Return blocked while projections are open: product no longer errors `WorkLimit`, it denies with zero progress. Law accepts a no-progress denial or a `WorkLimit` refusal, never completion or heap.
- Element projections of `Vec<String>` use `RetainedNativeFieldProjection` accessors for index 0 to 2 (corpus maximum).
- Projected-source law now drives `admit_projected` (refusal handback per denied axis, then close through the actual authority).
- Snapshot-read laws (item 4): they exercise `SnapshotReadRegistryHandle`/`ErasedSnapshotRead` (value `📸️snapshot/👁️read` and store registry) and use store test support. The vcs `🔗️read` module is the history ledger original-slot read, unrelated to snapshot slots, and vcs does not depend on them. Domain home is the snapshot-read crate, whose own lib tests are separately uncompilable (121 errors, other scope). Nothing moved; one copy stays in bin-01.

## 4. Real defects fixed
1. `🎮️controlled` `cold_bytes` carried a peer's temporary `[DEBUG]` `std::env::var_os("L3D_TRACE")` lookup, which allocated 20 bytes on every quote and broke every heap-equals-progress law (7 quotes gave 140). Removed (it was an uncommitted debug trace in the hot path).
2. `LedgerRetirement::demand` quoted the captured-issuer payload admission without its copy bytes (`FactoryOwnedRetirement::original_admission_demands`): an exact-quote grant was denied forever. Quote fixed.
3. `LedgerRetirement` treated "captured factory present" as "read returned"; the issuer alias comes back before the original, so `remove_key` failed ("returned original history slot changed"). Now it keeps returning while the slot is still the head of the read list.
4. `LedgerRetirement` did not quote Work, so the controlled core funded 1 unit and the native factory ticket (Work proportional to the payload) was refused without error: livelock. Added `next_computational_work` mirroring `demand`.

## Files
Product: `🌿️vcs/🗃️history-ledger/♻️retirement/🦀️.rs`, `🌱️value/♻️retirement/🎮️controlled/🦀️.rs` (debug removal). Tests and harness as listed in section 2; `🔨️modules/⏯️tool-run/🧪️tests/⏱️effect/🦀️.rs` (`paid_bounded`).
