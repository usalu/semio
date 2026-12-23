# Receiving speed of provisional mutations (2026-12-22)

## Cause
Each host turn performed one decoder action: one parser token or payload byte of the pack record body (RemodelingMutation uses the raw pack-value **body** cursor, not a pack document), and one tick-receive phase. A 95 KB `append-content` op therefore needed on the order of 330,000 turns (measured before: cursor position 611 → 1192 in 2,048 turns ≈ 3.5 turns per byte).

## Change
- Pack-value and tagged receiving cursors get `step_batched`: many parser actions under one funded step, at most 65,536 work, cancellation and deadline checked between actions.
- Byte payloads are copied as runs from the contiguous source (`take_byte_run`), at most 4,096 bytes before the next checkpoint.
- Decoded-byte payment uses the grant's copy page instead of 4,096-byte pages.
- `receive_with_domain`, `refold`, `prepare_finalization` and the Publishing phase repeat their one-step work while the turn still moves and has not asked to yield.
- A refused publication preparation is raised as a fault instead of being ignored.
- The 64-item policy and the tests' idle limit are unchanged.

## Turns, after
Law `original_pack_value_receives_a_large_operation_in_a_bounded_number_of_turns` (fixture `🧺️batched-turns.json`, oracle: the non-retained `decode_op`; cancellation between turns included):

| operation | wire bytes | turns | bound |
|---|---|---|---|
| 16 leaves of octets | 96,064 | 7 | 16 |
| 16 leaves of numbers | 163,904 | 19 | 24 |

Estimate for a 10 MB result at ~95 KB per op (~110 ops): about 800 (octets) to 2,100 (numbers) decode turns, from the law's per-op figures; not measured in the editor.

## Editor tests
- `synthetic_orbit` (built 21:15): both big examples receive all their output and reach `Finalizing`; `reconstructs_the_synthetic_orbit_against_ground_truth` and `a_finalized_reconstruction_is_one_undoable_edit` fail there with no published progress for 4096 turns. `an_unregistrable_capture_completes_without_cameras` was stopped by hand after 24 minutes, still receiving ticks; it has no result.
- `a_finalized_reconstruction` alone with `SEMIO_RUNTIME_DIAGNOSTICS=1`: same failure after 930 s; no `batch publication blocked` line.

## Finalize stall (after decoding)
- Observed: after the last publishing advance (43 advances, no items copied, never `Blocked`) the run stays `Finalizing` with 34 work units per turn and no published progress; the 443-change capture stalls the same way.
- Ruled out: `PreparationRefused` (now a fault, never raised) and the one-per-turn draining of snapshot read returns (now drained inline; counters and stall unchanged).
- Suspected (not yet confirmed by a run): `Closing` did one `close_step` per host turn. The coordinating agent made that arm loop within the turn. No debugger evidence: every lldb launch or attach hung on this machine.
- Added here: a `run_frontier` component that rises as closing retires operations rows; a stall message printing finalize phase, publication state and retirement demand; a closing-turn bound (`maximumClosingTurns`) in the large-finalize law.

## Retirement before refold and finalize (2026-12-23)
- The coordinating agent made `retire_tool_runs_until` loop within the turn; `Closing` looping alone did not change the stall.
- Code reading: an open finalize publication cannot block a snapshot-alias retirement (`ArcRootRetirement::admit` needs a capacity grant and work units only). A silent permanent wait is possible when a demand exceeds every turn's ceiling, or when a nested job or publication close keeps returning no progress. `ToolRunLedger::retire_step` now raises `WorkLimit` for the first case.
- The large-finalize law also bounds the turns with retiring owners (`maximumRetiringTurns`).
- `semio-plugin-tests-05-5` missed two dependencies (`semio-plugin-decl-tool-records`, `semio-plugin-decl-viewer-actions`); added.

## Open points
- The large-finalize law has never run: `semio-plugin-tests-13` does not build, because `semio-plugin-tests-05-4` has unresolved imports and calls the missing `request_composed_result`. The bounds 8000 / 256 / 4000 are unmeasured.
- The closing, publishing and retirement loops, both refusal faults and the drain change have no passing law.
- `an_unregistrable_capture…` now expects a different outcome (`noCameraRegistered`, changed by another agent).
- The other `semio-os-dsl` tests and the tool-run crates were not run; only the decode law was.

## Finalize reproduction without reconstruction (2026-12-23)

`sh 🐍️scripted-finalize.sh ops,leaves,bytes …` overlays a scripted run job on the frozen copy (`🐍️scripted-finalize-overlay.py`, never the live tree) and runs start → complete → finalize per case. Binary kept in `🗑️generated/scripted/editor`; re-run it with `SEMIO_SCRIPTED_RUN=<case> … scripted_run_finalizes`.

Measured with `publish_tool_run` already on `with_native_receiving_exact`:

- pass: 1×1×64 B, 22×1×64 B, 1×1×4 KiB, 1×6×4 KiB, 1×12×2 KiB
- stall (no published progress): 1×7×4 KiB, 1×14×2 KiB, 1×16×4 KiB, 2×16×4 KiB, 22×16×4 KiB. The exact quote (32 items, 524288 copy, 8 MiB capacity, 524288 release, 65536 work) runs every turn and consumes nothing.
- fault `job child receipt exceeds original remaining retained grant`: 2×6×4 KiB, 22×6×4 KiB

## Receiving calls that can starve on a held scope's remainder

Non-exact calls clip quoted work to the held remainder (`📦️stock/🎟️scope`, `quote_mode`).

- `🏪️store/🧩️composition/🚪️open/🏭️operation/🫴️ordinal` l.179: pins `units` while pending and returns when `units > work`.
- `🔌️plugin/👷️job/🛬️receiving/📥️pack` l.42: pinned `units`, `_quoted` clips work, the receiver still gets the pinned units.
- `🔌️plugin/⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/metadata.rs` l.74-75: pinned `self.units`, unquoted call.
- `🔌️plugin/⏯️tool-run/🎞️tick/🎮️operations` l.56, l.65: floor declares bytes and depth, no work.
- `🔌️plugin/🪟️window/🎚️config/📥️retained/📦️typed-pack-load/🛬️native` l.44, l.69: `Default` floor; effects return `None` when work ≤ `ORIGINAL_INVOCATION_WORK`.
- `🔌️plugin/⏪️time-travel/🗄️store-state` l.82, l.92, `🏪️store/🕰️history/🏁️replay` l.50, `🧩️composition/…/🫴️record` l.58, `🧵️operation-wire/🧳️replacement` l.133: work handed to the step, none declared (need not determined).

Not applied: in `🧵️job/⏱️context` let `with_native_receiving_quoted[_work]` pass a work-refusal slot to `original_receiving_outcome_exact`, which selects `quote_work_exact`, so the quoted work becomes the declared minimum and a smaller held scope is topped up.
