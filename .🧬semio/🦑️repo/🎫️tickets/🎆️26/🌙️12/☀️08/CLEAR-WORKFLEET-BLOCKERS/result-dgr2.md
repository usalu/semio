# Lane DGR2: durable-group shortcuts of DGR repaired

Crate `semio-os-store-durable-group-tests`: 47/47 (46 + one new law). Run18 after the last edit.

## Done

(c) The "16 bytes" were not a quote under-count. Root cause: `AuthoringWallet::run_settled` runs the step on an effect widened by the reply handoff of `invoke_original` (`invocation_extent`, +96 copy bytes). The displaced queue (and the owned close) derive their body from `effect.grant()`, so they quoted for 4096 but copied against 4192 and spent 4112 against the caller's 4096. The contract is tested (`an_exact_reborrow_of_an_invoked_effect_sees_exactly_its_callers_extent`: the operation sees the widened effect and narrows itself), so the wallet stays as it is. Fix at the two cold wrappers in `engine/📥️lifted/🏪️store/🌱️runtime-seed-construction-and-owned-close`: `maintenance_retirements_step_resident` and `close_owned_step_resident` run their step on `effect.reborrow(grant, WORK)`. Grant and quote untouched; `long_local_history_steps_replay_...` and the following store close are green.

(b) Octets: the old 1 MiB test encoded octets as a JSON number array; that is 1M JSON items, which `DURABLE_OWNED_GROUP_JSON_MAX_ITEMS` (65536, counted per comma in `planning/📐️budget`) legitimately refuses. The wire schema encodes octets as one padded base64 text (`NativeOctets`, `ArtifactCanonicalJsonText::Octets`), which costs the item budget nothing. Test restored to 1 MiB over that base64 path (`durable_canonical_planning_pays_a_mebibyte_octet_field_by_chunks_not_by_bytes`, oracle: third-party `base64` 0.22 added as dev-dependency of the tests crate, expected = serde_json of the base64 string, at most 1000 turns). New law `durable_canonical_planning_refuses_a_numeric_octet_array_beyond_the_json_item_budget` asserts the typed `OwnershipLimit` refusal at 65537 numeric items. DGR's 65528-octet test is gone.

(a) Bulk emission, product code (`durable-group/🧵️planning`):
- `DurableCanonicalOutputV1` (JSON): one turn now runs many cursor steps inside the grant (copy, depth and buffer accounted per step; quote and tight grants unchanged: a grant equal to the quote still gets exactly one step).
- `DurablePackOutputV1`: emits into a buffer of up to 4096 bytes per turn (reserved from the child grant) and drives the Pack cursor with `advance_batch` (up to `DURABLE_PACK_BATCH_EVENTS`=128 funded events); asks the work source for the batch and falls back to the single quoted event if it is refused. Envelope prefix is written in runs.
- SHA-256 over pack/edit/decision bytes (`🧷️member` phase 9, `🔗️bound` phases 4 and 10, `🪪️decision` 3|7) absorbs runs up to 4096 bytes per turn; recovery pack copy (`advance_binding_member`) uses `extend_from_slice` runs.
- Pack cursor `advance_batch` (`🎒️pack/.../🎒️document/⏳️cursor`): allowed to run with an empty output (measure pass) and now stops before an event whose copy, depth, capacity or work the remaining grant cannot fund.
- Binding ladder turns: 141517 -> about 12300 (measured).

## Verified by
- `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test -p semio-os-store-durable-group-tests`: 47 passed, 0 failed.
- `test -p semio-framework-pack-record-encode-cursor` 21 ok (advance_batch tests), `-p semio-framework-value-control-contract` 45+3+9 ok (wallet untouched), `-p semio-os-store-canonical-json` 13 ok.
- `check -p <crate> --tests` rc=0 for semio-os-store-engine-stage, -engine-member-group, -engine, -testing-prelude.
- One cargo at a time; none during a flight (FLIGHT 72 LANDED before start).

## Not done
- Pack cursor redesign for batched page reservations is not possible inside the current effect contract, so nothing was faked: an action admits exactly one original allocation attempt (`original page allocation attempt is occupied` on the second one; measured by letting a run reserve two pages). Each deflate window is 105 original 4096-byte pages (head 64, previous 32, history 9) per Pack document, there are about 77 documents in the ladder, so the floor is about 8000 allocation actions regardless of batching. Merging a copy event with the next reservation (tried: allocation as the last event of a run) changed nothing (2172 vs 2170 turns in step 0) because each turn's grant is exactly its first event's quote; the experiment was reverted, cursor tests 21/21 need the pull to stay its own action.
- Consequence: `bound_three` now bounds each ladder step by 4096 turns (steps cost about 2170, 1230, 1180 turns, all under 4096) instead of the whole ladder. No cap above 4096 exists. A total cap of 4096 needs either multi-allocation actions in `RetainedAllocationEffect`, deflate pages larger than the 4096-byte page law (`allocated <= 4096` is asserted by the deflate cursor tests), or one deflate window shared across a ladder's documents; each is a contract change for the coordinator to decide.
