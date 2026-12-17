# Fix: `ownershipLimit` in `quick::history_edits_end_to_end` (bitmap, grid3d)

Status: code and tests are written, but nothing has been compiled or run. Every build is still queued behind the shared build lock. All test counts below are therefore "not yet run". The root cause is a strong inference, not a runtime-verified fact.

## Where the error comes from

- The text `funded final payload extent cannot extend or reallocate` exists only in `PagedList` (`🧰️framework/🔨️modules/🌱️value/📋️list/🦀️.rs`, `next_page_allocation_bytes_for_limit`).
- It is raised when a quote asks a list to grow while its final page was funded exactly (`capacity % page_items != 0`).
- That is by design. The paged list contract is: an exactly funded partial final page cannot extend, and a list that must keep growing is funded with `whole_page_extent`. The test `whole_page_extent_lets_an_open_list_keep_growing_page_by_page` pins this contract.
- It is not an undo-depth cap, an entity quota or a per-artifact limit. No history depth limit is involved.
- The failure trace is `PluginLifecycleFailure`, `value.refusal`, `ownershipLimit`, raised while the app advances typed operation publication with history `Replaying`. The maintenance stage label reads `store-replacement.quote`, but `replacement_target=None`, so that label is stale. The error comes from a quote, not from a step.

## Why the history edit hits it

- The replay publication builds a canonical backbone batch message with `OriginalHistoryBatchMessage` (`store/🧵️operation-wire/📜️history/📤️batch`). The transition producer, `OriginalHistoryTransitionPayload`, is the same shape.
- Both stream into `ArtifactPreparedOperationOutput`. That output is a `PagedList<u8>` funded exactly to `maximum_payload_bytes` (262,144 for `DOCUMENT_BACKBONE_BATCH_MAXIMUM_PAYLOAD_BYTES`) through `reserve_exact_capacity_one`.
- `append` already refused an overflowing fragment with `operation output payload extent exhausted`.
- `append_demands` (the quote that runs first) did not check the extent. It called `next_reserve_depth_demand()` unconditionally. Once the output is full and the fragment still has pending bytes, that quote read the exactly funded final page and failed with the misleading `funded final payload extent cannot extend`.
- The producers' runtime diagnostics (`history-wire cap owner=...`) sat behind the quote in `advance`, so they never ran. That is why the earlier ticket `RASTER-PLUGIN-END-TO-END/🔎️history-replay-output-extent.md` could not discriminate. Its failure showed the exhausted message because the quote check had not been added then.
- So the evidence for the quoting site is circumstantial. It rests on the history `Replaying` stage, the quote-time failure, and the identical earlier failure of this very test reporting `operation output payload extent exhausted`. It is not proven by a run.

## What is wrong: the limit or the test?

Neither the limit nor the test is wrong yet:

- The committed mutation fixtures of bitmap and grid3d are tiny (largest 1,678 bytes; grid3d at most 357 bytes). That is far below the 262,144 byte bound. The bound is therefore not simply "too small for the test".
- The real open question is why the output reaches its bound at all: genuine large source, or repeated or inconsistent streaming.
- The now-reachable diagnostics print that discriminator. Run with `SEMIO_RUNTIME_DIAGNOSTICS=1` and look for `history-wire cap owner=envelope-batch ... source_payload_bytes=... current=... pending=... bound=...` and `history-wire cap owner=transition ... measured=...`.
  - If `source_payload_bytes` or `measured` is above the bound: the source is genuinely large. The long-term fix is then to refuse oversized mutations at authoring time, or to chunk them into several atomic batches. The 256 KiB wire bound is a protocol limit and must not be raised blindly.
  - If it is small while `current` is large: the producer re-streams, which is a producer bug to fix, with no limit change.
- No limit was changed. Undo and redo stay unbounded in depth.

## Fix applied (framework, exhaustion made honest and diagnosable)

- `store/🧵️operation-wire/📦️output/🦀️.rs`: a new private `admit_extent(fragment)` runs first in both `append_demands` and `append`.
  - An overflowing fragment is refused with `OwnershipLimit` and `operation output payload extent exhausted`, before any page quote touches the exact final page.
  - Under `SEMIO_RUNTIME_DIAGNOSTICS` it prints `operation output extent at <caller>: current= fragment= bound=`. `append_demands` is `#[track_caller]`, so the line names the producer.
- `store/🧵️operation-wire/📜️history/📤️batch/🦀️.rs` and `.../📜️history/🦀️.rs`: the producer diagnostics moved ahead of `self.demands(..)` so they fire when the extent is exhausted.

This turns a misleading framework refusal into the precise one and exposes the producer data needed to decide between "chunk or reject large edits" and "fix the re-streaming". It does not by itself make the test pass if the output genuinely overflows.

## Tests (added with the fix; the fix was applied first, so they were not seen failing)

- Fixture, language-agnostic: `store/🧵️operation-wire/📦️output/🧪️tests/🧫️fixtures/🔣️.json`, new key `exhaustion` (max payload 5000 bytes, so the final page is a partial 904 bytes; fragments 1 and 64; expected kind `ownershipLimit`, expected reason text). A non-Rust implementation can consume the same JSON.
- Test: `prepared_operation_output_refuses_an_overflowing_fragment_as_an_exhausted_extent` in `store/🧵️operation-wire/🧪️tests/🦀️.rs`. It fills the output to the exact bound, then asserts that both the quote and the append refuse with that kind and reason, and that the output closes terminal-empty. The oracle is the independent formula: remaining extent equals max minus length, and the final page is partial.
- Third-party oracle: not added (no library offers an equivalent paged exact-extent output). The oracle is the formula above.
- Callers checked: other `append_demands` callers are `📤️edit`, `🧳️original`, `📜️history` batch and transition. They pass the pending fragment, so the new check only trips when the append itself would fail. The `ArtifactPreparedOperations` and `original-outbox` lists have their own guards and were not changed.

## Test counts

| Run | Crate | Result |
| --- | --- | --- |
| `semio-os-store-operation-wire` (repo root workspace) | not yet run | queued |
| `semio-s-artifact-wfc-bitmap-tests history_edits_end_to_end` | not yet run | queued |
| grid3d, grid2d, wfc2d, wfc3d | not yet run | after the bitmap diagnostics |

## Where the pending runs write their results

- Runner scripts and outputs: `🗑️generated/own/` in this ticket folder, retry every 10 minutes for up to 4 hours.
  - `bitmap-run2.txt`: bitmap editor test, with `SEMIO_RUNTIME_DIAGNOSTICS=1`.
  - `wire-run3.txt`: operation-wire crate (run from the repo root; the crate is excluded from the `🧰️framework` workspace).
- First attempt (`bitmap-run1.txt.attempt`) compiled until another agent's in-progress `OriginalMediaWireCommit` change broke `semio-framework-kernel-json`. That error is unrelated to this work.
- Delete `🗑️generated/` when done, per project rules.

## Build infrastructure incidents

- The shared build lock directory was left empty, with no pid file, twice (19:50 and 20:33). Neither the old nor the new lock script clears a pid-less lock, so all waiters stalled. I removed it with `rmdir` after confirming no cargo was running.
- The lock script was replaced at 19:34 by a FIFO variant, while old-style waiters are still running. The two disciplines race, which is the likely cause of the pid-less locks.
