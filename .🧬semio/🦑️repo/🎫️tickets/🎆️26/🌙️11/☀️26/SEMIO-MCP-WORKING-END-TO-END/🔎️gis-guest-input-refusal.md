# 🔎 GIS guest refuses its first ordinary turn: `InputFailure { input_returned: false }`

## Status

Cause of the refusal is NOT yet known. What is established, what was fixed, and what is in flight:

## Findings (certain)

- `artifact_create s.gis.gismap` fails on the first `Event::InstanceOpen` turn (`after 0 completed turns`), phase `Input`, with the guest receipt kind 7 `InputFailure`. The host never reaches the Poll phase.
- The 40 retries came from the probe, not the server: `flow-gis-5.jsonl` carries `attempts: 40, interval: 20`, and `🐍️probe-flow.py` retried on every error, including replies with `retryable: false`. Fixed: the probe stops retrying when the reply says `retryable: false`.
- `InputFailure` is emitted by the guest (`⚛️reactor/🎟️context/🌉️call/📤️receipt/🦀️.rs`, `dispatch_header_step`) when `inspect_input` finds a retained decoder failure view (decode outcome or settlement error, or a receiving refusal). In that same turn the guest had computed the cause kind (`OriginalActorInputReceiving::failure_kind`, carried by `InputAdmission { refusal }`), and then DROPPED it when it rewrote the receipt as `InputFailure { input_returned }`. The receipt wire (`SAC3`, byte 6) already has a refusal-code byte; kind 7 forced it to 0. So the host could only say "InputFailure" with no cause.
- The full cause (message, branch) stays in guest memory and is meant to be read through the failure service (`🖥️host/🔁️poll/🎛️session/⚠️failure.rs`, `AdmitActorInput` crossing). That service is only started for Poll-phase failures (`poll_failure_returning`, phases `ReleaseHeader`/`CloseOutput`); for an Input-phase failure `GuestPollSession` refuses at once (`refusal=poll.refusal_cause()`, "guest actor failure reference retained without a failure-service crossing") and the following cleanup returns `Poll still owns its original actor failure reference`. That is the `keeps its unretired guest Source` line printed after every attempt. The failure service itself ends in a placeholder (`Resume=>{}`), so the whole host crossing is still unfinished work; it is not completed here.

## Changes (this session)

1. `🐍️probe-flow.py`: stop retrying on `retryable: false`.
2. Receipt law: kind 7 `InputFailure` now carries the decoder's refusal kind in byte 6 (any of the nine codes; 0 = none), instead of being forced to 0:
   - `🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/📤️receipt/🦀️.rs` (`InputFailure { input_returned, refusal }`, writer, reader, `input_disposition`).
   - `🟦️.ts` decoder (kind 7 no longer requires `refusal === 0`).
   - Shared corpus `🧪️tests/🔣️.json` (`inputFailures`: refusal 2 and 5 valid, refusal 9 invalid), SQLite oracle and source assertion in `🧪️tests/🟦️.ts`, Rust law in `📦️packages/🦀️rust/tests/actor-receipt.rs`.
   - Guest `dispatch_header_step` keeps the `InputAdmission` refusal when it converts to `InputFailure`.
   - The host needs no change: `refusal_cause` already prints `last guest receipt {kind:?}`, which now includes `refusal: Some(..)`.

## Hypotheses still open (to be decided by the refusal kind)

- A work or capacity quote of the input decoder that the issued per-turn grant can never fund (kind `WorkLimit`, `OwnershipLimit`, `AllocationFailed`). Concurrent edits to `🧵️job/🛬️receiving/🎟️work`, `🧵️job/⏱️context/🛬️owned` and `🧵️job/📬️outcome/🪙️budget/📦️stock/🎟️scope` (08:17 today) change exactly this quoting; the GIS guest was built after them, the working note guest (build 37) before.
- A decode refusal of the wire itself (kind `InvalidValue`): the only gismap-specific input difference found is two capability grants (`artifacts.write`, `shell.navigate`) in `Event::InstanceOpen.capabilities`; every existing fixture row carries zero or one grant.

## Next

Rebuild the GIS guest (`semio-hub-gis-component:component:prototype`, log `scratchpad/gis6.*`), run `flow-gis-6.jsonl` (new artifact id) and read the `refusal` in the receipt, then fix the named cause.

## Update: after `gis7` and `mcp-rebuild6`

- Probe `flow-gis-6.jsonl` now fails `artifact_create` after 66 s with `original fixed actor receipt has an invalid scalar header or native extent` (the generic `invalid()` of the receipt crate, raised by one of the `OriginalActorFixedReceipt::read` callers); the guest cause is not yet visible.
- Static check: the guest writer and the host reader are the same code path (`write_to` and `read` in the receipt crate); kind 7 with a refusal byte is accepted by `read`, the TS decoder and the corpus (TS test passes). So a layout mismatch between the two is not visible in the source; a different invalid header is the open possibility.
- Change: `OriginalActorFixedReceipt::read` now reports the refused header exactly (`refused_header`: length, kind, flags, refusal code, reserved byte, escrow extent bytes, first 16 bytes). Host rebuild `mcp-rebuild7` started; rerun `flow-gis-6.jsonl` (new id) after it to read them.

## Root Cause of the Rejected Receipt (2026-12-06)

The GIS test on MCP rebuild 9 still failed with "original fixed actor receipt has an invalid scalar header or native extent", and without the header bytes. That error does not come from `OriginalActorFixedReceipt::read`, which now names the bytes. It comes from the generic `invalid()` in `validate_original_source_header_prefix` (`🎭️actor/🎟️retained-turn/📤️receipt/🦀️.rs`). That validator still required `authority.is_none()` for kind 7. Once `InputFailure` started carrying its refusal code in byte 6, every input refusal that names a cause was rejected as malformed.

**Fix:**
- The prefix rule for kind 7 is now `matches!(flags,0|2)`. The refusal code itself is still checked by `kind(bytes[6])`.
- The shared corpus test `input_failure_matches_the_shared_wire_return_proof_cases` (`📦️packages/🦀️rust/tests/actor-receipt.rs`) now also asserts that `validate_original_source_header_body` agrees with the full reader on every `inputFailures` row. That covers the 4 valid rows with refusal codes 0, 2 and 5.

With the host no longer rejecting the receipt, the next GIS test shows the guest's actual input refusal kind.

**Verified (2026-12-06 03:20):** `repo test-rust semio_framework_actor_receipt::actor-receipt::input_failure_tests::input_failure_matches_the_shared_wire_return_proof_cases` passes: 1 passed. The prefix check and the full reader agree on all 8 corpus rows.

## Real Refusal Visible (GIS Test 10, 2026-12-06)

With the prefix fix in MCP rebuild 10, the host decodes the GIS guest's receipt: `InputFailure { input_returned: false, refusal: Some(InvariantViolated) }`, phase Input, 8553 guest work units. Afterwards the host fails to close the instance: "guest actor failure reference retained without a failure-service crossing", then `InvariantViolated: Poll still owns its original actor failure reference` (`🔌️plugin/🖥️host/🔁️poll/🎛️session/🦀️.rs:190`). Both are being analysed; see [🔎️gis-first-input-refusal-paths.md](🔎️gis-first-input-refusal-paths.md).
