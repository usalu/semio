# Seven failing document store tests (2026-12-23)

Run that showed them: `.cache/f/runs/20261223T053423171Z-94562-94uzne/output.log`.
Fleet comparison: `store-replay-compare.py` (store module, job context, plugin document load) against g1-server, g1-m14, g1-m15, g1-m10: nothing newer elsewhere in replay, hydration, retirement or the backbone. g1-m14 holds older copies.

M = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store`.

## Cause of each

| Test | State | Cause | Users affected |
| --- | --- | --- | --- |
| `the_document_archive_authority_corpus_saves_reopens_and_refuses` | passes (tests-1 54 of 54) | Stale corpus. `fc3819f4fcdd` (2026-12-23) raised `BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES` 262,144 to 1,048,576 (`🪢️wire-contracts/🟦️.ts:23`, Rust = `DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES`) and added a per-operation limit of 262,144, enforced when envelopes are decoded, not on the message. | no |
| `a_refused_apply_retires_everything_its_replay_built` | passes | Stale corpus. `bfe5c8314f50` (2026-10-20) removed `applied?` from authoring: an apply refusal is a `Fatal` message, later operations are still folded, the merge policy answers `Rejected`. The store stays unchanged. | no |
| `a_later_edit_that_cannot_apply_is_kept_and_reported` | passes | Wrong corpus: the demo `set` is refused on a missing value, so the first edit never applied; `assign` creates it. | no |
| `cancelled_hydration_retires_the_same_original_opened_actor_owner` | passes | Fixture funded 3,024 copy bytes per turn; the close quotes 3,040. | no |
| `a_member_document_with_supersessions_hydrates_…`, `retained_hydration_preserves_the_original_opened_actor_…` | **still fail; harness edit not run** | Harness incomplete, three layers found one after the other: no source parent (`StepContext::new`); 1-item grant, which never funds the mutation receiver's construction; no decoder (`receiving decoder absent`). Production supplies all three: maintenance grants hold 64 to 4,096 items (`🔌️plugin/🏇️mounted-owner`), and the actor context attaches source and decoder to every turn (`🎭️actor/🎟️retained-turn/🎟️context:~106`). | none found; not proven until the two laws pass |
| `bounded_history_read_cursors_obey_the_neutral_law` | **open** | Stalls at the first replaced operation (`replacing=true`, `input=false`, `operation=0`). With the control and step grant at 65,536 copy bytes and work 4,096 it moves and then fails after 386 steps with `operation output payload extent exhausted` (`🧵️operation-wire/📦️output:50`). With 4,096 or 16,384 copy bytes it stalls. Probably the fixture's grants and work (64) are too small for the replacement receiver, but the second error is unexplained. | unknown: this is the history-edit preview (`🔌️plugin/⏪️time-travel/🗄️store-state:664`), not saving or reopening |

Painting, saving (`print_document_pack`) and reopening (`parse_document_pack`) do not go through the hydration or preview paths of the three open tests. The browser's document archive load does use this hydration.

`load_units_per_phase_of_a_saved_pair` (added by someone else during this work) fails the same run: `mutation_admission` stops progressing, the same symptom as the 1-item grant. Not touched.

## Changed for the seven tests (tests only)
- `🧪️supersede-replay/🧰️…harness-fixtures`: `fixture_hydration_caller`, `fixture_hydration_turn_grant`.
- `🧪️supersede-replay/🪢️fold-site-…`: both hydrations run in caller turns with a decoder (**not compiled**).
- `🧪️supersede-replay/↩️retraction-…`: the stall panic prints the preview state.
- `🧪️supersede-replay/🔙️refused-withdrawal-laws`, corpus and TypeScript test: `assign`.
- Corpora `🪪️opened-hydration-actor`, `🧫️replay-retirement`, `🗄️document-archive-authority` (+ TypeScript test and Rust law).

Last Rust run (`20261223T122114971Z-93551-62tiwx`): tests-1 54 of 54; tests-2 45 of 49 (the three above and `load_units`). The next run, with the decoder edit, was refused by the capacity admission (needs 1,536 MB, the machine could give 1,112 MB). TypeScript corpus tests: passed.

## Long-session defects (taken over on request)

### Displaced-owner queue saturated (`a_long_painting_session_…`, round `tests-1`)
- Cause: `relieve_displaced_pressure` spent at most 16 one-item steps per change (M/⚙️engine/🧱️store-components/…/📬️store-owners-batch-fold-and-history, ~530) while a commit displaces at least three owners. An owner that needs more than 5 steps makes the queue grow with every change until `reserve` refuses at 1,024. The number of steps a Raster snapshot owner needs was not measured; the law below models 40.
- Fix: while the queue is at the pressure mark (256), a change retires up to `DISPLACED_RELIEF_OWNERS` = 16 owners (the largest single change displaces 12), bounded by `DISPLACED_RELIEF_STEPS` = 4,096 steps.
- Measured in the law (debug build, loaded machine, 3 owners of 40 steps per change, so 640 steps in a relieving turn): at most 255 owners queued over 2,000 changes; worst relief turn over eight repeated runs 6–29 ms, one run 95 ms. The 4,096-step ceiling was not reached; scaled from these figures it is several times that. A release build on a quiet machine was not measured.
- Not covered: an owner blocked by an outstanding read at the front of the queue still stops the relief.

### Longest stroke refused (`the_longest_stroke_…`)
- Cause: `apply_command` (and the first append of a tool transaction) built the value tree and JSON text of all forwards under the caller's identity ceiling.
- Fix: `mint_list_edit_id` (M/🌿️vcs/🚪️io/💾️binary/🌊️edit-identity) hashes the array one operation at a time; the digest is the one `mint_edit_id` gives for the same JSON. Per-operation identity charges are unchanged.
- Laws: `🧪️supersede-replay/🐘️long-session-laws`, corpus `🐘️long-session`, TypeScript `🐘️long-session.test.ts` (2 of 2). Both Rust laws passed. There is no store-level dispatch law for the large command: the demo mutations are too small to separate the forwards text from the per-operation charges; the Raster test is the end-to-end proof and has not been run against this.

### `DslValue::Bytes` in native receiving (not changed)
`NativeTreeKind` has no byte kind (M value `🛬️decode/🧳️owned/🌳️value/📖️source`), so `DslValue::Bytes` answers `tree_kind() == None`, and the octet receiver only takes base64 text. It shows in `image_payload_tests::payload_native_receiving_and_canonical_bytes_match_image_and_serde`. A fix needs a new tree kind with a byte accessor in both source traits and in the octet and bulk receivers.
