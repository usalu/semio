# UI routing verification, 2026-11-30

Scope: every file under `🧰️framework/🔨️modules/🖱️ui/` matching `**/*.test.tsx` or `**/🧪️tests/*.tsx` (direct child of `🧪️tests`), which is the new include list in `🧰️framework/🧪️tests/🧩️dom-components/🎚️config/🟦️.ts`. Each file was run with `repo capacity run --memory=1536 --cpu=1 -- repo test-file <file>`, one at a time. Logs: `🗑️generated/ui-routing-<n>.log`, index `🗑️generated/ui-routing-index.tsv`, file list `🗑️generated/ui-files.txt`.

Totals: 24 files, 23 pass, 1 fail (`dock-content`), 1 fail (`footer-chips`). Test cases: see the table. Select rerun (n=16) was cancelled by the capacity warden (SIGTERM) on the first run and passed on rerun.

| n | File (under 🖱️ui) | Route | Tests pass/total | File result | Failure cause |
|---|---|---|---|---|---|
| 1 | 🔨️modules/👁️offscreen-culling/offscreen-culling.test.tsx | vitest (jsdom) | 7/7 | pass | |
| 2 | 🔨️modules/🫳️pointer-drag/layer.test.tsx | vitest (jsdom) | 15/15 | pass | |
| 3 | 🧱️elements/🃏️CardStack/🟦️.test.tsx | vitest (jsdom) | 6/6 | pass | |
| 4 | 🧱️elements/🈯️LanguageChoice/language-choice.test.tsx | vitest (jsdom) | 5/5 | pass | |
| 5 | 🧱️elements/🌈️Surface/🧪️tests/frame-press.test.tsx | vitest (jsdom) | 1/1 | pass | |
| 6 | 🧱️elements/🌳️Tree/🧪️tests/drag-places.test.tsx | vitest (jsdom) | 5/5 | pass | |
| 7 | 🧱️elements/🌳️Tree/🧪️tests/⌨️roving-tabindex.tsx | vitest (jsdom) | 5/5 | pass | |
| 8 | 🧱️elements/🌳️Tree/🧪️tests/🧲️drag-drop.tsx | vitest (jsdom) | 5/5 | pass | |
| 9 | 🧱️elements/🎨️Canvas/🧪️tests/app-mode-nav.test.tsx | vitest (jsdom) | 1/1 | pass | |
| 10 | 🧱️elements/🎨️Canvas/🧪️tests/dock-content.test.tsx | vitest (jsdom) | 0/1 | **FAIL** | `ENOENT` opening `🎨️.css`: test resolves `🧰️framework/🔨️modules/🖱️ui/🎨️styling/...` relative to `process.cwd()`, which under this config is `🧰️framework/📦️packages/🟦️typescript`. Cwd-dependent path; the jsdom root changed the cwd. Likely a routing regression (plain bun ran from repo root). Not verified against the pre-change run. |
| 11 | 🧱️elements/🎨️Canvas/🧪️tests/drag.test.tsx | vitest (jsdom) | 7/7 | pass | |
| 12 | 🧱️elements/🎨️Canvas/🧪️tests/footer-chips.test.tsx | vitest (jsdom) | 9/17 | **FAIL** | 8 cases `keeps ... panels above the canvas without reserving window space`: `AssertionError: expected '1' to be '0'`. Test stubs `Element.prototype.getBoundingClientRect` for one fixed rect; jsdom has no layout, so the assertion is a jsdom-layout expectation, not a plain-bun one. Under plain bun it could not have run at all (no `document`), so it failed before too, with a different error. Not re-run before the change to confirm. |
| 13 | 🧱️elements/🎨️Canvas/🧪️tests/shared-border-dock.test.tsx | vitest (jsdom) | 18/18 | pass | |
| 14 | 🧱️elements/🏷️Label/🧪️tests/🟦️.test.tsx | vitest (jsdom) | 4/4 | pass | |
| 15 | 🧱️elements/📊️Table/drag.test.tsx | vitest (jsdom) | 2/2 | pass | |
| 16 | 🧱️elements/🔽️Select/unset-value.test.tsx | vitest (jsdom) | 2/2 | pass | First run cancelled by capacity warden (SIGTERM, `capacity.wait-cancelled`), not a test failure. Rerun in `🗑️generated/ui-routing-16-rerun.log`: pass, exit 0. |
| 17 | 🧱️elements/🧪️NavbarExampleSelect/🧪️tests/🟦️.tsx | vitest (jsdom) | 6/6 | pass | |
| 18 | 🧱️elements/🧭️PanelTabBar/aria-pressed.test.tsx | vitest (jsdom) | 2/2 | pass | |
| 19 | 🧱️elements/🧭️PanelTabBar/drag.test.tsx | vitest (jsdom) | 7/7 | pass | |
| 20 | 🧱️elements/🧭️PanelTabBar/group-repress.test.tsx | vitest (jsdom) | 2/2 | pass | |
| 21 | 🧱️elements/🧭️PanelTabBar/shared-border.test.tsx | vitest (jsdom) | 8/8 | pass | |
| 22 | 🧱️elements/🪢️SharedBorderRow/round3-framework.test.tsx | vitest (jsdom) | 17/17 | pass | |
| 23 | 🧱️elements/🪢️SharedBorderRow/shared-border.test.tsx | vitest (jsdom) | 9/9 | pass | |
| 24 | 🧱️elements/🪢️SharedBorderRow/wrap.test.tsx | vitest (jsdom) | 10/10 | pass | |

## Notes
- No log contains `document is not defined` or `DOMRect is not defined`; every file ran under vitest/jsdom. The logs do not record the pre-change route, so "failed before" is inferred from the test code, not measured.
- Failing files: 10 (cwd-dependent CSS path, likely regression from the routing change) and 12 (jsdom layout expectation, first exposed by the routing change).
- Not run: none of the 24 files was skipped. Rust laws under `🖱️ui/**/🧪️tests` are out of scope (TS/JS only).
