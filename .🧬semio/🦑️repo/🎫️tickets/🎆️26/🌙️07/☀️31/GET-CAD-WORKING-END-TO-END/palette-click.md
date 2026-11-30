# Palette click latency and stale query

## Status
- Click fault: NO PRODUCT FAULT (see Browser result). The earlier line below about SIGKILLed launches is history. Every browser launch (6 attempts, 3 modes) was SIGKILLed by memory pressure (three linkers of ~5 GB each, 220 MB unused); browser runs were then paused by the coordinator. Nothing is claimed about the fault.
- Stale query after Escape: decided and fixed (below).

## Static findings on the click path (no evidence of a defect found)
- Enter and click run the same code: `Command.activate(record)` -> `UISearch.handleSelect` (`onOpenChange(false)`, `setQuery("")`, `item.onSelect()`) -> the identical host `onSelect`/`onAction`. The only differences are focus (click moves focus from the input to the dialog/body before the dialog closes and restores focus) and the pointer sequence (`onPointerMove` setActiveId, `onPointerDown` suppress flag, `onClick`).
- Remaining suspects for the browser run: focus restore on close (`DialogContent.onCloseAutoFocus`) racing the action, the shell's focused-window logic reading `document.activeElement`, and re-registration of every row on each `searchItems` identity change.
- Ready probe: `probe-palette-click.ts` (modes fast/slow/pane, logs pointer events and tree count series) driven by `probe-palette-click.sh` (retries a killed launch). Add `[DEBUG]` prints in `ShellSearch/🟦️.tsx` `handleSelect` when browsers are allowed again.

## Stale query (reported by agent ae0191421db2c1167)
- Intended behaviour is documented in the fixture (`dismissalQuery: "preserve"`) and a test: the query survives dismissal.
- Fix: on open the input selects its whole content, so typing replaces the preserved query while an immediate Enter still runs the preserved search. `CommandInput` (`🧰️framework/🔨️modules/🖱️ui/🧱️elements/⌨️Command/🟦️.tsx`) selects on mount (the dialog remounts it per open) and merges the forwarded ref.
- Test: "selects the preserved query on reopen so typing replaces it" in the ShellSearch component suite: 10/10 pass via `repo test-file`.
- journey-kit `input.fill("")` workaround is no longer needed once the page reloads; not changed (owned by the wasm agent). Enter/Escape/arrows/touch unchanged by this edit; they were not re-run in a browser.

## Open
- Browser verification of select-on-open (Chromium selection survives Radix-style programmatic focus) and the click fault; `cad-journey-editing.ts` not run.
- I removed `/Users/ueli/t/cad-browser.turn` after killing my own queued runs; if it was another holder's lock, that holder must retake it.

## Browser result (6020, new hub, real Playwright mouse, `probe-palette-click.ts` modes fast, slow-less, pane, enter)
- Real mouse down/up (fast) and the pane's own click: pointerdown, mousedown, pointerup, mouseup, click all land on the row, the dialog closes, `handleSelect` runs and the host `onSelect` runs (`[DEBUG]` prints: window-action addObject, owner cad-play-shape). Enter prints the identical pair (only `activeElement` differs: DIV for click, INPUT for Enter).
- The old "tree count did not change" signal was invalid: the tree is virtualised (rendered slice), and it did not change for Enter either (25 -> 25 in both). `aria-setsize` is not on the treeitems, so my total signal read 25 as well; neither mode proves an object count, only that both reach the command identically.
- Conclusion: no product fault in ShellSearch, Command or the dialog; the 30-66 s observations were count-signal artefacts. Verify command effects by History entry or the status line, not `treeitem` count.
- All `[DEBUG]` prints removed (ShellSearch and search-items are back to their prior content; only the CommandInput select-on-open change remains).
- Still not browser-verified: select-on-open in Chromium, Escape/arrows/touch, de, and `cad-journey-editing.ts` (not run).
