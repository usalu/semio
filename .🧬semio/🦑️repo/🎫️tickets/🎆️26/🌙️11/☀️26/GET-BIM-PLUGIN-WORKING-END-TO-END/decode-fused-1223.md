# 🧲️ Fused record receiving actions (decode-fused-1223.patch)

Status: not compiled, not run. `rustfmt` parses both Rust files. `patch -p1 --dry-run` succeeds on the live tree and on `~/.frz/bim-1223e` (that tree's record machine lacks the live nested-forwarding lines; the hunks do not touch them).

## Design

The stepped record machine stays the only decoder. Each fused action does in one turn what the old machine did in several, and ends in a state the old machine also visits. There is no new resident owner, field or phase. Changed file: `🧳️owned/🏗️record-machine/🦀️.rs`. The derive and the parser are unchanged.

| Action | Before | After |
| --- | --- | --- |
| 26, name key of a flat record | key matcher: birth, key query, acknowledgement metadata, one compare per leaf, close, drop | one borrowed comparison against the leaf table, as ordinal keys already do |
| 28, present scalar leaf | read (25), place (13) | one action |
| 29, last page of a text leaf | copy (27), place (13) | one action |
| 30, absent pure default (`Option`, `Vec`, `String`, numbers) | default, place, two or three state steps, advance | one action |
| 8, required-field check | one field | up to 16 fields |

- Accept and refuse: unknown key (unless subset), duplicate key (position already set) and two leaves of one name are refused with the same `InvalidValue` as before.
- Quote: a fused quote is chosen only if it fits the turn's copy body and work ceiling; otherwise the old separate actions run. Re-planning with the chosen quote as ceiling selects the same action.
- Work: name key = 2 + leaves + bytes of names of equal length; leaf = 4; text = page + 4; default = 4.
- The matcher remains for records with flattened fields, sources without borrowed names and ceilings below the name quote.
- Not done: a run of consecutive scalar leaves. After the fusion above it would save at most one action per further scalar leaf, and needs multi-field quoting with partial-failure accounting.

## Laws (`🧳️owned/🧪️tests/fused.rs`, fixture `🧫️fixtures/⚔️hostile-records.json`)

Test target `native_fields` of `semio-framework-value-native-owned`, filter `fused_`.

1. `fused_receiving_keeps_the_outcome_of_every_hostile_document`: 5 accepted documents compared with `serde_json`'s reading; 28 refused (unknown key at root, record and row, prefix, long and empty key; duplicate key at three levels; missing fields; wrong type per field; numbers out of range) with a pinned kind; work per turn at most 8192. The driver checks receipts against the heap on each successful turn and denies each axis first.
2. `fused_receiving_closes_every_cancelled_prefix`: every turn cut closes to empty.
3. `fused_name_keys_cost_the_actions_of_ordinal_keys`: equal action counts at 0 and 300 tree rows. Fails without the change.
4. `fused_leaves_and_absent_defaults_cost_one_action_each`: +2 per scalar leaf, +1 per absent default. Fails without the change.

Differential: apply only the three test files first. Laws 1 and 2 must pass on the unchanged machine, 3 and 4 must fail. The expected kinds are derived by reading, so this run validates them.

Gaps:

- No new law for byte-level cases (non-minimal varint, trailing byte, truncation, depth limit, list count above input length, invalid UTF-8, repeated symbol reference). The Pack parser refuses these before any receiver exists, and the patch does not touch it. A law over bytes belongs in the plugin's `🛬️receiving/📥️pack` tests.
- The corpus pins the refusal kind, not the message. Receiver refusals carry no input position.
- The fallback under a tight work ceiling has no law.
- No TypeScript twin reads the new fixture.

## Expected action counts (estimates from reading, not measured)

- Name key: about 20 plus one per leaf, to 1.
- Scalar leaf: key + check + 2, to key + 1 (+ 1/16).
- Absent option: 6, to 1.
- A tree row of three fields, driven receiver by receiver: roughly 90 or more, to roughly 30. Field close steps are unchanged.
- One-field record with a `u32` (advance actions only): 14 after.

## Risks

- Existing laws that could notice fewer actions, all checked by reading only:
  - `native_persistent_list_original_callback_refusal_preserves_partial_receiving` (both variants) needs cancellation checkpoints after up to 256 allowed ones.
  - `..._batches_actions_under_a_wide_grant` asserts at least 1000 actions per turn.
  - `🚪️io` refusal row `decode-canceled` needs one nested turn; its record has nested children.
- A directly driven flat leaf record now has no nested turn, so no checkpoint of its own. `NativeReceivingOriginal` and the slots still check cancellation before each new action.
- Fewer allocations (no key frame per key): an input that was refused only by the allocation budget can now be accepted.
- `advance_work_demand` quotes without a ceiling, so it reports the fused value. A caller with a ceiling of a few units can yield one turn earlier.
- A source whose borrowed `record_key` name differs from its key query now behaves by `record_key`. `DslValue` returns the same string.
- Panic at drop: no new custody. A denied placement leaves the old "stage 3, pending value" state, which the close path already handles. A placement error after a text allocation would omit that capacity from the receipt; the quoted work and grant exclude it.
