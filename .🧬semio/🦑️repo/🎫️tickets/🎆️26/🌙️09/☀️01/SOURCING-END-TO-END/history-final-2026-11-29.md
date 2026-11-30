# History-final report 2026-11-29

## Root causes
1. Transfer/Document command lists empty (history ioEntries step en+de; surfaces "window Actions panes..." and "moved commands... keyboard" en+de): journey bug, not product. The footer Command category tab toggles: clicking an already open category collapses it. The steps clicked the tab unconditionally, and since the restock agent's `commandKit.open` only clicks when needed, earlier steps leave the category open.
2. "create alternative branches" (en+de, deterministic, not a flake): product bug. In the History panel the alternative row's `tree-label` button measured width 0 (name "Alternative"/"Main line" invisible): the label is `flex-1` with basis 0, the description (branched-by text) is `min-w-0 truncate` at its full content basis and took the whole header width, so the label shrank to nothing and Playwright rightly saw it as not visible. Affects every Tree item with a description in a narrow pane.

## Fix (files)
- `$T/journey-kit.ts`: `commandKit.list(category)` (opens the panel, clicks the tab only if none of that category's commands is listed, counts staged-form execute buttons, returns the ids); `keyboardOpen` presses Enter on the tab only if neither row nor staged form is visible.
- `$T/journey-history.ts`: ioEntries step uses `commands.list("transfer")`; the local `category` helper is removed.
- `$T/journey-surfaces.ts`: `commandRows = commands.list`; the Document category click at the description step replaced by `commands.list("document")`.
- Product: `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🍃️item/🟦️.tsx`: SUPERSEDED, see Follow-up. TS only; served live by the host.

## Runs on 6081 (build 12, capacity grants)
- history en, step "create alternative branches": FAIL before (width 0 evidence), PASS after fix.
- history de, steps alternative + ioEntries: 2/2 PASS (en ioEntries passed in an earlier full run with the kit fix: 1 of the remaining steps; that run still failed alternative before the product fix).
- surfaces en+de, steps "window Actions panes..." and "moved commands...keyboard": 4/4 PASS.
- Debug probe prints removed from journey-history.ts (0 `[DEBUG]` left). No full history/surfaces rerun yet after the final edits.

## Wasm rebuild
Not needed (journeys + TypeScript renderer only).

## Open
- Run the full history and surfaces journeys once more to confirm 117/117 and surfaces full; `tree-row-rects` unit test was not run for the Tree item className change.
- Scratch logs in `$T/🗑️generated/hf/`.

## Follow-up (coordinator review)
- Token check: the ui package has `treeItemSecondaryTextClassName` (chrome) as the secondary text utility and no width token; the arbitrary `max-w-[70%]` was removed. Final fix in `🍃️item/🟦️.tsx`: both label sites get `flex-auto` (basis = content, still shrinkable) instead of the zero-basis `flex-1`, so the label shares the shrink with the already truncating description and cannot collapse to width 0. The pinned `treeItemLabelSlotClassName` constant is untouched.
- Browser after final fix: history "create alternative branches" en and de PASS (live TS, no rebuild).
- Unit tests via `repo test-file` under capacity grant (log `$T/🗑️generated/hf/tree-tests.log`):
  - `tree-row-rects/🟦️.ts`: 8 pass, 1 fail: "leaves layout as the single writer of tree row geometry" expects `TreeRowMetrics::from_theme(theme)` in `🖱️ui/🎯️targets/🧊️wgpu/🖌️paint/🦀️.rs` (unchanged since Nov 22; the string is absent). Unrelated to the Tree item change; pre-existing Rust-side drift. The label-constant pin test passes.
  - `🧪️tests/drag-places.test.tsx`: fails with `ReferenceError: DOMRect is not defined` (routed to the plain bun suite without a DOM); unrelated to this change. The other Tree tests are `.tsx` fixtures or `.rs` laws without a runnable test-file entry.
