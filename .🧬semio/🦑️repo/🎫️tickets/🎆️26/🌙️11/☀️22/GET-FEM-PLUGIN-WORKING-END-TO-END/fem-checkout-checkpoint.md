# Checkout Checkpoint (cluster C8: `2d.ckp.checkout`, `3d.ckp.checkout`)

Verdict: harness expectation bug. The product restores the checkpoint correctly (2D, wasm as currently served).

## Path
- Palette/History row `framework.history.checkoutCheckpoint` (`.../🔌️plugin/⏪️time-travel/🪟️panel/.../🎮️command/🦀️.rs`) is enabled only when `history.current_checkpoint_id.is_some()`.
- `checkoutCheckpoint` without `checkpointId` is routed in `.../🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs` (~l.355) to `ArtifactCommand::CheckoutCheckpoint { current checkpoint }`, then `StoreReplay::checkout_local_checkpoint` -> `move_head((line, Some(cp)))` -> fold `fold_finish` shows only the checkpoint's changes (uncommitted edits hidden).
- Existing native law: `checkout_checkpoint_without_an_id_returns_to_the_current_checkpoint` (`.../🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-4/📚️archive-load-reload-and-revert/🦀️.rs`).

## Cause
The check ran `commitCheckpoint` on a document with no uncommitted edit. That commit is a deliberate no-op (`EMPTY_CHECKPOINT_MESSAGE` -> empty result), so no checkpoint existed and Checkout was disabled (a disabled History row renders without `aria-disabled`, so the "enabled" probe in the check was vacuous; the panel text then lists "Checkout Checkpoint" twice and has no "Commit Checkpoint" command row). Checking out with no checkpoint changes nothing -> `commands 45->45`, Nodes unchanged.

## Evidence (2D, live served wasm, probes `matrix-v3/ck-probe*.mjs`)
- Probe 2 (commit on clean doc): no "Commit Checkpoint" command row, two Checkout rows, Check In (1) stays after checkout, Nodes 13 -> 13.
- Probe 3 (addNode, commit, addNode, checkout): "Commit Checkpoint" row appears, one Checkout row, Nodes 14 -> 13 after checkout, "Check In (1)" cleared.

## Fix
`matrix-v3/checks-core.mjs` `ckp.checkout`: make an edit (addNode) before the commit so a real checkpoint exists, take the committed node count after the commit, then edit, checkout and expect the committed count. No product change needed.

Product notes (not changed): the disabled Checkout row exposes no `aria-disabled` (accessibility gap, separate from C8); a disabled action invoked through the runner reports success silently.


Verification (live wasm, `run.mjs <app> --only ckp.checkout`): 2d PASS (Nodes 13 -> 14 -> back to 13 after 2423 ms), 3d PASS (17 -> 18 -> back to 17 after 289 ms). The first fix attempt without settle sleeps between the pre-edit and the commit still failed on 2D (the commit raced the edit's analysis), hence the `sleep(2500)` + Artifact panel visit before and after the commit.
Probes kept: `matrix-v3/ck-probe.mjs`, `ck-probe2.mjs`, `ck-probe3.mjs`.


## Follow-up: the two product gaps (coordinator request)

### (1) Disabled rows expose `aria-disabled`
- Finding: the History action rows are `tree_item(...).disabled(!enabled)` with a nested run button. The nested button already renders natively `disabled` (probe `matrix-v3/ck-a11y.mjs`: `redo.run` and `checkoutCheckpoint.run` have `disabled=true`), but the `role=treeitem` row carried neither `aria-disabled` nor any disabled state, for every disabled tree row in the shell.
- Cause: the shared React row `TreeItem` (`🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🍃️item/🟦️.tsx`) had no `disabled` prop, and `treeItemToTreeData` (Interpreter `🧱️node-tree/🟦️.tsx`) dropped `record.disabled` for tree items.
- Fix: `TreeDataItem.disabled` and `TreeItemProps.disabled` added (`📋️data`, `🧩️props`); `TreeItem` publishes `aria-disabled="true"` on all three treeitem layouts; `TreeDataItemView` (`🪢️views`) passes it; the interpreter maps `disabled: record.disabled || undefined` and drops the row's `onClick` activation while disabled.
- Law: `Disabled tree row` in `🌳️Tree/🧪️tests/🧩️component/🟦️.tsx` (leaf and group rows carry `aria-disabled="true"` when disabled, none when enabled). Passes (vitest 1/1, ad-hoc config `matrix-v3/tree-vitest.config.mjs`). The whole file runs 70 pass / 8 fail under that ad-hoc config; the 8 are cross-test DOM leakage ("multiple elements with the role tree") in tests I did not touch, run without the repo's setup/cleanup, not verified against the repo's own vitest policy.
- Live check needs a TS reload of the shell bundle; not yet re-probed in the browser.

### (2) Disabled Checkout is a typed refusal
- Finding: the runner reports success for a disabled History row because it clicks the natively disabled button (a no-op). At the dispatch point the route turned the missing checkpoint into an untyped string fault.
- Fix: `commit_framework_history_route` (`.../🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs`): `checkoutCheckpoint` with neither an id nor a current checkpoint now fails with `Fault{Framework, "app.command.unsupported"}`, whose EN/DE notice ("This action is not available here." / "Diese Aktion ist hier nicht verfügbar.") already exists in the notice registry; other history actions keep their previous error.
- Law: `checkout_checkpoint_without_any_checkpoint_is_a_typed_refusal` in `🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-4/📚️archive-load-reload-and-revert/🦀️.rs` (crate `semio-plugin-tests-14-2`, `--lib`). Native cargo run status below.
- Not changed: Undo/Redo with nothing to undo still answer an empty success by design (their rows are not data-disabled in the panel model; only Redo/Checkout have data-dependent disabled state), and the matrix runner still needs to treat a natively disabled button as "not runnable" instead of success; both are runner/harness follow-ups.

Native run status: `cargo test -p semio-plugin-tests-14-2 --lib -- checkout_checkpoint` (private target `C:\t\checkout`, log `🗑️generated/checkout/cargo.log`) is a cold build still compiling (60 crates in, ~12 per 20 min on this machine) and has not yet reached the test run. The Rust fix and its law are written but NOT yet verified green.


## Follow-up 2: the 8 failing Tree tests and the runner
- The 8 failures came from my ad-hoc vitest config (no `setupFiles`, so no cleanup between renders). Under the repo's own config (`🧪️tests/🧩️dom-components/🎚️config/🟦️.ts`, which loads `🧪️tests/🧹️react-environment`) 77 of 78 pass with my change; 7 of the 8 were isolation artifacts.
- The remaining one, `Tree activatable row naming > names a described action row ...`, is not mine: with my `aria-disabled` lines removed it still fails (and my new test then fails as the negative control; restored afterwards). Cause: the working tree has an uncommitted peer edit in `🌳️Tree/🪢️views/🟦️.tsx` (`const leafDescribed = false && ...`, committed form was `!hasControl && ...`), which puts the description inside the label button so its accessible name becomes "Add Step… Adds a process step ...". I left that peer edit alone; whoever owns it must either restore `leafDescribed` or update the test.
- Runner: `matrix-v3/lib.mjs` `performVerb` now returns `pass:false` ("... is disabled on its <surface> surface; a disabled control cannot run") when the chosen control, or for History rows the nested run button, is `aria-disabled="true"` or natively disabled, via the new `isDisabledControl`. Probes `ck-disabled.mjs` (negative control) and the `ckp.checkout` check (positive) verify it; results below.

Native cargo result: `cargo test -p semio-plugin-tests-14-2 --lib -- checkout_checkpoint` = 2 passed, 0 failed (`checkout_checkpoint_without_any_checkpoint_is_a_typed_refusal` and the existing `checkout_checkpoint_without_an_id_returns_to_the_current_checkpoint`). The refusal law asserts the `app.command.unsupported` code, which the former untyped string fault did not carry. `C:\t\checkout` removed.

Runner verification: negative control `ck-disabled.mjs` (Checkout on a document with no checkpoint) now returns `pass:false, "Checkout Checkpoint is disabled on its history surface; a disabled control cannot run"`; positive control `2d.ckp.checkout` still PASSES (Nodes 13 -> 14 -> back to 13).

## Incident (my fault, repaired)
While restoring `🍃️item/🟦️.tsx` after the temporary revert, my script picked the first directory ending in `item` and overwrote `🌳️Tree/↕️sortable-item/🟦️.tsx` with the TreeItem copy (about 20:03), removing `SortableTreeItem`. The coordinator restored it from HEAD (`git diff` on it is empty now). I then re-applied my three `aria-disabled` lines to `🍃️item/🟦️.tsx` (they had been left removed): diff is now exactly 4 insertions (`disabled = false` plus 3 attributes). Tree component tests with the repo config: 77 pass, 1 fails (the peer's `leafDescribed = false` edit, see above). `http://127.0.0.1:6087/` loads headless with no pageerror (`ck-load.mjs`).

READY (TS live) for gaps 1, harness and 2D checkout; gap 2 (typed refusal) READY FOR WASM (laws green natively).

## Final Tree run
After the coordinator removed the stray `leafDescribed = false &&` in `🪢️views/🟦️.tsx`, the full Tree component file under the repo config (`🧪️tests/🧩️dom-components/🎚️config/🟦️.ts`) passes: 1 file, 78 of 78 tests. `C:\t\checkout` is removed.

READY (TS live; typed refusal READY FOR WASM)
