# Draw range selection across virtualized Layers

The authored browser journey covers a three-row range entirely in the mounted tree. A source-derived gap remains when the anchor scrolls out. `Tree/🟦️.tsx:224–244` computes its range from currently resolved sections; `🎨️chrome/🟦️.tsx:86–103` traverses only their materialized rows. `nextSelection` falls back to the clicked target when the anchor is absent. `Interpreter/🪟️tree-windows/🟦️.ts:554–591` turns the host result into a replace action; Draw’s Layers uses windowed slices of the logical child roster. Thus a first-to-last selection across an unmounted anchor is a specific candidate defect, not yet a browser-observed failure.

`probe-draw-virtual-range.mjs` generates one 192-rectangle SVG, uses the existing real `importSvg` file chooser and `waitImportedSvgTree` route, and clicks the first child. It scrolls the actual containing viewport to the last child, requires that the first ordinal is absent from the mounted tree, Shift-clicks the last, and requires exactly 192 selected on the real engagement status. Rows use `aria-level=2`, `aria-posinset`, and `aria-setsize=192`. It checks hosted component receipt before and after but does not independently hash hosted cores. `draw-virtual-range-law.json` is the neutral expected count; an independent AJV/schema check and `node --check` passed. No browser was started.

Run against an available ordinary host with the current exact receipt:

```sh
repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/probe-draw-virtual-range.mjs' http://127.0.0.1:6138/ en first b2f84991e90131692cd80a90802ef6f62b04ebcc0a2d40bdd5a4b65c8aa7ed8a
```

The guest exposes a full preorder topology and its interaction engine parses `range`, but Draw’s declared selection spec omits that merge; full topology also includes descendants of collapsed groups. The actor’s anchor after a host-generated replace is the last supplied target. Forwarding range directly is a diagnostic possibility, not a proven correct generic fix: it can change collapsed-row and anchor semantics. A safe TS change must preserve visible order, exact authoritative selected IDs, reverse and repeated range behavior, and unrelated trees. Establish actual browser behavior first.

## Browser observations

The ordinary Layers range routing on hosted guest `b2f84991…` reproduced the failure. A real click selected the first of 192 imported rows, scrolling mounted the last row and evicted the first, and trusted Shift-click still left one selected layer. The shell showed no error. The same guest receipt bracketed the full measurement.

A one-file diagnostic source overlay `.cache/dvr` sent the existing actor Range operation for the exact Draw Layers tree. It selected all 192 flat rows. A separate nested fixture kept 192 visible selectable rows and put two selectable shapes inside a group. The browser folded the group, verified its closed accessibility state and zero mounted descendants, evicted the first row and then Shift-clicked the last. The overlay selected 194 rows. The same guest receipt and exact transformed module `fdbdbdd7e48b66fd20244444c0a1d231635227c2c042746a6c527582e1cb61c4` were used. No browser faults were recorded in either overlay case. The nested control confirms the full actor topology does not provide the visible tree order for this gesture. The overlay was stopped and no source was changed.

The reports are `virtual-range-first-en/report.json`, `virtual-range-native-diagnostic-en/report.json` and `virtual-range-native-collapsed-diagnostic-en/report.json` under the ticket performance output. The [range design](📓️draw-virtual-range-design-2026-12-12.md) specifies revision and anchor behavior. The [neutral SQLite oracle](📓️visible-range-fixture-oracle-2026-12-12.md) passed four fixtures with six steps. Native integration remains open.
