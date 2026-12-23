# 🧭️ Law of the history lines (reference model)

`S/` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store`.

## Rule tested
- An acknowledged edit is applied on the line shown at the moment of the answer.
- Checkout of a checkpoint shows its state. The next edit continues the line when the line's tip has no applied edit beyond that state; otherwise it starts a new line from the checkpoint and the old line stays.
- Undo and redo move the cursor; an edit ends redo; nothing leaves the log. Revert = undo until the named edit is the last. Restore = the withdrawn edit's operations as a new edit.

`contract.md` names the history verbs but not their meaning. Where the history fold states something, the model follows it:
- A revert is shared by every line and checkpoint that holds the edit.
- The redo list is one per author, not one per line: redo on line B can reinstate an edit of line A that B does not show (corpus case "the redo list is shared by every line"). The task rule "cursor on the active line" would say otherwise; decide whether this is wanted.
- A new alternative starts at the current checkpoint. Uncommitted edits stay on their line. Without any checkpoint they are committed first.

## Files
- `S/🧪️tests/🧪️history-lines/🔣️.json`: 18 hand-written cases, plus seeds and length of the random run.
- `S/🧪️tests/🧪️history-lines/🦀️.rs`: model and law; included by one new line in `S/🧪️tests/🧪️supersede-replay/🦀️.rs` (reuses `demo_store`, `fixture_author`, `opened`, `without_head`).
- `S/🧪️tests/🧪️history-lines/🟦️.test.ts`: the same model in TypeScript (Ajv shape, fast-json-patch content).

Cases: edit after checkout of the latest checkpoint; checkout survives reopening; edit after checkout of an older checkpoint; revert after checkout then edit; checkout after revert; checkout past uncommitted edits; undo/redo/edit; refusals; undo/redo after checkout; alternative leaves uncommitted edits; alternative without checkpoint; older trunk checkpoint from a later alternative; branch point checked out on the trunk; older checkpoint of an alternative; shared revert; shared redo list; restore; checkout after redo then reopen.

## Run
- TypeScript: `bun test <S>/🧪️tests/🧪️history-lines/🟦️.test.ts` → 19 pass, 0 fail.
- Rust (NOT compiled, parse-checked only): package `semio-os-store-sync-tests-2`, tests `the_history_lines_corpus_matches_the_store` and `random_history_lines_match_the_model`.

## Covered and not covered
Covered: edit, undo, redo, checkpoint, checkout, revert, restore, new alternative, switch, reopen, through `ArtifactStore::dispatch`; content, applied ids and line after each step, live and after reopening the saved pair by replay and by head; the random run cuts the first failing sequence to a minimal one.
Not covered: the batched publication (`advance_apply_batch`, the path app edits take), group commits, tool transactions, several replicas or authors, side lanes, supersessions, the MCP and plugin layers (revert and restore are imitated by undo and apply).

## Expected failures, by reading (store as of 2026-12-23 16:12, with the new `release_checkout`)
The known fault (edit after checkout not applied) is fixed on the `dispatch` path. Separate findings:

1. **Compile blocker of the test crate, not from these files.** `S/🧪️tests/🧪️supersede-replay/📇️history-head/🦀️.rs:37` formats `store.current_checkpoint_id()`, which on the test wrapper is `async` (`S/🧪️testing/🎭️doubles/🗄️store/🦀️.rs:71`). `store.0.current_checkpoint_id()` would be right.
2. **Checkout refused** (case "older checkpoint of the trunk from an alternative branched later"): `checkout_local_checkpoint` (`S/⚙️engine/🎞️live/📥️lifted/🏪️store/🛰️history-lane-commands-and-outbound/🦀️.rs:42-52`) looks only in named alternatives, never in the trunk chain, so it keeps the current alternative and the fold answers "viewer head names unknown checkpoint".
3. **Checkout leaves the trunk** (case "the branch point checked out on the trunk stays on the trunk"): same function; the trunk is not in `vcs.alternatives`, so a checkpoint shared with an alternative moves the head to that alternative, and the next edit lands there.
4. **Stale head after checkout** (case "a checkout after redo survives reopening"): `position_key` in `history_head_seal` (`S/⚙️engine/📥️lifted/🏪️store/📑️delegating-operations-and-publication/🦀️.rs:509`) lacks the viewed checkpoint. A checkout of the latest checkpoint changes none of the key's parts, the kept head is reused, and opening by head shows the edits the checkout hid.
5. **The fix misses two commit places** (not exercised by this law):
   - `advance_original_commit` (`S/⚙️engine/🧳️bundle/📬️commit/🦀️.rs`), taken at `🧳️bundle/🦀️.rs:395` before `release_checkout` at line 463, for every outbound batch of a store with an original message admission (draw, puzzle, remodel, raster, energy, process, stdio pdf). The edit is tagged with the line `authoring_line()` mints, but no `Branch` is recorded and the checkout stays, so it is acknowledged and not shown.
   - group commits (`stage_apply_batch_group`/`adopt_apply_batch_group` and `⚙️engine/🗄️stage/📥️lifted/🗄️durable-group/🦀️.rs`) call neither `release_checkout` nor `ensure_edit_shown`.

## Task 2: how the React shell commits an edit after a checkout
The shell only dispatches actions (`📺️renderer/…/🌳️GraphTimelineHost/🟦️.tsx:77` sends `checkoutCheckpoint`; ids in `🛠️ShellHelpers/🔩️plumbing/🆔️action-ids/🟦️.ts:28`); it has no commit path of its own for documents. The guest commits through the batched publication (`🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs:237`, `advance_apply_batch_with_turn_ceiling`), not through `apply_command`. That path is in the store: note-like editors take the branch with `release_checkout` (covered); the editors named in finding 5 take `advance_original_commit` (not covered). Text ingestion and emit lanes use `dispatch` (`🔌️plugin-app-impl/🦀️.rs:1227`), which is covered.
