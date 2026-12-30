# 👆️ Mobile touch review: dragging, tasks and controls

Read-only review on 2026-12-23. Nothing was run. The sources were changing during the review; the line numbers are those of 21:34.
Paths are relative to `🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react/`. Checked against the four deliverables: (1) drags, (2) tap and keyboard paths, (3) phone layout, (4) controls.

**Code** means the behaviour follows from the source. **Device** means a real iOS Safari or Android Chrome run is needed to confirm it.

## Findings, most serious first

### 1. A tap held longer than 200 ms drops the picked item and places nothing (Code)

`🔨️modules/🤏️drag/🟦️.ts:302-322,386-397`, `🔨️modules/🧩️task/🟦️.tsx:161-168`

Scenario: tap item A, then press item or row B for 250 ms without moving (a slow tap), and lift. B is a carried element, so the hold timer starts a drag. `onStart` clears `picked`. On release `moved` is false, so there is no zone, and `swallowClick()` eats the click. A is no longer selected and was not placed. This hits every sorting row (each is both item and place) and every chip inside a bin. Pressing A itself this long unselects it without an announcement.

Fix direction: on a release with `moved === false`, neither swallow the click nor clear the pick (clear it on the first real movement instead of in `onStart`). Add a touch-decision vector for a still press and release.

### 2. A small finger wobble on a grip swallows the tap (Code, frequency needs Device)

`🔨️modules/🤏️drag/🟦️.ts:333-337,393`

Scenario: tap a grip to select the item and move 5 to 8 px while doing so. Travel is over `DRAG_THRESHOLD_PX` (4), so a drag begins, but `moved` stays false (`PRESS_SLOP_PX` 8). The release swallows the click: no selection, only a flash of the ghost and a vibration.

Fix direction: for a finger, begin only past `PRESS_SLOP_PX`.

### 3. After an abandoned drag, the next tap can be ignored (Code)

`🔨️modules/🤏️drag/🟦️.ts:373-376`

`abandon()` adds a `pointerup` listener with `once` and nothing else removes it. It assumes the dragging pointer ends with `pointerup`. Scenario: rotate the phone during a drag (`resize` calls `abandon`), and the browser then sends `pointercancel` for that finger. The listener survives. The learner's next tap, however much later, has its click swallowed. The same happens with a second finger followed by a cancelled first finger.

Fix direction: remove the listener on the dragging pointer's `pointercancel` and on the next `pointerdown`.

### 4. Aiming at the dock scrolls the page at full speed (Code, effect needs Device)

`🔨️modules/🤏️drag/🟦️.ts:145-146,269-279`

`visibleBand` ends at the dock's top edge, so a finger on the dock is past the bottom of the band and `edgeSpeed` returns its maximum. Scenario: drag a chip down to a dock target in classification. While the finger rests on the target, the page scrolls at 0.9 px/ms. The task slides away behind the dock, and once the classification block ends, the sticky dock itself moves up from under the finger, so the release can hit another category.

Fix direction: no downward autoscroll while the pointer is over the dock.

### 5. At 320 px the sticky bars and the dock leave little or no task visible (CSS structure; heights need Device)

`🎨️styles/🧩️task-layouts/🎨️.css` (`.course-run-top`, `.course-task-nav > * { flex: 1 1 10rem }`); `🔨️modules/🧩️task/🟦️.tsx:211-247`; `🔨️modules/🤏️drag/🟦️.ts:136-148,238-239,269-279`

Scenario: classification with four categories on 320 x 568. Three 10rem actions wrap onto separate rows (about 150 px, sticky). Run head and step strip add about 150 px, the two bars about 110 px, and the dock with five places in two columns about 190 px. Together that is more than the screen. `visibleBand` then has `top >= bottom`: every real bin is clipped to nothing and `edgeSpeed` returns 0, so only the dock takes a drop and the drag cannot scroll. This misses deliverable 3 (item and targets visible together).

Fix direction: on phones keep the actions in one compact row, let the run head scroll away while an item is carried, and cap the height of the dock.

### 6. Edge scrolling may shift the whole app shell (Device)

`🔨️modules/🤏️drag/🟦️.ts:62-69,289-290`; `🎨️styles/⚖️footer-and-forced-colors/🎨️.css:125-126`

`dragScrollports` always includes `.course-app`, which is `overflow-hidden`. `scrollTo` still scrolls such an element. With the bars hidden, the footer is translated by `translateY(100%)`, which can add scrollable overflow. Scenario: the inner scroller is at its end, the finger is still at the bottom edge: the app root scrolls, the content jumps up, and the learner cannot scroll it back. Check `scrollHeight > clientHeight` on `.course-app` with `data-bars="hidden"`.

Fix direction: list only ancestors with `overflow-y: auto | scroll`, plus the document.

### 7. A locked grip still blocks page scrolling (Code)

`🎨️styles/🧩️task-layouts/🎨️.css:680-694`

`🤏️drag-and-spider` limits `touch-action: none` to `:not([data-locked])`, but this second rule sets it on every grip and `[data-locked]` does not reset it. Scenario: the time is up on an expert task. A swipe that starts on the grip column, which runs the full height of each row, does not scroll.

Fix direction: remove `touch-action` and `user-select` from this rule; the drag sheet already owns them.

### 8. Lower dock row may be out of reach in short landscape (Code geometry, Device)

`🔨️modules/🤏️drag/🟦️.ts:222-226`; `🔨️modules/🧩️task/🟦️.tsx:211-247`

A finger drag aims with the centre of the lifted copy, about 20 px plus half its height above the finger (roughly 70 px for a chip). In short landscape the task actions are not sticky, so the dock lift is 0; with the bars hidden the dock sits at the screen edge. To aim at its bottom row the finger would have to leave the screen, so the row above wins. Dragging is the only path affected; tapping works.

Fix direction: aim with the finger itself while it is over the dock.

### 9. Panning a mockup inside an item competes with carrying it (Device)

`🔨️modules/🧩️task/🟦️.tsx:155-171`; `🔨️modules/🖥️mockup/🟦️.tsx:107`

The workbook or node-graph scroller lies inside the carried element and is not in `OWN_GESTURE`. Scenario: rest a finger on the sheet for over 200 ms and then pan: the item is picked up and the sheet does not move. A tap on the sheet selects the item, or places an already selected one.

Fix direction: let presses and taps inside `.course-mockup-scroll` belong to the mockup.

## Smaller points (Code)

- `🧩️task/🟦️.tsx:227-245`: tapping the dock title or a gap between dock places bubbles to the surface handler and clears the pick.
- `🧩️task/🟦️.tsx:395`: `inputMode="decimal"` offers no letters, so the typed form the hint shows (`2 kW`) is not possible on a phone; the unit dropdown is the only way. The iOS decimal pad has no Enter either, so sorting reorders only on leaving the field.
- `▶️run/🟦️.tsx:403-410,451-485`: previous and next do not scroll the active step chip into view in the horizontal step strip.
- `🪟️chrome/🎚️controls/🟦️.tsx:207-230,274-280`: while a dialog is open, every scroll event, including scrolling the dialog body, walks all elements of the app to restore offsets. This can stutter on a phone.

- Deliverable 4: task controls are flush cells that share a hairline, so 44 px targets have no distance between them (sorting up and down are stacked). Decide whether that is intended.

## Checked and sound in code

- A non-passive `touchmove` listener is registered on `window` when the task mounts and on the item at `pointerdown`, before `touchstart`. `preventDefault` starts only after the hold. This is the usual WebKit-safe pattern (the iOS timing still needs a device).
- `pointercancel`, a second finger, `visibilitychange`, lock and unmount all remove the ghost and the marks, and none of them places the item.
- Buttons, selects, inputs, links and summaries keep their own gesture; a grip is exempt on purpose.
- Callout and text selection are off on coarse pointers and `contextmenu`/`selectstart` are refused during a finger drag.
- Sorting, matching and classification each have a tap path and a button or select path, with English and German strings.
- The grip is 48 px under a coarse pointer, and task inputs and selects are at least 16 px.
- The spider diagram adds no pointer or touch handlers.

Not reviewed in depth: `📏️quantity` parsing (no pointer behaviour), `⛰️challenge` and `🎬️clips` (only native radios, links and buttons seen).
