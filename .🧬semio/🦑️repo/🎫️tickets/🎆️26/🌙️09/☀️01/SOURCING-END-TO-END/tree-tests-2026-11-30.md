# Tree tests, 2026-11-30

## 1. `tree-row-rects` (stale grep, not a product defect)
The wgpu painter does derive its row metrics from the theme. Since Nov 22 it does so through the retained-tree painting submodule: `TreeRowMetrics::for_presentation(theme, tree.presentation).with_inline(inline)`. `from_theme` is just `for_presentation(theme, Standard)`, so the test grep for the old call site was stale. Single source of truth intact: `Theme::tree_row_height` = `dom::TREE_ROW_UI_SPACING` x ui spacing = React `treeRowUiSpacing`.
Fix: `🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🌳️tree-row-rects/🟦️.ts` "leaves layout as the single writer": now pins the painter's `for_presentation` call, rejects any numeric `row_height` literal in the paint tree, and pins the layout derivation (`from_theme` = Standard `for_presentation`, `row_height: theme.tree_row_height`, Touch = `standard_row_height.max(TREE_ROW_TOUCH_MIN_PX)`). Nothing removed. The behavioural DOM/wgpu parity already exists: the TS twin and the Rust law `🖱️ui/🧪️tests/🌳️tree-row-rects/🦀️.rs` (live wgpu arena, hit-test) read the same fixture `🧫️fixtures/🌳️tree-row-rects/🔣️.json`. The Rust law was not re-run (no Rust change, no cargo build under the load).

## 2. `drag-places.test.tsx` DOM routing
Cause: the framework DOM Vitest config (`🧰️framework/🧪️tests/🧩️dom-components/🎚️config/🟦️.ts`, declared in the framework package `vitestConfigs`) only included `🧪️tests/🧩️component/**`. All 21 `*.test.tsx` and the `🧪️tests/*.tsx` vitest files under `🖱️ui` (Tree roving-tabindex also failed: `document is not defined`) fell to plain bun.
Fix: include list extended with `🖱️ui/**/*.test.tsx` and `🖱️ui/**/🧪️tests/*.tsx` (all such files import vitest, none bun:test). Routing stays declared in that one config; no per-file markers.
Law added to `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests/🟦️.ts`: Tree `drag-places.test.tsx`, `⌨️roving-tabindex.tsx` and the component file are owned by that config (test-file law: 32 pass, 0 fail).

## Results (`repo test-file`, capacity grant) for `🌳️Tree/🧪️tests`
| File | Route | Result |
|---|---|---|
| drag-places.test.tsx | vitest (jsdom) | pass (5 tests) |
| ⌨️roving-tabindex.tsx | vitest (jsdom) | pass (was 3 pass / 2 fail plain) |
| 🔤️text-flow/🟦️.tsx | plain | pass (4) |
| 🧩️component/🟦️.tsx | vitest | pass |
| 🧲️drag-drop.tsx | vitest | pass |
| ⌨️roving/🦀️.rs, 🧲️drag-drop/🦀️.rs, 🪟️window/🦀️.rs, ⌨️tui/🦀️.rs | Rust laws | not runnable via `repo test-file` (TS/JS only), not run |
Plus `tree-row-rects/🟦️.ts`: 9 pass, 0 fail (was 8/1).

## Other
Wasm rebuild: not needed. Not re-run: the other 16 `*.test.tsx` now routed to jsdom (Canvas, PanelTabBar, SharedBorderRow, Table, Select, Label, Surface, LanguageChoice, CardStack, pointer-drag, offscreen-culling); their owners should confirm. Capacity queue wait was ~25 min.

## Follow-up: the two Canvas files that failed under jsdom
- `🎨️Canvas/🧪️tests/dock-content.test.tsx`: resolved its stylesheet with `resolve("🧰️framework/...")`, i.e. against the cwd. Now `resolve(import.meta.dirname, "../../../🎨️styling/🖌️ui/🎨️.css")` (a `new URL(..., import.meta.url)` fails under vitest: "URL must be of scheme file"). It is already a real-Chromium test (`launchChromium`), so it needed no re-routing. Passes (1 of 1, vitest jsdom route, Chromium path executed).
- `🎨️Canvas/🧪️tests/footer-chips.test.tsx`: it has no layout assertions that need a browser (the one rect case stubs `getBoundingClientRect`), so no real-browser routing. The 8 failing cases expected `useShellChromePanelBoxes().length` of `"0"` for a visible anchored Panel, but `🖼️Panel/🟦️.tsx` deliberately publishes its own occupied box (`publishShellChromePanelBox`, the registry the safe-area rule reads), so the expectation was wrong and the test had never run before (it needs a DOM). It now asserts the published occupancy is exactly that panel's anchor (stronger than a count), titled "publishing only its own occupied box, never window space"; the remaining absolute / z-panel / centring assertions are unchanged. Passes 17 of 17.
- Routing law (test-file suite): 32 of 32 pass.
All via `repo test-file` under a capacity grant.
