# Document editors and canvas ownership

This follows [editor controls](editor-controls.md). The earlier isolated Chromium check for media and ink ran successfully during this pass with the installed full Chromium channel. The complete application still needs verification.

## Document layout

Forms keep their heading hierarchy, accessible control sizes, validation feedback and scrolling. Stacked forms and toolbars stay framed when the last input is removed. Containers that host a surface keep the existing canvas mounted. The sticky toolbar wraps long actions, with scrolling for excess content. Styling no longer disables the compositor, draws individual outlines around every control or offsets adjacent frames.

The block editor now uses its own width for the layout decision. The list and palette scroll independently. Named palette sections use the shared disclosure controls, start expanded and retain their state through step changes. An empty palette takes no space. At 34 rem and below the choices sit beneath the list. At 20 rem and below the row actions sit below the title. Previews wrap or truncate their decorative contents. The design keeps spacing inside a control and joins the edges of adjacent controls.

The first populated test had 114 CSS pixels of horizontal overflow in a 156 pixel pane. A sticky toolbar fell below the viewport when the compositor assigned inline relative positioning. Scroll tests exposed an incomplete divider at 768 pixels and a doubled line at 544 pixels. The palette now has a stationary frame with an inner scroller. The compositor snaps normal cell ends to a painted boundary when both the clip and the cell end are within one CSS pixel of that boundary. It leaves independent edges, open sides and focus outlines alone.

## Editor behavior

- The issued ledger entry determines the destination for a queued utility switch. It previously read the active window again during execution. One regression test issued in plan and switched focus to world before dispatch. Plan now receives the switch. An input without an owner is refused.
- A release carries its ordering mark and drawing watch through the pointer queue using private symbols. Serialized command arguments contain neither. Each shell keeps its own delivery history and per-window choices, so an older answer cannot replace a newer utility. Release tracking retains 64 delivered marks per shell. The input sequence comparison remains in effect when a mark expires.
- The keyboard cursor, toolbar, scene and pointer session share an interaction snapshot for each picture. A utility declaration and gesture flags on different metadata records agree. Empty pictures restore defaults. Canvas fitting and Space follow the addressed canvas. Text composition, handled keys and embedded controls yield no pan or fit. The transform widget and map vertex drag check the owning pane before cancelling. Rig keys use the same canvas guard.
- Delete during composition used to produce a block removal. The list now rejects handled and composing input, and keeps continuous navigation separate from repeating destructive commands. Blur from an old row cannot finish a different rename.

## Evidence

| Check | Result and boundary |
| --- | --- |
| document-browser.cjs | Chromium passed 84 layout cases. Seven widths (156, 320, 321, 544, 545, 560 and 768), scales 1, 1.5 and 2, two input modes and two scroll offsets (0 and 71). The list and palette touched, the divider had one segment covering each interior pixel sample, cards and forms had no horizontal overflow, form actions joined and stayed at the bottom, and coarse palette buttons reached 44 pixels. Keyboard disclosure toggled by Enter and Space. |
| Browser scope | These are isolated React mounts with the production shared border compositor, shared rows, palette, disclosures, block card and preview functions and form container. The test substitutes small icon, button, surface, drag and layout ports and uses a synthetic list and form. It does not exercise a live plugin, real document persistence or every theme. |
| controls-check.cjs --browser | Narrow ink keyboard formatting and media controls passed with mouse and touch. The media controls use rendered markup. Earlier DOM checks for icon, link, table and media lifecycle also passed. |
| document-styles.cjs | PostCSS found 29 exceptions before the changes and zero after. Eight independent seam vectors passed with Ajv. |
| document-check.cjs | Four container decisions and six row keys passed. React Testing Library and jsdom verified grouped and ungrouped choices, both drag modes, target selection, folding, empty state and drag transfer. |
| canvas-check.cjs and picture-check.cjs | Seven window and focus cases passed. Split picture metadata and reset passed. Four delayed pointer deliveries passed with actual queue, ledger and choice modules. |
| editor-check.cjs | Four utility owner cases, release order, stale answers, app tools, command routing, window actions and shortcut isolation passed. This check uses extracted functions and controlled ports. |
| document-types.cjs | Six core modules passed a focused strict semantic check against limited UI and framework exports. The optional extended probe omits dependencies and reports unresolved context types. It is not a project type check. |
| document-modules.cjs | Parsed 38 source, test and harness files. The scene import of DocumentLibrary/session was unresolved. Other missing canvas and rig modules reappeared during this pass. |

## Integration

The fleet request failed before running suites. The initial operation failed to pin a repository tool. The retry (20261227T053151310Z-515-333rvt) exited with code 2 because the replica snapshot was stale or missing. The local five-file test request (20261227T053542597Z-35069-lr2zny) waited over 216 seconds to increase its memory reservation. The MCP request timed out after 300 seconds. Its log records a cancelled operation during tool promotion and no suite results. A search of workspace TypeScript sources found the scene reference to currentSignsV1 but no definition. The library is also imported by the shell for history, recovery, storage and menus. Full browser application, native rendering, platform parity and the rest of the monorepo remain unverified.

## Node graph

The empty graph starts and the in-place operator form now use the shared row compositor. The port buttons still follow their drawn rows. The form uses the actual pane dimensions, takes up to 384 CSS pixels in width, opens toward the larger vertical space and allows scrolling. The buttons can wrap. The opener regains focus on dismissal. Escape during composition remains with the input method. Superseded and unmounted file controls abort outstanding reads and ignore their late callbacks.

The graph-check.cjs harness uses React Testing Library, jsdom and the shared row implementation with controlled file readers, graph ports, labels, surfaces and frame hooks. It reproduced composition closing the editor before the change. It passed both Escape cases, focus return, three placement vectors, cancellation on a switch, two selection and dismissal sequences, and both empty graph starts. The repository test was syntax checked. Its Vitest run is outstanding.

The first isolated graph browser test placed the bottom of a form at 374 in a 360 pixel pane after repositioning a port. The row had mounted before its styling loaded. The form now declares absolute positioning at mount and the browser test checks the exact connection to the port as well as bounds and overflow.

The graph-browser.cjs rerun (20261227T054345796Z-68622-ekqmsa) passed all 18 combinations of three placements, mouse or touch, and device scales 1, 1.5 and 2. Each form stayed inside its pane, touched the intended port, had no horizontal overflow and produced a compositor path. Escape restored trigger focus at each scale and input mode. These mounts use the real operator component and compositor with a synthetic numeric port. Graph menus, shortcut help, path navigation, actual graph execution and other control types still need visual testing.
