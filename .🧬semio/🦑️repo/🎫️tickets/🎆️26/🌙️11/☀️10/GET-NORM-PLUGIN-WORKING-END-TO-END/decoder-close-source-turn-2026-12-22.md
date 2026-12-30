# Decoder close: "schema close lacks Source turn" (2026-12-22)

Status: diagnosed by reading. Patch prepared, not applied, **not compiled, not run**.

## Cause

- The demand is in `close_dispatch`, `🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧩️record/🔎️schema/🦀️.rs:58`: the effect's invocation must carry a Source turn equal to the Work's.
- The test caller opens the effect without one. `retire_owned` (which `retire_receiver` forwards to), `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🎟️caller/👷️work/🦀️.rs`, uses `close_original_effect_step` for owners needing neither birth nor original control. That goes through `StepContext::with_original_effect`, which runs `with_original_invocation(None, ..)` (`🧵️job/⏱️context/📒️ledger/🦀️.rs:457`). The sibling `close_original_source_effect_step` lends the turn's Source.
- Neither the record machine nor the field producer drops the turn: the record machine calls `matcher.close_into` inside the effect it was given (`🏗️record-machine/🦀️.rs:382`).

Why only 1, 3 and 64 steps: the matcher is resident only while a field key is being matched. Before any step there is none; at 11 and 128 steps the receiver is between matchers (inferred from the pass/fail pattern).

## Why the invariant stays

- The matcher's key backing is born in a sourced receiving turn and is resident. `NativeProjectionBacking::validate_effect` (`🧬️retained-clone/📦️backing/📦️storage/🦀️.rs:22`) admits it only under its own Work binding or under an effect carrying a Source of the same issuer. An unsourced close would be refused there ("different Source") even without the check in the matcher.
- The nested key frame closer demands the same (`🌳️source/🗝️key-frame.rs:59`).
- For the rows-only branches (popped, scan, pending, key, leaf, frame pages) the check is stricter than needed, but relaxing it only moves the failure to the key backing.

## Sibling closers

| Closer | Demands a Source turn |
|---|---|
| Schema matcher, `🔎️schema/🦀️.rs:58` | yes |
| Key frame, `🌳️source/🗝️key-frame.rs:59` | yes |
| Scalar query, `🌳️source/🦀️.rs` `close_dispatch` | yes |
| Retained binding, `🔗️source/📦️packages/🦀️rust/🦀️.rs:78` | invocation only |
| List, map, value, field (`📋️list`, `🔄️map`, `🌳️value`, `🪡️field`) | no check of their own found; they delegate |

None of them opens a turn. The caller's effect provides it.

## What a user sees

Production command receiving (`👷️job/🛬️receiving/📥️pack/🦀️.rs`) closes its receiver with `retired_native`, which carries the turn's Source. Norm mutations received that way are not affected. This assumes plugin mutations arrive through that path; I did not trace each mutation entry.

One production path has the fault: `⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/metadata.rs` closes its `NativeReceivingOriginal<DslValue, ViewModel>` with `retired_poll` (unsourced). `ViewModel` derives `NativeReceive`, so it uses the same record matcher. A command cancelled, or failing to decode, while a view-model key is being matched would get `InvariantViolated` on close and keep the receiver unreleased. A complete receive is not affected. Found by reading, not reproduced.

## Reach

Any type deriving `NativeReceive` has the record matcher, so the deciding factor is the closing caller, not the type.

- Affected for certain (by reading): the en1990 bridge SLS test (through the test caller), and view-model receiving in `metadata.rs`.
- The only other direct test user of `retire_receiver` is raster's `🖼️image-payload/🧪️tests/native.rs`.
- Same shape, **not proven** (receiver closed inside an effect that is or may be unsourced; the whole caller chain was not traced):
  - flow host `📥️evaluation-source/🔣️receive` (`JsonField::close_step`), closed from the pipeline with `close_original_effect_step`.
  - stdio IFC 2x3 `🪟️details/effect.rs` and `field_edit.rs:51` (`receiver_close`).
  - procedural flow-source `📥️provisional/🛬️receive:39` and `🎟️driver` (`receiver_close`).
  - store presence `👥️presence/📸️snapshot/🔤️json` (effect comes from the caller).
- Already right: store composition open record (`closed_on_source`), sequence import and checkpoint arguments (`with_original_retirement`).
- The survey was a text search by receiver and close names. It can miss receivers closed under other names.

## Patch

`decoder-close-source-turn.patch`, reverse `decoder-close-source-turn.reverse.patch`. Forward passes `git apply --check` on the live tree; reverse passes it on a patched copy.

1. Test caller: `retire_receiver` drives the receiver with `close_original_source_effect_step`. `retire_owned` keeps its behaviour, because other fixtures build owners in unsourced effects (`with_effect`).
2. `metadata.rs`: the receiver closes through `retired_native`, as Pack receiving does.
3. New test `original_native_fixture_closes_a_partly_received_record_after_every_early_turn` in the test caller's `🧪️tests/🦀️.rs`: receives a `ViewModel` (checked against serde_json), then retires it after each of 1 to 128 turns. Input is in `🧫️fixtures/🔣️.json`.

No automated test covers the `metadata.rs` change.

## To prove it

    repo cargo test -p semio-plugin-testing-caller --lib closes_a_partly_received_record
    repo cargo test -p semio-s-artifact-norm-en1990-mut-bridge-fatigue-rows --lib native_receiving_tests

Check the exact `repo` argument form before running. Without the caller change the first should fail with the same message (expected, not observed). `metadata.rs` needs a build of `semio-plugin-runtime-ops`.

## Rebuild cost

Declared-dependency closure, optional dependencies included, so an upper bound: about 3,300 library packages out of 5,458 depend on `semio-plugin-testing-caller` or on `semio-plugin-runtime-ops` (about 3,400 counting test targets). The decoder module itself is not touched.

## Uncertain

- Whether a later check refuses the close once the turn is present.
- Whether closing a Source admitted in an unsourced effect (`admit_source`) under a sourced one is accepted. `retire_receiver` also serves `try_receive_native`, so all its users now close this way.
- Whether the new test hits the matcher at some prefix for `ViewModel`; confirm it fails without the fix.

## Follow-up (not in the patch)

`receiver_close` is duplicated in at least four places and every caller picks its own effect kind, which is how this slipped in. One shared helper that always closes on the Source (as `retired_native` does) would remove the choice.
