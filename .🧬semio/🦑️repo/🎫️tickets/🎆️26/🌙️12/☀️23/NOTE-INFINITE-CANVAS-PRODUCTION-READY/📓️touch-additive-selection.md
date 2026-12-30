# Touch additive selection

`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/👆️ink-pointer/🟦️.ts:272–285` uses `event.shiftKey` as the only additive or invertive direct-pick signal. Without it, tapping a different block replaces the selection; the touch branch at 380–383 pans on empty canvas. The marquee tool can select a geometric area, but selecting two separated blocks while excluding an intervening block cannot be done by successive ordinary touch taps through this path. This is a source-backed limitation; no device run establishes what additional external keyboard or platform affordances a particular device supplies.

A neutral mounted pointer test can tap block A then nonadjacent B with pointerType touch and no modifiers and assert an explicit touch multi-select mode retains A and adds B, with a second tap removing B. Include cancellation, pinch takeover, locked items and ordinary single-tap replacement outside that mode. A visible, localized accessible selection-mode control can feed the existing additive/invertive selection path without inventing simulated keyboard modifiers; verify marquee and move semantics and avoid changing pointer capture ownership. No source, browser or build was changed.


## Implementation and evidence

The interactive browser palette now exposes an English/German localized Multi-select toggle when the scene supplies an interaction domain. Its pressed state is local to the current canvas scope; the control is disabled outside the direct-select tool. In this mode a touch on an unlocked block queues a pick and publishes the existing actor's additive or invertive merge only on release. A repeated touch removes the selected block. Locked blocks are left alone, touch on empty canvas pans without clearing the selection, and dragging past the touch threshold, cancellation, lost capture, or second-finger pinch discards the queued pick. Switching the mode off restores the existing touch selection and movement path; desktop Shift still uses the existing path in either mode. The selection is never simulated by setting keyboard modifiers.

The language-neutral fixture lives at 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖋️ink-canvas-surface/🤏️touch-selection.json. The mounted React regression checks exact actor merges, cancellation, pinch takeover, locked items, threshold movement, empty canvas, desktop Shift, and group command after selecting the first and third blocks. Separate localized rendered-control cases check English and German accessible names and pressed state. The lodash oracle 🧪️touch-selection-oracle.mjs independently checks the fixture's additive and invertive set results.

The focused test first failed on the missing control in run 20261228T065123908Z-69503-i8eqmr. The three focused mounted cases passed in 20261228T065352924Z-99752-qqr3vw, the independent oracle passed in 20261228T065352918Z-99754-aly42r, and the full maintained nine-file mounted configuration passed 198/198 in 20261228T065405316Z-2775-dqyz3n. These are JSDOM mounted tests and do not prove physical touch hardware, browser release qualification, or native WGPU parity. In touch multi-select mode, a drag on a block does not move it; turn the mode off to move the chosen set.


## Source-backed mobile-emulated Chromium

Ticket-only `🧪️touch-select-browser.html`, `🧪️touch-select-browser.tsx`, and `🧪️touch-select-browser.mjs` mount current React canvas source with a local adapter that applies actor selection merges. The test uses existing site CSS and trusted Chromium CDP touch input at 390×844; it is not the guest actor, physical touch hardware, a release build, or a release gate.

The first two runs lacked the fixture blocks' required `interactionId` and are invalid for selection. With actor targets supplied, run `20261228T065839818Z-61345-n8kheo` reached the visible localized toggle and produced additive one, additive three, and invertive three. It then produced an unexpected replace-three because the rapid second tap generated a trusted compatibility `dblclick` on three and opened the text editor. This was reported to the owner of the touch implementation; cancellation and pinch checks are in the probe but had not run past that assertion in this red run.


After the touch owner's double-click guard, Chromium run `20261228T070038928Z-86631-ap1rqc` passed the same rapid sequence: three trusted touch picks produced exactly additive one, additive three, and invertive three, and the local actor adapter ended with only one selected. A trusted compatibility double-click still occurred but no editor opened and no replace action was emitted. A trusted pointer cancellation and a two-distinct-contact trusted pinch left selection unchanged. No page errors were recorded.

At a 390×844 emulated viewport the localized toggle was visible within the viewport and touch-activatable. The existing site CSS used by this diagnostic yielded a 78×19 CSS-pixel box; because this stylesheet predates current source changes, it does not establish the rebuilt product's mobile target size. This test uses the source renderer with a local selection adapter, Chromium CDP emulation and old site CSS; it does not prove real guest-actor integration, physical hardware, other browsers or release qualification. Reproduce with `SEMIO_LANGUAGE=en repo tools exec --light node -- <ticket>/🧪️touch-select-browser.mjs`. The server and browser close on completion.

The full probe was repeated after the guard was narrowed to recent nearby touches: run `20261228T070104983Z-92176-g2jxon` passed the same trusted retap, final selection, cancellation and two-contact pinch checks.


## Trusted double-tap correction

A real source-backed Chromium run 20261228T065839818Z-61345-n8kheo established that rapidly retapping a selected text block generated a trusted compatibility double-click after the correct invertive selection. The double-click opened the text editor, whose edit path then emitted an unintended replace selection. This was not a focus-selection defect. The browser test recorded trusted touch pointers, the double-click, the editor focus and the extra actor event.

The direct-select touch mode now ignores a double-click when its most recent canvas pointerdown was a nearby touch within one second. A mouse pointerdown changes the recorded origin, so mouse double-click continues opening the editor even while touch multi-select is armed. The pointer stamp resets with canvas scope. This narrowly guards the browser compatibility event without changing ordinary pointer selection. The neutral fixture now states both touch and mouse outcomes.

The mounted text-block regression failed with the extra selection in 20261228T065915643Z-68619-qj87um and passed against the final fixture in 20261228T070154641Z-3807-przx26. The nine-file mounted configuration passed 209/209 in 20261228T070100963Z-91467-snr0d0 before the fixture-only assertion update. A final source-backed Playwright Chromium run 20261228T070104983Z-92176-g2jxon produced exactly additive one, additive three, invertive three; touch cancellation and two-contact pinch did not add selections, and the page reported no errors. This source probe does not qualify the separately built release bundle or physical devices.


## Current touch target styling

The renderer production stylesheet declares `@source "./🧱️elements"`, which contains the toggle component. The maintained Tailwind filesystem scanner discovered its classes, and compilation of the renderer's actual stylesheet emitted the coarse-pointer rule. Overlaying that current compiled CSS on the source-backed fixture showed the earlier 19px measurement came from the older site CSS: the original `pointer-coarse:min-h-11` produced 44px with the default 16px root font. It did not guarantee 44 CSS pixels under customization: at a 12px root it produced 33px (red run `20261228T071108839Z-86127-mpjeig`).

The control now uses coarse-pointer minimum width and height of 44 CSS pixels. The neutral `🧫️touch-target.json`, AJV validation, lodash comparison and real Chromium check passed in `20261228T071325864Z-97715-7af8vv`: at 320×844 both English and German targets were at least 44×44 at 16px and 12px root sizes, were in the viewport, and activated by touch; fine-pointer desktop stayed 36px tall. The compiled current target rules were layered over existing site CSS in the source component fixture; this is not a full production CSS build, physical device, or release verification. Run `SEMIO_LANGUAGE=en repo tools exec --light node -- <ticket>/🧪️touch-target-browser.mjs`.
