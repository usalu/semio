# 🔎️ GIS First-Input Refusal Paths: Which Refusal Kind, Why GIS and Not Note

Read-only static analysis. Paths below are relative to `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/` unless stated.

## Path to InputFailure

1. Host sends `Event::InstanceOpen` as the first `AdmitActorInput` (`🎭️exports/🦀️.rs`, input slot creation). The limits come from the host grant: `JsonReadLimits{maximum_bytes: grant.maximum_copy_bytes, maximum_allocation_bytes: grant.maximum_capacity_bytes, maximum_depth, maximum_items}`.
2. `OriginalActorInputReceiving::advance_in_turn` first tries the canonical fast path `📥️input/📡️wire/🚪️ordinary-open.rs` (`advance`). Anything else falls to the generic JSON decoder (`OriginalJsonOutputSource`).
3. If the decoder fails, `failure_kind()` (`📥️input/🦀️.rs`) returns the kind (primary value error, receiving `primary`, `quote_refusal` or `allocation_refusal`). `🎭️exports/🦀️.rs` stores it in `InputAdmission{refusal}`. `dispatch_header_step` (`📤️receipt/🦀️.rs`) rewrites it to `InputFailure{input_returned, refusal: cause}`. A kind-0 refusal means the failure carried no kind.

## The GIS versus note difference (the only one found on this path)

- The host builds `InstanceOpen.capabilities` from `descriptor.capabilityRequests` (`🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🧩️instances/🦀️.rs:80-101`).
  - Note: 1 request (`artifacts.write`).
  - GIS: 2 requests (`artifacts.write`, `shell.navigate`).
  - Assets (no `assets` key in either descriptor), config and quotas (`{}`) are identical.
- The fast path decodes only 0 or 1 grants: `grant: Option<(&str,&str)>`, then it requires `],"quotas":{}}}` right after the first `}`. Its fixtures (`📥️input/🧪️tests/ordinary-open.json`) have only "with grant" and "without grants" rows.
- GIS's two-grant opening is not canonical. It is routed to the generic decoder, which the note guest never uses for its open. That decoder is funded by the host operation grant (`issue_native_poll`: `maximum_bytes = root.max_patch_bytes`, `maximum_allocation_bytes = operation.maximum_capacity_bytes`, `maximum_items`, `maximum_depth`). The grant is the same for both plugins.
- The manifest size (GIS 1.8 MB versus note 249 KB) is not on this wire. The wire is about 400 bytes either way.

## Table

| Refusal kind | Condition | GIS versus note | Candidate fix |
|---|---|---|---|
| 0 none | Failure view exists but `failure_kind()` finds no kind (settlement or receiving failure without a value error). | Same generic path; GIS only. | Make `failure_kind` total, or add a diagnostic message. |
| 1 InvalidValue | The generic decoder refuses the wire: a serde or pack mismatch for `capabilities[1]`, or the typed `ActorInput` receiver. | Only GIS reaches it, since note's wire is canonical. | Extend the fast path (below), then fuzz-compare with serde. |
| 2 Canceled | `budget.cancelled` set. `failure_kind` is only read when `!cancelled`, so it should not occur. | None. | None. |
| 3 OwnershipLimit | Decoder quote: retained capacity or items exceed `grant.maximum_capacity_bytes` / `maximum_items`, or `owned` (`policy.maximum_owned_bytes`) is too small for the parser frame plus 2 `BrokerCapabilityGrant`. | The fast path charges only about 7 items; the generic path charges parser, typed receiver and Vec growth. | Same fix; also check `host.operation` grant sizes. |
| 4 AllocationFailed | `try_reserve_exact` failure while receiving the 2-element capabilities Vec, or the quote against capacity. | Same. | Same. |
| 5 WorkLimit | The per-turn work quote of the generic decoder (`🧵️job/📬️outcome/🪙️budget/...`, recently edited) cannot be funded by one turn. `advance_in_turn` loops until yield or fuel. | Same. | Same; verify the quote against `host.operation` work. |
| 6-8 Depth, UnsupportedOwner, InvariantViolated | Depth over the grant (`maximum_depth` must be at least 8), unsupported owner of the receiver, or an internal invariant. | Same. | Per message. |

## Ranked best guess

1. Kinds 3, 4 or 5, from the generic decoder being underfunded or mis-quoted. The generic open path is not exercised by any existing MCP guest. Evidence: the only structural difference is the second grant, and `turn-budget` quoting was edited just before the GIS build.
2. Kind 1, a latent decode bug in the generic path for a capabilities array of length 2. The unit tests (`🧪️tests/🦀️.rs`) decode only one grant.
3. Kind 0, an unreported cause.

## Clean fix (for any of 1-5)

Generalize `ordinary-open.rs` to N grants:
- `grant: &[(id,scope)]`, parsed in a loop with `,` separators.
- `quote()` scales `copied_items`, strings and capacity by N.
- `publish()` reserves N.
- Add fixture rows (`two grants`, `three grants`) to `ordinary-open.json`. The test already asserts equality with serde, which is the third-party cross-check.
- Add a `MAXIMUM_BYTES` check (2048 is ample).

Diagnostic confirmation without code changes: temporarily trim GIS `capabilityRequests` to one entry. If the refusal vanishes, the cause is confirmed. The kind byte from the next run then names the fallback decoder failure.

## Update: Rebuild 10 Reports `InvariantViolated` (2026-12-06)

The prediction was kinds 3, 4 or 5 or 1; the observed refusal is kind 8, `InvariantViolated`. The generic-decoder route is still the one that explains the GIS-versus-note difference, but the kind is a generic engine invariant, not a quota.

- Which invariant cannot be named statically. Candidates: `original local receiver request changed`, `string byte allocator exceeded original capacity`, `native receiver witness changed original Work Source` (in `🔨️modules/🌱️value/🛬️decode/🧳️owned/🌳️value/🦀️.rs`). Guest input bookkeeping (`prepare_poll_event`, `single_kernel_event`, `invalid()` in `📥️input/🦀️.rs`) is ruled out by the single event and `input_returned: false` with 8553 spent work units.
- Retained-schema decode diagnostics (`🎒️pack/🔤️json/📥️retained/🧬️schema/*`) are all hard-coded `InvariantViolated`; if `ActorInput` goes through them, a malformed wire reads as an invariant failure.
- The N-grant fast path (`🩹️gis-open-grants/`) keeps GIS's 2-grant open off the generic decoder. Decisive check: the decode-turns test with the new 2, 3 and 8-grant rows, which also run through the generic path.
- Host: the failure service starts only at `CloseOutput`. An Input-phase `InputFailure` never starts it, so `acknowledge` refuses and cleanup then fails with "Poll still owns its original actor failure reference". Details and the required phase edge are in `🩹️gis-open-grants/README.md`; no host patch was written because the continuation after `Resume` is undefined for Input.
