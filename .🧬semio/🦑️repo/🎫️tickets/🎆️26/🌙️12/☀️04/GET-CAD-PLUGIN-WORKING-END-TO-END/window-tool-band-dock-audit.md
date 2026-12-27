# Window tool-band dock clearance audit (2026-12-26)

## Reproduction path

The strict browser check on candidate `6114674d896f` observed the Diameter button's computed pointer-events as auto, but its center point was covered by `mode-dock-tab-close`. Static layout tracing found the tool band uses a smaller bottom reserve than the window pane layout.

In live `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🟦️.tsx`, the parent measures shell dock overlap into `bottomDockPx` using `windowBottomDockReservePx(bodyRect, chromePanels...)` (around lines 309–322). `paneBlockEndReserve` then includes both `var(--chip-row-height)` and the measured dock reserve (line 323). That reserve is passed to the anchored panes and the result overlay. `WindowToolBand` instead places its absolute child at `var(--window-frame-bottom-clearance) + var(--chip-row-height)` only (lines 191–193), omitting `bottomDockPx`.

The earlier warm source at `/Users/ueli/.sbc/w-v192r/🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🟦️.tsx` mounted the prompt directly in `window-body` with that same frame-clearance-plus-chip-row offset (around line 150). It also had no dock reserve in the prompt positioning. The live wrapper change did not close the gap: it still positions its inner absolute prompt with only those two terms.

The narrow geometry correction is to apply the already measured bottom dock reserve to the prompt's bottom inset along with the frame clearance and chip row. Keep the existing WindowChrome/frame clearance and dock measurement as-is. Reuse the same dock reserve source as `paneBlockEndReserve`; the live value should move above the close button by the actual measured overlap rather than by a guessed constant. Parent owns implementation and the strict browser geometry trace.

## Existing tests

- `🧰️framework/🔨️modules/🖱️ui/🔨️modules/🪟️window-pane-exclusivity/dock-reserve.test.ts` checks `windowBottomDockReservePx` against neutral JSON cases and a separate loop oracle. It covers the measured reserve calculation, not its use by WindowToolBand.
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/🧩️component/🟦️.tsx` around lines 420–438 verifies the tool value button has pointer events, stays in the transparent band and receives clicks. It does not measure overlap with a dock control.
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/🪜️tool-prompt/🟦️.tsx` tests prompt contents and button activation, not placement.

The missing regression is the integration of a nonzero dock reserve into the band position (plus the existing strict browser center-hit assertion). No files were edited and no build was started.


## Qualification after checking the exact Pages candidate

The browser hit result on `6114674d896f` is not sufficient to validate the source-level dock-reserve hypothesis. Parent verified that the isolated Vite overlay changed JavaScript while Tailwind scanned the older warm source, and the packed CSS has zero `@container` rules and no new bottom arbitrary utility. The missing CSS can change the tool band's placement, so the strict pointer hit is confounded.

The physical scratch source `/Users/ueli/.sbc/w-r3dec26` does contain `WindowToolBand`, `@container`, and the bottom-calculation class. Its UI stylesheet `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css` has `@source "../../"`, which is relative to that stylesheet and covers the physical `framework/ui` tree. A full Vite build from this scratch tree should therefore let Tailwind scan the actual class-bearing source; this was verified from source and path resolution only, without building.

The installed and declared Tailwind version is 4.3.3. Its supported CSS mechanism for classes not visible to the scanner is `@source inline(...)`; a disposable overlay build can add the exact new utility tokens through an overlaid UI stylesheet or put the overlay source under an explicitly scanned source path. The current JS `load` overlay alone is not a Tailwind source registration.

Treat the browser failure as unresolved until CSS tokens are present and the strict center-hit trace is repeated. The source-level difference remains: WindowToolBand omits the dock reserve that panes consume, but the packed candidate does not isolate that behavior.
