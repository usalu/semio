# Host decode cost of poll output (receive_step)

`V` = `🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned`. Nothing below is compiled.

## Cause

Measured on the old host (sample of pid 30952, see map-load-pacing.md): a Map load poll cost about 213 ms, 48 % of it in receive_step. Planning is at most 27 % of receive_step.

**Repeated planning.** Each decode action is a descent from the root receiver to the one field that acts, and every level quoted the whole chain below it again:

- `V/🌳️value/🦀️.rs:46` `NativeReceiveSlot::demands` calls `receiver.demands`, and `advance_turn` (:59) calls it before forwarding a `Nested` action.
- A record plans a field with `plan_field_stage` (`V/🏗️record-machine/🪡️field/🦀️.rs:68`), whose stage 1 calls `slot.plan_demands(child)`, the slot's full `demands`. `select_advance` and `advance_nested` of the record both ran that plan, although selecting needs only "this is nested".
- The enum, sequence and option receivers did the same.

So one action at depth D cost about D²/2 slot quotes and replans in the advance path.

**memmove.** 1339 memmove samples inside receive_step, mapped to call sites by disassembly: the hot copies are 6176–6192 B (`NativeReceivingFailure`, `V/../📬️outcome/🛬️receiving/⚠️failure/🦀️.rs:5`, carried in every poll result) and about 3000–3200 B (`OriginalReceivingPrimary`, `.../🛬️receiving/🦀️.rs:7`). `ReceivingEffect` holds two primaries, hence 6 KB.

## Changed

A level whose next action only passes to an unfinished child slot no longer quotes it. The child slot that acts quotes, checkpoints, checks capacity and admits.

- `NativeReceiver::forwards_child` (protocol, default `None`): returns the depth the receiver itself takes from the grant. Implemented for record (0), enum (0), sequence (1) and option (1).
- `NativeReceiveSlot::forwards` plus a fast path in `advance_turn`: born slot, not closing, no output, no pending or recorded action, same captured source and binding, and `grant.maximum_depth > levels`. Anything else takes the previous full path.
- Record and enum `select_advance`, `advance_work_demand` and `advance_nested` skip the plan when forwarding. `RecordSlot::slot_nests`, `EnumChildOps::nests` and the derived `NativeRecordArms::field_nests` supply the answer from the receiver's own state.
- Option `advance_nested` now passes `child_grant(grant,0)`. Its quote already counted that level but the grant did not drop, which would have been looser once the parent stopped quoting.

Bounds: every level adds only depth to a child's quote (copy, capacity, release and items are unchanged by `nested(d,0)`), and each forwarded level still removes that depth from the grant, so the leaf accepts exactly what the chain accepted. A level with too little depth falls back to the full quote and refuses as before. Refused turns still allocate nothing.

One behaviour change: passed-through levels no longer call `control.checkpoint()`. The acting slot still does, once per action. Tests that count checkpoints (`Trace.admit`) may see fewer.

## Law

`V/🌳️value/🧪️tests/quote-walks.rs` (`native_quote_walks`) with `🧫️fixtures/🔣️quote-walks.json`: records nested 2, 4 and 8 deep, decoded through `receiver-driver.rs` (every turn first denied on each demanded axis), output compared with `serde_json`. Computed slot quotes per funded turn must stay below `8·levels+8`; the testkit counter is `take_slot_quotes`. The same file prints the receiving type sizes (replaces the scratchpad `1-sizes.patch`).

## Not done

The 3 KB and 6 KB failure values are unchanged. Boxing them allocates on a refusal path, against the custody law ("without allocating an error frame after refusal") and the heap assertion in `receiver-driver.rs`. Writing into an out-slot instead of returning by value changes the receiver protocol across about 105 files.

List, map, box, try-map, variant, shared and mapped receivers do not forward; they quote as before. The levels above them do forward.

## Proven and expected

Proven: the cause, from the code and the sample. The fixture parses.

Expected, not measured:

- It compiles. The law passes, and would have failed at depth 8 before (estimated from the call structure, not run).
- Quotes per action become linear in depth: the top-level `demands` and `advance_work_demand` walks remain, the cascade is gone.
- Gain is bounded by the planning share: at most 27 % of receive_step, about 13 % of poll time. A realistic figure is 5–13 %.
- **This does not meet the goal.** Removing host decode completely would only halve poll time, and memmove is untouched. Terrain will not drop from 80 s to a few seconds through this change, and Map may still miss 882 polls / 210 s unless the pump and item-grant changes cut the poll count enough. The next levers are the number of polls, the wasm interpreter (43 %) and the failure value size.

## Commands (one cargo at a time)

```
cargo test -j 2 -p semio-framework-value-native-owned --test native_quote_walks --test native_slot_custody -- --nocapture
cargo test -j 2 -p semio-framework-value-native-owned
cargo test -j 2 -p semio-framework-value-derive
```

The second covers the protocol, record-machine and derive changes through the existing record, sequence, shared, result, mapping and refusal laws.

## The three failing `value-native-owned` tests (2026-12-22, source reading only; no fix applied)

Paths are under `🧰️framework/🔨️modules/🌱️value/`. Measured: the failures and the printed sizes (first test run). Everything else is read from code.

### 1. `NativeReceiveSlot<_, String>` is 10176 B against 9968 (208 over)
- Cause: `NativeReceivingChild` (`🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/🦀️.rs`), held by the slot as its `OwnedFrame` action, gained `recovery`, `fresh_binding` and `fresh_post`. They date from commit `a4148354808d` (2026-12-17); the bound dates from 2026-12-04. The forwarding edit added no field to any type.
- Comparing value-module type definitions reachable from the slot with the 2026-12-04 commit, this is the only growth I found in its inline fields (`ControlledCore` also grew but sits behind a `Box`).
- Computed from field types (not measured): `recovery` 64 (`Option<(binding 40, action 24)>`), `fresh_binding` 40, `fresh_post` 144 (construction post 80 = action 16 + binding 40 + work 24; invocation 64). Sum 248. 10176 − 248 = 9928, 40 under the bound.
- Reduction: recovery and fresh admission are mutually exclusive by the checks in that file, so one enum would give about 192 B instead of 248 (≈56 B saved, 10120). `post.binding` also repeats `fresh_binding` (40 B). Neither, nor both (≈96 B, 10080), reaches 9968, and the frame may not allocate.
- So if the recovery custody is wanted, the bound has to become at least 10176 for this target. Left unchanged.

### 2. `metadata_work_interruption_resumes_without_replaying_the_key` (`native_work`, `record_matcher_driver`)
- `advance_funded_metadata` (`🛬️decode/🧳️owned/🧩️record/🔎️schema/🎛️drive.rs`) runs action, Source Post, completion publish and release in one call, with every authority in locals.
- Test cut 1 denies the third Work quote: `prepare_metadata_work` takes quotes 1 and 2, quote 3 is `work.prepare(1, …)` for the completion payout. At that point `payout` is begun and granted. The code returns `WorkLimit`; the inner `payout` is dropped in phase `Granted`; `OriginalConstructionAction::drop` panics. Cut 2 does the same at the release quote. `spentWork`/`acceptedPosts` in `custody-cuts.json` match exactly these two points.
- The `mem::forget` at the end of the function only covers the first set of locals. The `eprintln!("TFXERR …")` beside it is leftover debugging (since `934560b5ec91`); it never prints here because the drop panics first.
- **Production fault, not a stale test.** The test asks for what the matcher's contract says: keep custody, report `Pending`, resume without replaying. `NativeRecordMatcher` declares `metadata: Option<(NativeSchemaKeyMetadata, Settlement)>` for this and nothing ever assigns it. The test (2026-12-17) is newer than the last change to `drive.rs`.
- Effect on a real load: the denial must arrive inside one metadata step. The preflight reserves 3 units, so fuel cannot run out there, but the production recipients also refuse on `should_yield` (wall-clock deadline) and on cancel (`ArchiveWorkTurn` in the maintenance ladder; the store open receiving recipient). If either flips between the first and a later quote, the guest **panics** (a trap in wasm), so this is not a resumable interruption at all.
- Reach: record receiving builds this matcher for flattened records and for named keys; ordinal keys of a non-flattened record skip it. Inferred: a binary Pack load with ordinal keys does not pass through it. Not traced: whether the GIS load receives any named-key record (history payloads) through this path under such a recipient.
- Fix (not applied): make the step resident. Keep action, work action, completion, payout, proofs and a phase in `self.metadata`; on a refused quote cancel only what has not started, return `Pending`, and re-enter at that phase; report it in `advance_pending` and `nested_work_demand` (remaining units); close it in the matcher's close ladder; remove the `TFXERR` line and the `forget`.

### Confirming commands (not run)
```
SEMIO_OFFLOAD=never SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype --parallelism=2 -- test -p semio-framework-value-native-owned --test native_slot_custody --test native_quote_walks -- --nocapture --test-threads=2
SEMIO_OFFLOAD=never SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype --parallelism=2 -- test --no-fail-fast -p semio-framework-value-native-owned --test native_work --test record_matcher_driver -- --test-threads=2
```

## Draft patch for the unsettled reply, not applied (2026-12-22)

`metadata-resume-draft.patch` makes the matcher's metadata step resumable at each refused quote. Dry run applies cleanly; no Rust in it was compiled. TypeScript law: 1 pass.

- Not applied, because: no GIS Map or Terrain document load was found to reach this matcher (read from code); about +780 B per matcher (estimate); a resume under a new Source turn is refused with custody kept, and the matcher then cannot close.
- Reachable today through `MediaIn` (`prepare_media_descriptor`, named keys) in every plugin.
- Next: decide whether a settled construction action may be rebound to a new turn (contract and frame crates), then compile and run `native_work`, `record_matcher_driver` and the lib tests of `semio-framework-value-native-schema`.
