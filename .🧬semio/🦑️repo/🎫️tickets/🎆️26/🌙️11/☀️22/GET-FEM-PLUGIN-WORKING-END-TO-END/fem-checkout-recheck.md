# FEM Checkout Recheck (read-only audit)

Scope: the two failing 2D rows in the newest live run (`🗑️generated/matrix-v3-0004/2d/results.jsonl`, written 11-30 02:40). No source was edited and no tree-modifying git command was run. Only `git diff` and `git --no-pager diff --stat` were used, read-only.

Row definitions are in `matrix-v3/checks-core.mjs` (not `run.mjs`; `run.mjs` has no `ckp.` rows), lines 565-620.

## 1. Source changes from the checkout report, present in current files?

| Report claim | Location | Present | mtime (local) | In served wasm (21:20 build)? |
|---|---|---|---|---|
| Typed refusal `app.command.unsupported` for checkout with no checkpoint | `🧰️framework/.../🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs` l.361 | yes | 11-29 19:40 | yes (before 21:20) |
| Native law `checkout_checkpoint_without_any_checkpoint_is_a_typed_refusal` | `.../🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-4/📚️archive-load-reload-and-revert/🦀️.rs` l.198 | yes | 11-29 19:41 | n/a (test) |
| `TreeItem` `disabled` prop, `aria-disabled` on all layouts | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🍃️item/🟦️.tsx` l.76, 214, 356, 501 | yes (3 attributes plus `disabled = false`) | 11-30 00:19 | n/a (TS) |
| `TreeDataItem.disabled`, `TreeItemProps.disabled` | `.../🌳️Tree/📋️data/🟦️.ts` l.103-104; `.../🧩️props/🟦️.ts` l.129 | yes | 11-28 21:36 / 11-25 | n/a (TS) |
| `TreeDataItemView` passes disabled | `.../🌳️Tree/🪢️views/🟦️.tsx` l.78 | yes | 11-29 20:39 | n/a (TS) |
| Interpreter maps `disabled`, drops `onClick` while disabled | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx` l.218, 226 | yes | 11-29 23:52 | no (after 21:20; TS live bundle only) |
| Law `Disabled tree row` | `.../🌳️Tree/🧪️tests/🧩️component/🟦️.tsx` l.1090-1102 | yes | 11-28 21:37 (dir) | n/a |
| Peer edit `leafDescribed = false &&` | `.../🪢️views/🟦️.tsx` l.45 | reverted (now `!hasControl && ...`) | | |
| Runner `isDisabledControl` gate | `matrix-v3/lib.mjs` l.500, 512 | yes | | n/a |
| Settle sleeps around the commit (`sleep(2500)` before and after) | `matrix-v3/checks-core.mjs` ckp.checkout | yes | | n/a |

Result: every claimed source change is present. The only Rust file the checkout fix touches predates 21:20.

## 2. Rust changes after 21:20 on 11-29

Rust files under `🧰️framework/.../🔨️modules` modified after 21:20 on 11-29 (about 70 files, 21:32 on 11-29 to 02:45 on 11-30). Relevant ones:

- `🏪️store/🕰️history/🏁️replay/🦀️.rs` and `🔌️plugin/🎮️command/📥️admission/🦀️.rs`, `🔌️plugin/🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs`: 11-29 23:52 (uncommitted diffs: `cancel_requested`, `progress_pending` for Resumable shapes, replay `constructing` as `Option<demand>`). None of them mentions checkout or checkpoint (`git diff` grep count 0). They do change latest-wins command admission and replay construction, which is the path a checkout takes after an edit.
- The reserved-route and archive-law files were NOT changed after 19:41.
- Served wasm build time was not verified. If the 21:20 build is accurate, none of the post-21:20 Rust edits is in the tested binary.

## 3. What the failing rows assert and which value breaks them

### 2d.ckp.checkout (History Checkout Checkpoint)
Pass condition: `p.pass && c.pass && e.pass && enabled >= 0 && r.pass && back >= 0`.

Observed: `commit: true; edit: true Nodes 13->14; Checkout row enabled after 8 ms; ; via history; execute 1504 ms; Nodes back to 13 after -1 ms (now 14)`.

The breaking value is `back = -1`. The `until(Nodes === 13, 30 s)` timed out and Nodes stayed at 14. `r.pass` was true only because the runner counts a click as success (there is no verify step on checkout).

Screenshot `2d.ckp.checkout.png`: NODES [14]. Check In shows `[1]`, meaning the uncommitted edit is still pending. The COMMANDS list shows `Create node n-6767` at the top with no "Checkout Checkpoint" entry. So the checkout produced no command at all: it was dropped, superseded, or parked without a state change.

The same failure appears in `matrix-v3-1946` (11-29 22:49, identical observed text, back -1 after 30 s) and `matrix-v3/` (the same text). The `fem-checkout-checkpoint.md` PASS (2423 ms) has no saved result file.

### 2d.ckp.switch-alternative (Palette Switch Alternative)
Observed: `alternatives [{trunk, current:false},{alternative, current:false}]`.

The check reads `current` from `textContent` matching `/\bCurrent\b/` on elements whose id contains `framework.history.alternative.`. Two rows were found, so the precondition (`rows.length >= 2`) held and no commit/create ran. `from = rows.find(current)` was undefined, so it returned the list.

Screenshot `2d.ckp.switch-alternative.png` shows the alternative row with `Current · Branched by client-...` and the Main line row with a Switch button. So the UI marks the alternative as current, and the DOM read in the check does not see it.

The tree row renders the description as a child `span` inside the element that carries `id={id}` (`🍃️item/🟦️.tsx` l.504-530), so `textContent` should contain "Current". I did not run a live DOM probe, so the exact mismatch (id element vs description slot) is unconfirmed.

## 4. Root cause and owner

### 2d.ckp.checkout: most likely a race, triggered by the harness, with the lost command most likely in the wasm path
- The check runs `addNode` (edit e), waits only for the Nodes count, then opens History and clicks Checkout after about 8 ms. It has no settle after the edit. The checkpoint report itself found that a commit issued right after an edit was lost until it had a 2500 ms settle, and the same class of race applies here.
- Checkout is then silently lost: no command row, no state change, and the runner reports success. The 1504 ms "execute" time is the runner's fixed wait and is not evidence of work.
- TS is not implicated. The row is enabled (`aria-disabled` absent), so the click reaches the nested run button.
- The typed refusal is not involved. An enabled row implies `history.current_checkpoint_id` is Some, so the refusal path (which would show a notice) cannot fire.
- Candidate wasm-side points to verify if the settle does not help: `commit_framework_history_route` checkout path (`Pins{changed}` to Repin stage, and `CheckoutChildren` after `checkout_cascade_pins`, reserved-routes l.233-240) may park the command without a visible row; and latest-wins admission races (`PendingLatestWinsCommand`, changed after 21:20).

Classification: harness first (add a settle after edit e and assert the outcome: Check In clears and a Checkout row appears), then wasm if it still fails with the settle in place. Not TS.

### 2d.ckp.switch-alternative: harness
The UI shows the Current marker, so the product is behaving. The fault is in the check's DOM read (`alts()` in `checks-core.mjs` ~l.577). Fix in the harness, after a live probe confirms which element carries the id and whether it contains the description, for example:
`[...document.querySelectorAll("[id*='framework.history.alternative.']")].map(e => [e.tagName, e.id, e.textContent])`.

## 5. Gaps in the earlier report

- `fem-checkout-checkpoint.md` says "READY (TS live; typed refusal READY FOR WASM)". The newest runs (22:49 and 02:40) still fail `2d.ckp.checkout`, so that verdict is not supported by any saved run for 2D.
- The runner's `pass` for checkout is not tied to the outcome, so a lost checkout reads as PASS on the action step. This is a harness weakness that hid the loss until the final assertion.
- The "PASS 2423 ms" run has no saved result file to check.
- 3D was not checked.
