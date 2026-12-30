# Mobile shell review (read-only, 2026-12-23)

Paths are under `🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react` unless noted. Files were still changing; re-check line numbers. No server, browser or test was run.

"Code" = follows from the source. "Browser" = needs confirming in a browser.

## 1. Page and dialog edge fades never appear (code)

- `Scrollable` scrolls on its **root** (`data-slot="scroll-area"`, `overflow-y-auto`); `viewportClassName` lands on an inner div with no overflow (`🧰️framework/🔨️modules/🖱️ui/🧱️elements/📜️Scrollable/🟦️.tsx:33-45`).
- `course-page-scroll` is only ever a `viewportClassName` (`🔨️modules/📚️app/🟦️.tsx:226`, `🔨️modules/🪟️chrome/🧱️cards/🟦️.tsx:214`). The dialog selector also names the viewport (`🔨️modules/🪟️chrome/📏️scrollport/🟦️.ts:249`, `🎚️controls/🟦️.tsx:354`).
- So `bindScrollEdges` measures elements whose `scrollHeight == clientHeight`: always `none`, no mask. Deliverable 3 fails on every page screen and dialog. The forced-colours lines never show either.
- Scenario: open any quiz page on a phone and scroll. No edge fades.
- The test passes because it builds a bare `div.course-page-scroll` (`🧪️tests/🫥️shell-bars/🟦️.tsx:161-175`). Test against a rendered `Scrollable`.
- Fix direction: bind the scroll-area root (`[data-slot="scroll-area"]:has(> .course-page-scroll)`), and move the CSS selectors with it. Fix finding 2 at the same time.

## 2. Once finding 1 is fixed, the fade will dim sticky headings and buttons (code; look: browser)

- The mask covers the whole scroller, descendants included, and fades from `--course-clear-*` inwards over 1.5rem (`🎨️styles/⚖️footer-and-forced-colors/🎨️.css:176`).
- Sticky elements sit exactly at `--course-clear-*`: the run heading (`🧩️task-layouts:25`), task navigation (`:205`), table headings (`🗃️record-tables:500`), `quiz-actions` (`:580`), the drag dock (`🤏️drag-and-spider:114`).
- Scenario: scroll a long task. The top 24px of the pinned heading and the bottom 24px of the pinned buttons are see-through.
- Fix direction: fade with overlay strips below the sticky layer, or inset the fade past the pinned elements.
- The same transparent region starts at `--course-clear-*`, which changes at once while the bars take 200ms to move. On show, content may vanish before the bar arrives (browser).

## 3. A band note that appears while the bars are hidden does not bring them back (code)

- `held()` sees the note (`🔨️modules/📚️app/🫥️bars/🟦️.ts:69`), but runs only on scroll, focus and bar-attribute changes. `reveal()` follows only `screenShown` and `connectionAlert` (`🔨️modules/📚️app/🟦️.tsx:519`).
- Scenario: scroll down, then a session notice, "outdated" or "language unavailable" note arrives. `main` gets `padding-top: band-top`, leaving an empty strip under the hidden header until the next scroll.
- Fix direction: also observe `main`'s child list, or add these states to the effect's dependencies.

## 4. The home screen's problem note and "starting" status sit under the header (code; may predate this change)

- `main` starts at the top of the client, beneath the header. Only a **direct** child `.course-alert` gets the clearance (`⚖️footer-and-forced-colors`, rules with `:has(> .course-alert)`).
- Home renders its note and `.course-home-status` inside `div.contents > .course-home` (`🔨️modules/🏠️home/🟦️.tsx:423-430`).
- Scenario: starting a quiz is slow or fails. The progress bar, its Cancel button or the problem text is behind the opaque header. It also does not hold the bars.

## 5. Following another learner does not show the bars on their screen changes (code)

- `screenShown` uses the own `state.step` (`🔨️modules/📚️app/🟦️.tsx:517`), not `observedKey`.
- Scenario: bars hidden, the followed learner opens another screen; the new screen appears without bars.

## 6. Screen-reader and first-Tab focus can land in a hidden bar (browser)

- A bar is held by focus only after a `keydown` inside `.course-app` (`🫥️bars/🟦️.ts`, `held`, `key`). VoiceOver/TalkBack swipes send none, and a Shift+Tab from browser chrome into the footer sends it outside the app.
- Scenario: bars hidden, VoiceOver moves to a header button; it stays off screen.
- Fix direction: reveal on any `focusin` inside a bar unless it came from a pointer press.

## 7. Imprint and privacy-policy links are missing between 600 and 767px (code)

- The footer hides both links below 768px (`🎨️styles/🔝️bars-and-status:178-181`, `data-from="tablet"`), but the "More" menu that replaces them exists only below 600px (`🔨️modules/📚️app/🟦️.tsx`, `narrow`).
- Scenario: at 700px wide (large phone sideways, small window) neither footer nor menu shows them. They are reachable only inside the privacy dialog.
- Fix direction: use one breakpoint for both.

## 8. Smaller points

- Painted border lines of the bars: the shared-border overlay re-measures on `transitionrun`/`transitionend`. With reduced motion the duration is `0ms` (`🪙️tokens:194`), no transition event fires and `data-bars` is not an attribute it watches. Lines may stay where the bar was (browser).
- `watchScrollEdges` rescans on every child change under the whole app (`📏️scrollport/🟦️.ts:265`), pet layer included. `relevantMutation` in the same file already filters that (code; cost: browser).
- Any programmatic scroll within 350ms of a `touchmove` or scroll key counts as the learner's, and keeps extending that window (`🫥️bars/🟦️.ts`, `scrolled`) (code).
- The privacy dialog's links changed from a cell row to an underlined list at **every** width, desktop included (`🔨️modules/⚖️legal/🔏️notice/🟦️.tsx:41-55`); the brief asked for desktop unchanged (code).
- A scroller faded on both axes keeps only the horizontal mask: the later `mask-image` rule wins (`⚖️…/🎨️.css:176,180`) (code).

## Checked, no defect found

Listeners and observers of `bindBars` and `watchScrollEdges` are removed on unmount; hiding uses transforms only; the hide/show rules and the scroll thumb's clearance read correctly; the bar and fade rules are inside the phone media query; phone pages reserve no layout strip for pets (the later phone margin rule wins); the keyboard-inset listeners are removed on unmount; assignments keep the tablet and desktop primary action.

## Not covered

Needs a browser: 44px targets, sideways overflow at 320px, German label wrapping, short landscape, dark mode, and whether the even-column measuring of preference choices reads label widths correctly.

# Second pass (files re-read; findings 1–5 and 7 above have since been changed in the code, not re-verified by running)

## A. The client crashes on render (code) — most serious
- `🔨️modules/📚️app/🟦️.tsx:519` lists `observedKey` in the effect's dependencies; `const observedKey` is declared at line 522.
- Scenario: any render of `Client` throws `ReferenceError: Cannot access 'observedKey' before initialization`.
- Fix: move the effect below line 522.

## B. Long labels in preference choices can overflow (code; extent: browser)
- `useEvenColumns` sizes columns from the label width plus item padding only (`🔨️modules/🎛️preferences/🍱️columns/🟦️.ts:20-23`). Each item also holds an icon (and gap) beside the `whitespace-nowrap` label (`ToggleGroup/🟦️.tsx:248-253`).
- Scenario: German labels at 320px that fit without the icon but not with it get too many `minmax(0,1fr)` columns and run into the neighbour.
- `🧪️tests/📱️phone-pages` only tests the pure `evenColumns` arithmetic, not the measuring.

## C. Sticky cards and pool sit under the top fade strip (code; look: browser)
- The page strips are `z-index: 1`. `.course-pool` (`🧩️task-layouts:330`) and `.course-cards` (`:634`) are sticky without a `z-index`, 8px below `--course-clear-top` when `--course-run-top-h` is 0 (short landscape).
- Scenario: in short landscape the strip is painted over the top of the pinned cards or pool. Other sticky elements (z 2 to 5) are fine.

## D. Short layout matches a tablet with the keyboard open (browser)
- `(pointer: coarse) and (max-height: 499px)` also matches a landscape tablet once `interactive-widget=resizes-content` shrinks it for the keyboard.
- Scenario: typing a name switches the whole client to the phone layout and back.

## E. Small
- The end of a page still keeps the pets' height free on phones: `--course-rest-bottom` adds `--course-pets-lane` (`⚖️footer-and-forced-colors`, phone block).
- `overscroll-contain` is set on `viewportClassName` (`📚️app:226`, `🧱️cards:214`, `🎚️controls:354`), which does not scroll, so it has no effect: scrolling past the end can chain to the browser's pull-to-refresh (browser).

## Same trap elsewhere
- `scroll-padding-block` on the viewport (keyboard focus could land under a bar) is now moved to the scroller. `overscroll-contain` above is what remains.
- Drag, follow mode and the dialog's focus hold pick scrollers by computed overflow or scroll range: correct. `data-course-scroll-fade` is a root prop: correct.
- `🧪️tests/📐️adaptive-layout:510-535` gives `tabindex` and the 1700px height to a bare `scroll-area-viewport`. In the real `Scrollable` the root is focusable and scrolls, so the test exercises a branch (`scrolls()`, viewport slot) the component never takes. The class-based edge test in `shell-bars` had the same gap.

## Touch targets, landscape, pages
- Coarse pointers get 44–48px from global rules; no undersized control found by reading. Real sizes, radios in the identity step and German wrapping in the bars need a browser.
- Short landscape: run heading and task navigation stop sticking (`🧩️task-layouts:270`), which is consistent. Introduction, identity, assignments and legal showed no further defect in code.
