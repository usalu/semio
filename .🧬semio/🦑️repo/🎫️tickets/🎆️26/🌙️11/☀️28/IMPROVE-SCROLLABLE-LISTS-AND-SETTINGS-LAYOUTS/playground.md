# Playground layout and compact menus

Open the [local playground](http://127.0.0.1:6071/#/playground). The stage and searchable asset picker share a workspace on desktop. On a narrow phone they stack, with the picker above the timeline. The empty section shows its ground line and metre scale. Scene settings and keyboard shortcuts expand on request.

The picker shows 24 assets per page, reports the range and lets the reader reach every ready asset. Search resets to the first page. Cancelling a catalog load leaves the available assets in place and offers a retry. The search and paging controls stay put while the rows scroll. An overflowing pane has a visible scrollbar, and using it outlines its parent.

The shared Staffage select sizes to its contents across its 18 call sites. In Chromium the open English representation option measured 62 CSS pixels wide at a 1200-pixel viewport. Before the correction it measured 451 pixels. In German it measured 154 pixels at a 390-pixel viewport. The catalog sort menu measured 61 pixels on desktop and 90 pixels on a touch phone. Keyboard selection and touch selection worked.

The timeline scrolls through placement tracks under a sticky ruler. The tick spacing adjusts to the available drawing width. With 18 placements on a one-hour timeline, scrolling moved the rows by 397 pixels, kept the ruler fixed and left all 18 time labels legible.

## Checks

- [Workspace geometry and paging](./playground-layout.md)
- [Desktop, phone and landscape browser checks in German](./playground-browser.md)
- [Catalog dropdown browser checks](./catalog-sort-picker.md)
- [Draggable scrollbar, reserved gutter and parent emphasis](./scrollbars.cjs)
- [Timeline scrolling and tick spacing](./timeline-scroll.cjs)

A zoomed drawing also has a keyboard-operable horizontal scrollbar. Fit uses the actual available pane dimensions, including on phones. [Print zoom browser checks](./playground-scroll.cjs)

The Staffage React typecheck exposed a TypeScript narrowing error in the shared GLB exporter. The normal encoding branch now narrows the quantization state before writing it. The Staffage React typecheck and GLB compact-normal oracle both passed.

The live development catalog finished loading all 375 assets in Chromium. Repeated Next page clicks reached page 16, which showed assets 361–375. The demo still runs on port 6071.

The full React suite ran during the edits. Its two horizontal scrolling regressions and the GLB download regression passed on their final targeted runs. One check remains unverified: the authored-catalog test exceeded its five-minute validation budget both in the full suite and in isolation. The live 375-asset paging check above exercises the user-facing development path. It does not establish a clean offline validation for every asset.
