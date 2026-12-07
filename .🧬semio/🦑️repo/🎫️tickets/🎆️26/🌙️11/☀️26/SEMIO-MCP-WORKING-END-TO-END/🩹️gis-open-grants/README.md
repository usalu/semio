# 🩹️ Generalize the Ordinary-Open Fast Path to N Grants

Apply from the repo root (not applied yet; a component build is compiling from the live tree):

    patch -p0 < $T/🩹️gis-open-grants/ordinary-open.rs.patch
    patch -p0 < $T/🩹️gis-open-grants/ordinary-open.json.patch

Both patches were dry-run against the live files with `patch -p0 --dry-run`. Nothing was compiled or tested.

## Changes

`ordinary-open.rs.patch` (`📥️input/📡️wire/🚪️ordinary-open.rs`):
- New `MAXIMUM_GRANTS = 8`. `Open` carries `grants: [(&str,&str); 8]` plus `count`, with no heap use while decoding.
- `decode` loops over `{"token":"0","id":..,"scope":..}` separated by `,`. A ninth grant, or a trailing comma, returns `None`, so the generic decoder handles it.
- `quote` scales linearly: items `4 + 3N`, strings `2 + 2N`, capacity `Event + N*BrokerCapabilityGrant + text`. N = 0 and N = 1 give the previous 4 and 7 items and the same bytes.
- `publish` reserves N once, then pushes, posts and copies per grant. This is the same per-grant charge as before.
- New docstring `granted()`. The unit test now compares all grants, not only the first.
- The bound is the fuel-predictable quote: decode cost is at most the wire length (already capped at `MAXIMUM_BYTES = 2048`), and the quote is capped by 8 grants.

`ordinary-open.json.patch` (the shared fixture): new valid rows `ordinary with two grants` (canonical), `... three grants` (canonical), `... maximum grants` (8, canonical) and `... over maximum grants` (9, `canonical: false`, still `valid: true` against serde).

## Tests

- `ordinary_open_matches_serde_and_preserves_every_field` (same file) compares every row against `serde_json::from_slice::<ActorInput>` (the third-party oracle) and asserts the grant list equality and canonical flag.
- `ordinary_open_owns_exact_event_and_retires_its_capacity` (`🧪️tests/📏️decode-turns/🦀️.rs`) runs every canonical row twice, once fast and once with a leading space that forces the generic path. It asserts equal events, `direct.work == direct.fuel`, `direct.work < generic.work`, and capacity retained equal to released. The new rows therefore also exercise the generic path with 2, 3 and 8 grants, which is where the GIS refusal is suspected.
- Run: `repo test-rust` for the `semio_plugin_actor_input_wire` ordinary-open test and for the `decode-turns` test of the reactor `call` crate. Not run here.

## Affected crates and components

- Crate `semio_plugin_actor_input_wire` (module `ordinary_open`), consumed by `OriginalActorInputReceiving` (`📥️input/🦀️.rs`, line 237).
- Every guest Wasm component that embeds the reactor `call` crate through `semio-hub-*-component`: note, stdio, stdio-text, GIS, the other plugin compositions, and the hub. The host side needs no change. Only guests with two or more capability requests change behavior (GIS today); others keep the same wire acceptance. Rebuild all guests, since the receipts of the first turn change for them.

## Separate generic-path bug?

None found by static reading: the generic decoder is the same code the existing test already compares with the fast path for one grant. I cannot rule out a latent defect for two or more grants. If the GIS refusal persists after this patch, it is a different cause, and the refusal kind byte then names it. The new rows with a leading space in the decode-turns test are the check. No extra fix is included.

## Follow-up After MCP Rebuild 10: `InputFailure { refusal: Some(InvariantViolated) }`

Status: static reading only. Nothing was run or applied.

### 1. Guest side

- `InvariantViolated` cannot be tied to one line without running the decode. The generic receiving engine has dozens of `ValueError::invariant(..)` sites (`🔨️modules/🌱️value/🛬️decode/🧳️owned/🌳️value/🦀️.rs`, `🔨️modules/🎒️pack/🔤️json/📥️decode/🧳️receiving/🦀️.rs`). The only message-less path to the host is the kind byte, and `refusal_cause` prints no decoder message for an Input-phase failure.
- It is not one of the guest-input bookkeeping invariants. `prepare_poll_event` (more than one event) and `single_kernel_event` need more than one event; the open carries exactly one. `invalid()` in `📥️input/🦀️.rs` (wire pointer or length changed) does not fit `input_returned: false` with 8553 work units already spent.
- The difference between note and GIS is the route. Note's open is fully on the fast path, so the generic `ActorInput` decoder never runs for it. GIS (2 grants) is the first guest whose open is not canonical, so it is the first to run the generic decoder over `capabilities: Vec<BrokerCapabilityGrant>`. The existing tests prove the generic path only for 0 or 1 element.
- Plausible invariants for a 2-element `Vec` record in the generic decoder, in order:
  1. `original local receiver request changed` (the receiver recovers a pending action only if `(body, maximum_work_units)` is identical on resume). A 2-element sequence needs more resumed turns than one.
  2. `string byte allocator exceeded original capacity` (`capacity > grant.maximum_capacity_bytes`), a per-element allocation that is quoted for 1.
  3. `native receiver witness changed original Work Source`, the same witness check after a yield.
- Also found: every retained-schema decode diagnostic (`🎒️pack/🔤️json/📥️retained/🧬️schema/*`: lexer, record cursors) is hard-coded `refusal_kind: InvariantViolated`. If `ActorInput` goes through that schema path, any malformed wire is reported as InvariantViolated rather than InvalidValue, which hides wire faults. Not verified for this input.
- Does the patch avoid it? Yes for GIS: with up to 8 grants the open never reaches the generic decoder, so GIS runs the same fast path as note. It does not fix the generic decoder. Any real open with more than 8 grants, with assets, config or quotas, still crosses it.
- Root-cause check that needs a compile: after the patch is applied, `decode-turns` `ordinary_open_owns_exact_event_and_retires_its_capacity` already decodes each canonical row a second time through the generic path (leading space). The new 2, 3 and 8-grant rows therefore fail there if the generic decoder has the bug, and the failure message names the invariant. Run that test, then fix the engine site it names. Without that run, patching one of the three candidates would be a guess.

### 2. Host side (no patch written; reason)

- Sequence on an Input-phase `InputFailure`: `acknowledge` (`🖥️host/🔁️poll/🎛️session/🦀️.rs:172-176`) sees `poll.actor_failure` (set by `attest_actor_failure_if_needed`, because `input_disposition().2` is true) with phase `Input`. `poll_failure_returning` is true only for `ReleaseHeader` and `CloseOutput`, so the session returns `Refused` with `refusal_cause()` text ("retained without a failure-service crossing"). The following cleanup (`if cleanup { if actor_failure { return Err(...) } }`, line 190) then fails with "Poll still owns its original actor failure reference".
- The missing step: the failure service (`FailureStep::Bind` through `Resume`, started only at `Phase::CloseOutput`) never starts for the Input phase. It needs three things together:
  1. `poll_failure_returning` must also be true for `Phase::Input` when the held receipt is `InputFailure`.
  2. The session must start the service there (`start_failure`), mirroring the `CloseOutput` branch.
  3. After `Resume` the poll must settle: `failed = true` and a phase that closes the context and decoder (`CloseOutput`, then `CloseReceipt` or `CloseDecoder`). Nothing defines that phase edge for Input today, and `GuestRelayUnitFlow` (host unit) has no handler for the guest's `InputFailure` receipt (only `unit.failure()` for host-side encode failures).
- A patch that only widens (1) and (2) would start a service whose `Resume` leaves the poll in `Phase::Input` with no continuation, which turns the clean refusal into a hang. That is why I did not write it blind. The correct patch needs the phase edge in (3) and a test next to `🖥️host/🔁️poll/🧪️tests/🦀️.rs` (line 579 fixtures a failure plan). I suggest doing it after the generic-decoder question above is closed. Once GIS's open no longer fails, this path is also exercised only by genuine guest input refusals.

## Review Fix: Capacity Charged Once

`publish` now reads `capabilities.capacity() * size_of::<BrokerCapabilityGrant>()` once after the single `try_reserve_exact(N)` and posts it on the first grant only (`index == 0`); later grants post 0 capacity and still post their own `size_of::<BrokerCapabilityGrant>()` copied bytes. The total retained capacity equals the quoted `N * size_of::<BrokerCapabilityGrant>()` (plus the Event and texts), so `retained == released` holds for 2, 3 and 8 grants. The `granted()` docstring emoji is now the unique `🧾️`. Both patches pass `patch -p0 --dry-run` against the live files.
