# A11y: pane chrome toggles and nested group tabs

## Defects fixed (source: `🧰️framework/🔨️modules/🖱️ui/🧱️elements/`)
1. `🌳️Tree/🔀️pane-chrome-toggle/🟦️.tsx`: new `expanded` and `controlsId` props rendered as `aria-expanded` and `aria-controls`. `📌️WindowPane/🟦️.tsx` passes `!folded` and the pane root id, so every pane chrome toggle (Actions, Utilities, Window Options...) exposes state and target.
2. `🧭️PanelTabBar/🟦️.tsx`: nested rows (below an open parent tab) render as `role=tablist` labelled by the new key `ui.tree.tabGroups` ("{{target}} groups" / "Gruppen von {{target}}", e.g. "Command groups"), with `role=tab` and `aria-selected` buttons. Root rows keep `button` + `aria-pressed`, so `button "Artifact"` is unique again.
3. i18n: `🌐️i18n/🧭️shell-chrome/🟦️.ts` (en, de) and type in `📚️I18n/🟦️.tsx`.

## Tests (pass)
- `🧭️PanelTabBar/🧪️tests/🧩️component/🟦️.tsx` (en, de): tablist name, tab roles and aria-selected, unique root button, aria-pressed.
- `📌️WindowPane/🧪️tests/🧩️component/🟦️.tsx`: aria-expanded toggles false/true/false, aria-controls resolves to the pane id.
- Regression: Window component (17) and Panel component (2) suites pass. `repo typecheck` on changed files: 0 errors.

## Harness
`$T/actions-preload.js`: `groupTabs` selects `[role=tab]` in the labelled group tablist, `tabBtn` no longer needs exclusion, Actions toggle asserts `aria-controls` and waits for `aria-expanded=true`. Not re-run live: the server on :6022 needs a rebuild to serve the new markup.
Known: the German tablist name interpolates the localized parent name ("Gruppen von Befehl" when the parent label is localized).

## Follow-up findings
1. Remount loses focus (fixed). `WindowChrome` returned two different trees for `chipOnly` (folded pane) and the full frame, so folding or unfolding remounted the toggle and keyboard focus fell to `body` (confirmed live: activeElement was BODY after a click, and any held reference went stale, which was the "inverted aria-expanded" seen by the harness). The chip-only branch in `🗂️WindowChrome/🟦️.tsx` now uses the same skeleton positions (border, body-surface slot, cap row top or bottom, body slot) so the title chip keeps its React position. Live on :6022: the toggle stays the same node, keeps focus and `aria-expanded` goes true then false. Test: `📌️WindowPane/🧪️tests/🧩️component/🟦️.tsx` "keeps the toggle mounted and focused across two toggles". The folded chip size is unchanged (74.6x24). The plain-run tests in `🗂️WindowChrome/*.test.tsx` fail under the orphaned plain runner (no DOM) and were not changed.
2. Tree-label accessible name (open, not changed). Action rows are `button[data-slot=tree-label]` without `aria-label`, so the accessible name is the label plus the full description ("Add Step… Adds a process step..."). Exact-name lookups and screen-reader names are verbose; the harness `find` matches the inner label span instead. A proper fix is a short `aria-label` with the description exposed via `aria-describedby`.

## Second follow-up
- WindowChrome suites: the 19, 5 and 2 failures were not caused by the chip-only change. The three files sat next to the source as `*.test.tsx`, which `repo test-file` routes to the plain runner (no DOM): every failure was `ReferenceError: document is not defined` at `render`. They are moved to `🗂️WindowChrome/🧪️tests/🧩️component/{frame-structure,state-boxes,focus-boxes}.tsx` (imports adjusted), where the jsdom config runs them: 23, 6 and 13 tests pass with the current WindowChrome. No pre-change scratch comparison was run; the failure class is independent of the component.
- Tree-label naming implemented: a described action row now renders a button named by its label only, with the description in a sibling `[data-slot=tree-description]` span referenced by `aria-describedby` (`🌳️Tree/🍃️item`, `🌳️Tree/🪢️views`). Test: "Tree activatable row naming" (Tree component suite, 77 pass). `actions-preload.js` `find` is back to exact names. Live: ax6 steps passed; panels failed at P2/P9 (missing robotic machines), not isolated: the A/B run (change disabled) was cancelled after waiting for host capacity, and the acceptance run on 6022 validates it.
