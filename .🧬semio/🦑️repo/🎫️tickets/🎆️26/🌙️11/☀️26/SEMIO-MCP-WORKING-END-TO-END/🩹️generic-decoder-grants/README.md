# 🩹️ Generic Decoder Grants: Static Trace and Diagnostics

Static reading only. Nothing was compiled, run or applied. All `patch -p0 --dry-run` checks pass from the repo root.

    patch -p0 < $T/🩹️generic-decoder-grants/retained-schema-diagnostics.patch
    patch -p0 < $T/🩹️generic-decoder-grants/generic-open-test.patch

## Verdict

**The exact invariant is not proven. There is no core decoder patch, on purpose.** Confidence in the ranking below is about 25 percent. Confidence in the two patches is high, because neither changes decode behavior.

## Wire Under Trace

The host builds the open from `ensure_instance_with_source_scope`: `request{activationGeneration:"1",instanceId,requestSequence:1}`, `purpose:"ordinary"`, `config:[]`, `assets:[]`, `quotas:{}`. Each grant is `{"token":"0","id":..,"scope":..}` with no `expiresMs`, because it is skipped when `None`. The fixture row `two grants` in `generic-open.json` is that wire: 436 bytes, with the note app id and `artifacts.write` and `shell.navigate` as ids. The real GIS app id and scopes only change string lengths.

## Walk of the Generic Route

The route is: JSON parse to a `DslValue` (`JsonGrammarCursor`, policy `Reject`), then `NativeReceivingOriginal` over that tree. The 8553 work units are far past the parse front (about 2180 for 681 bytes), so the refusal falls in the typed receive phase.

| Step | Result for element 2 of `capabilities` |
|---|---|
| Parse: array state 1 to `,` to state 2 to second `{` | Same as numbers in `[0,4]`. Each object frame owns its `MemberIndex`. The keys `token`, `id`, `scope` are out of order, so each object takes the replay and tree path, as the one-grant row does. No sharing between sibling frames. |
| `Vec` storage: `admit_vec(count=2)` | Allocates exactly `count` elements. The quote is `2*size_of::<BrokerCapabilityGrant>()`, equal to the layout size recorded in `actual`. |
| Phase 3 push for index 0 and 1 | `push_work_demand` needs `len==index` and `len<capacity`. Both hold for 0 and for 1. No one-element reservation found. |
| Phase 4 to 5 to 2 | `self.child=Default::default()` seeds a fresh slot. Its authority has no captured identity, so `original native slot source changed` cannot fire. `index` becomes 1, and `source()` projects child 1. |
| String `id` and `scope` | `capacity == try_reserve_exact(text.len())`, and `effect.grant()` is immutable and was admitted against `text.len()` one line earlier. |

## Candidates

1. **`original local receiver request changed` (most likely).**
   - `OriginalJsonOutputSource::receive_step` passes the live `cx.fuel_remaining()` as `maximum_work_units`. That value shrinks on every `advance_step`.
   - `NativeReceiveSlot::advance_turn` and `NativeReceivingChild::poll_local` raise InvariantViolated when a pending local action is resumed with a different `(body, maximum_work_units)`.
   - `poll` itself only returns Pending on a changed ceiling or grant, and it never errors.
   - So a local action that ends a call in custody works only when the resume fuel equals the start fuel. That holds at some turn alignments and not at others, which depends on wire length. A second grant adds actions and moves the alignment, which fits GIS failing where the one-grant generic tests pass.
   - Not patched. Relaxing only the equality in `poll_local` turns the error into a stall, because `poll` then requires an identical grant on resume and the retained grant shrinks on every call. A correct fix needs a stable authored ceiling and grant for custody, which is a design decision for the receiving owner. Passing a constant ceiling from `receive_step` and moving the affordability check to the Source is the likely direction.
2. `native receiver witness changed original Work Source` is the same family: a resumed custody under `settle_original` meets a witness of a later turn.
3. `string byte allocator exceeded original capacity` is unreachable as shown above.
4. Parse and sequence storage show no element-count asymmetry.

## Deciding Run

`generic-open-test.patch` adds `generic_open_decodes_every_grant_count_under_every_profile`. It decodes the rows with 1, 2, 3, 8 and 9 grants, always through the generic route (leading space), under the profiles `items4096`, `items256` and `items65536`. It compares each decoded event with the wire's own JSON and checks that retained capacity equals released capacity.

- A failure named `two grants under items256` with `one grant` green points to candidate 1, an alignment fault, not an element-count fault.
- A failure under every profile for 2 grants points to a real element-index defect. The panic then carries the invariant message.

## Diagnostics Patch

`retained-schema-diagnostics.patch` is separate. The six hard-coded `InvariantViolated` sites in the retained-schema decode (`🗂️record-cursors`, `🔡️path-and-token-cursor`, `🔐️string-and-hex-authorities`) now take their kind from a new `schema_diagnostic::refusal_of(code)`:

- Wire faults become `InvalidValue`.
- Stale authority, invalid nested state and bad field specs stay `InvariantViolated`.
- Capacity codes become `OwnershipLimit`, and `maximum-depth` becomes `DepthLimit`.

No test asserted the old kind. This path is used by schema decoders, and the actor open goes through `OriginalJsonOutputSource`, so it does not change the GIS refusal kind. The cleanup stands on its own.
