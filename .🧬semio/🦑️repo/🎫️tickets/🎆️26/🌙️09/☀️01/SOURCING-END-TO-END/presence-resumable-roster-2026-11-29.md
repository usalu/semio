# Presence resumable roster (2026-11-29)

## Result
Under the real `INTERACTIVE_COMPONENT` grant (no inflation) the whole `-p semio-plugin-tests-09-2` run is green: 75 passed, 0 failed (`presence-2-r6.log`), including `peer_presence_capture…`, `peer_roster_saturation…`, `two_peer_roster_decodes_across_turns_and_publishes_a_two_entry_root` and `pack_decode_larger_than_one_turn_grant_publishes_after_monotone_turns`.

## Design: resumable pack decode
A pack decode (317 items for a scalar pack) cannot fit one 64-item turn, so the decode suspends and resumes:
- `decode_presence_json` (`🏪️store/👥️presence/📸️snapshot/🔤️json/🦀️.rs`) keeps every phase in the receive slot (parse cursor/tree, `StagedSourceAdmission` instead of loose admission+projection locals, source, receiver frame). A spent grant or unfunded effect returns `NativeSnapshotFailure::suspended()` when the owner is `.resumable()`.
- `snapshot::receive_with` (`🚪️io/⏱️control/🛫️snapshot/🦀️.rs`): on suspension the frame is parked (not left in the single return slot, so other receivers on the shared decoder are unaffected); the next call with the same owner unparks and resumes that frame (`resume_frame`, `run_frame`, `park_if_suspended`). `retire_inputs`/`publish_output` also suspend on a spent item grant. `abandon_parked` retires a parked frame under the decoder's original control.
- `NativeDecodeRetirementRecipient` (`🌱️value/🛬️decode/🫴️recipient`) gets a `parked` slot, promoted to the owner slot for every close step, included in `terminal_is_empty`; `NativeDecodeControl::park/unpark_retirement_owner`.
- `PeerRosterPublication` (`🔌️plugin/👥️peer/🦀️.rs`): `step` runs through `receiving_turn` with a resumable owner; suspension returns `Spent` (progress), 8 consecutive zero-progress suspensions fail the roster (`peer-roster-decode-stalled`); `decode_parked` flag; `abandon_decode` retires the parked frame when a roster is faulted/cancelled (called from the maintenance ladder and the close ladder `closing_step`); `terminal_is_empty` includes it, so a stale frame is never resumed by the next roster. The roster publishes only when `Ready`.

## Root causes of the two old failures
- `peer_roster_saturation…` stalled at `FinalBackings`: the test held `cancel = admission.cancel.clone()` while draining the app, so the roster `CancelTokenRetirement` stayed `Blocked` (live clone). Fix: `drop(cancel)` after `cancel_now()` (test lifetime bug; no assertion weakened).
- `peer_presence_capture…` "old peer root reaches terminal-empty": that loop kept the hand-picked 16-call bound that the test's own doc says is too small (21+ calls); replaced by the same progress-asserting loop its sibling uses.

## Files
- framework: `🌱️value/🛬️decode/🦀️.rs`, `🌱️value/🛬️decode/🫴️recipient/🦀️.rs`, `🚪️io/⏱️control/🦀️.rs`, `🚪️io/⏱️control/🛫️snapshot/🦀️.rs`, `🚪️io/⏱️failure-owner/🦀️.rs`, `🏪️store/👥️presence/📸️snapshot/🔤️json/🦀️.rs`
- plugin: `👥️peer/🦀️.rs`, `🪜️maintenance-ladder/🦀️.rs`, `🪜️maintenance-ladder/📥️staging/🔒️close-ladder/🦀️.rs`
- tests: `🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-5/🥾️operation-action-stack-and-peer-presence/🦀️.rs` (two new tests, two fixes), `…/🔬️plugin-runtime-plugin-builder-contract/👥️interaction-presence-and-child-fixtures/🦀️.rs` (`publish_presence_roster_observed`), `…-part-5/🦀️.rs` (import).
- Temporary `[DEBUG]` print removed.

## Ran
`-p semio-plugin-tests-09-2 peer`: 3 passed (r5). Earlier intermediate runs: a Drop assertion "original effect producer requires transfer or paid retirement" came from dropping the close authority mid-poll on suspension; fixed by always settling `closer` before returning.

## Open items
- Sourcing presence tests not run: package `semio-s-artifact-sourcing-curation-editor-tests` in the `✏️s` workspace (`✏️editor/👥️presence/🧪️tests/🔬️unit/🦀️.rs`; its roster packs are `None`, so no decode path). Another agent was running that crate.
- Wasm rebuild: YES (framework + plugin changes).
