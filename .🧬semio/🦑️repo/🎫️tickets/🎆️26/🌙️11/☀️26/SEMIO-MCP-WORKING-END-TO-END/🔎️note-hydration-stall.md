# 🔎️ Note hydration stall (118/120, HydrateParent) - status 2026-12-09 15:40

Status: BLOCKED on the build, root cause not yet proven. No source change by this agent.

## What is established (from `stall-8` fault text and code reading)

- The stalled unit is `ActiveDocumentArchiveLoadPhase::HydrateParent` (`DocumentArchiveLoad`, ladder `advance_document_archive_load`, `Envelope` target).
- It is NOT a grant starvation at the ladder: the stall report says `demand=RetirementDemand{copy 0, capacity 8240, release 0, depth 4} funded=Some(true)` with grant items 1 037 443, copy 259 MB, capacity 133 MB, depth 64, fuel 99.8 M. The ladder runs `owner.step(cx, grant)` every turn and books `copied_items.max(1)` as progress, so the archive unit never reads as idle.
- Hence `RetainedPersistedDocumentHydration::step` returns `Pending(progress())` without moving `completed`. Candidate silent `Pending` exits, all using the step context's own `cx.retained_grant()` (narrower than the ladder grant) and not the ladder grant:
  - `fold_step_quote` -> `Ok(None)` (`fold_receiving_quote`: items <= scope headroom, copy < demand+headroom, depth/capacity/release short, fuel < work) in `advance_original_fold`;
  - the `fold_output` handoff guard in `advance_original_fold` (copy < size of fold owners, items 0, depth 0);
  - `step_bind_genesis` guards (`child.maximum_items==0`, `grant.maximum_copy_bytes < 2*size_of::<ArtifactEnvelope>`, `fuel <= envelope_copy`);
  - `begin_original_fold` quote.
- The new `hydration[phase= record= fold_completed= fold_job=completed/output_ready/rejection_ready ...]` diagnostic (hydration `diagnostic()` plus ladder `document_load_diagnostic`) distinguishes these; it is not yet in a component, so the exact exit is unconfirmed.

## Build attempts (note component)

| try | log | result |
| --- | --- | --- |
| 4 | `note-build-4.txt` | peer `semio_session` `project.json` `managedDeclaration` key (schema/consumer landed later) |
| 5 | `note-build-5.txt` | ran 2 h, compiled 722 units; final crate `semio_hub_note_component` waited 2770 s for a 4.5 GB cargo-growth grant (host memory), not a compile error; EXIT 1 |
| 6, 7 | `note-build-6.txt`, `note-build-7.txt` | exit 75: peer half-landed edits (`delete-breaker/🗑️ledger/🦀️.rs` missing; resident `consent/blocked` missing) |
| b-1..b-3 | `note-b-*.txt` (loop `🐚️build-retry.sh`, retries exit 75 every 5 min, max 8) | exit 75: peer `💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts` missing; `repo-mcp:install` failed on `delete-breaker/🦀️.rs: module ledger has no single matching file` |

The unit cache holds the 722 compiled units from try 5, so the next successful build should only need the final crate (needs ~6 GB headroom; run with no other cargo build).

## Next steps when the tree is buildable

1. Peers must land `delete-breaker/🗑️ledger/🦀️.rs` and `mcp/build/🟢️green/🟦️.ts`.
2. Note build, then `SEMIO_LOAD_TRACE=1 PROBE_STDERR=🗑️generated/stall-err-N.txt python3 🐍️probe-flow.py 🧪️flow-note-export-stall.jsonl 900`; read `hydration[...]` from the fault.
3. Fix the quote/guard that starves under `cx.retained_grant()` and add a native regression test for `RetainedPersistedDocumentHydration` with a narrow context grant (unit test in `🧪️tests/🔬️unit/🦀️.rs` of the hydration module).
4. Batched gateway -> note -> gis rebuild with the encoder agent's changes; final probes `flow-note-export-stall`, `flow-gis-create-stall`, `flow-e2e-fast`.

Probe verdicts: none run this session (no new component).

## Static trace of the silent Pending exits and a no-silent-wait fix (2026-12-09 evening)

Status: static reading only; no cargo build, `repo test-rust` NOT run (`repo-mcp:install` was running throughout). The exact exit is still not proven; the failure class is now removed.

### 1. How `cx.retained_grant()` relates to the ladder grant

- `step(cx, grant)` first narrows by `member_step_grant`: every axis is `min(ladder grant, cx.retained_grant())`. The fold, handoff, `begin` and the envelope branch of `step_bind_genesis` then read `cx.retained_grant()` directly, i.e. `min(turn issuance minus this turn's posted progress, policy slice, Source total, Source stock after holds)`. The ladder grant (1 037 443 items, 259 MB copy, 133 MB capacity) is therefore only an upper bound; it never proves the quote is fundable.
- A fresh turn starts with the full issuance, so a quote that is short only because of this turn's spending resolves next poll. The stall repeats at constant cost at every poll with zero `completed` progress, so the blocking quote is one a fresh turn cannot fund, which is exactly a quote above the turn's issued ceiling (`cx.original_turn_ceiling()`) or above something the receiving step can never be granted.

### 2. What the last 2 items need that the quote can never give

- Every receiving fold step is quoted and posted with `maximum_items: 1` (`fold_receiving_quote`, `HistoryFoldJob::original_step_demand`, and the Source's construction grant is exactly one item, asserted in the construction contract tests).
- `HistoryFoldJob::step_granted_result` returns `Pending` with default progress when `grant.maximum_items < pending_retirement_items` (and `cleanup_one` likewise), because a coroutine poll that completes drops every waiting frame at once and each needs an admitted item. `pending_retirement_items` counts every live `track`/`lease_actor`/`adopt_actor` frame. With a one-item step it can never be satisfied once two frames wait: a silent no-progress `Pending` forever, charged as ladder progress by `copied_items.max(1)`. That is the one structural way the last items of an Envelope fold can starve under a fully funded ladder grant.
- The other candidates (items, copy, capacity, release, depth, fuel axes of `fold_receiving_quote`; the handoff guard sizes; the `step_bind_genesis` envelope guard) are all silent `Pending`/`None` as well, and none compared its quote with the turn ceiling.

### 3. Fix (no silent refusal, either funded, waiting for stock, or a typed terminal fault)

- `🔁️fold/🦀️.rs` (hydration): new pure `fold_quote_verdict(need, fuel_need, step_items, remaining, fuel, ceiling, ceiling_fuel) -> FoldQuoteVerdict {Funded, Wait, Unfundable(FoldQuoteAxis)}` and `turn_quote_verdict(cx, ...)`. A quote above the issued ceiling on any axis, or `step_items > 1` (more frames than one receiving step is granted), is `Unfundable(axis)`: `axis.error()` is an `OwnershipLimit` `ValueError` naming the axis; only a quote short of the current stock but within the ceiling is `Wait`.
- `fold_receiving_quote` now returns `Result<Option<..>>` and is used by `begin_original_fold` and `fold_step_quote`; `Unfundable` becomes `original_failure` plus `reject(Replay)`, so the ladder fault text names the axis instead of the load stalling. The fold-output handoff guard and the envelope branch of `step_bind_genesis` (reject `Capacity`) use the same verdict.
- `HistoryFoldJob::original_step_items` (`🏗️birth/🎟️original/🦀️.rs`, replication crate): frames needed at once while the coroutine is polled, 1 for every cleanup/closed state.
- Re-exports in `💧️hydration/🦀️.rs`: `fold_quote_verdict`, `turn_quote_verdict`, `FoldQuoteAxis`, `FoldQuoteVerdict`.

### 4. Tests

- Fixture `💧️hydration/🧪️tests/🧫️fixtures/🪙️fold-quote/🔣️.json` (11 rows, language-agnostic: funded, wait, two large items above the step grant, items-per-step, items, capacity, release, depth, fuel).
- Rust test `a_fold_quote_beyond_the_step_grant_is_unfundable_instead_of_waiting_forever` in `💧️hydration/🧪️tests/🔬️unit/🦀️.rs` (crate `semio_os_store_document`, module `persisted_document_hydration`).
- Independent oracle `🐍️fold-quote-oracle.py` (Python `json`, no shared code): `11 rows, 0 failed`.
- Rust test result: NOT RUN (install running; no build allowed). Run when idle: `repo test-rust semio_os_store_document::persisted_document_hydration::tests::unit::a_fold_quote_beyond_the_step_grant_is_unfundable_instead_of_waiting_forever` (adjust the module path to the crate's test layout).

### 5. Limits and next step

- I did not prove statically that pending frames or the ceiling is what blocks the live 118/120 fold; nothing else in the code distinguishes the last two items. If the live probe now ends in a fault, its text carries the axis (`history fold quote needs more <axis> ...`): that axis is the answer, and the fold/grant sizing for it must then be raised (or the fold body changed to hold one frame at a time for `items-per-step`). If it still stalls with no fault, the exit is a legitimate `Wait` (stock short in a fresh turn) and the `hydration[...]` diagnostic plus `retained_axes_text` will locate it.
- Not compiled: all edits are unbuilt; expect to fix any type/visibility slip on the first build.
