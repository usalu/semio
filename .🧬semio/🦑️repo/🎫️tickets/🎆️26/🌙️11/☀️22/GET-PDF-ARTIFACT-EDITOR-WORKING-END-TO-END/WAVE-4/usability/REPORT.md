# Usability, round 2 (2026-12-25)

Site under test: `🗑️generated/site-usability` (built from the live tree with `new-site.sh`, served on 6297). Sweep: `WAVE-4/usability/round2.ts`, run through `run-one.sh`. Pictures: `🗑️generated/usability/round2/`.

## Per point

| # | Point | State | Evidence |
|---|---|---|---|
| 1 | Phone: file name over the logo | Fixed. The name shortens in the middle, a tap shows it whole, screen readers get it whole. | `phone-1-opened` |
| 2 | Phone: stored-documents band | Fixed from outside `💽️browser-documents`: one 27 px line that opens on tap; alerts (conflict, locked, skipped) stay unfolded. No patch for Note's file needed. | `phone-1-opened` |
| 3 | Phone: Panel opens empty | Fixed: shows the last used tab, else the first. | `phone-7-panel` |
| 4 | Tablet: tab names cut | Fixed: on touch screens a tab is as wide as its name, the row scrolls. | `tablet-1-opened` |
| 5 | Desktop: property labels cut | A label shows whole on hover or keyboard focus of its row; screen readers already read the whole text. | `small-1-hover` |
| 6 | Reading | Fixed: opens at the top of the page (before, the first lines were above the view), a page wider than the screen is fitted, a double tap fits the width again. Text is sharp. Wheel reaches the next pages. **One-finger swipe does not scroll until the next engine build** (see below). Two fingers do scroll. | `phone-1-opened`, `phone-6-double-tap`, `small-2-scrolled` |
| 7 | Freehand on the phone | Smooth with 90 samples at 60 per second; the angular stroke came from a 12-point test gesture. | `phone-9-drawn` |
| 8 | Drop, keyboard, contrast, motion | Drop opens at phone, tablet, 1100 and 1440. Forced colours readable, nothing keeps moving with reduced motion. Keyboard: see below. | `contrast-2-opened`, `keyboard-1-open-focused` |
| 9 | Typecheck | **Not run.** Waiting for the go-ahead after Note's build. | |

## In the patch for wave 4

`view-controls-grouping.patch` (regenerate with `make-patch.py`): groups the tools, gives the object panel more width, and sets `touchDragPans` whenever no tool is armed, so one finger scrolls the document. Parses, applies to the live tree, not compiled. The swipe check in `round2.ts` passed before the patch only because a selection outline changed the picture: compare the page position by eye on the new engine.

## Behaviour changes outside the PDF app

- Every paged canvas now starts a page at its top and fits too-wide content once; an app opts out with `viewReport.reading: false`. Two mounted tests in `📐️Canvas2dHost/🧪️tests/📜️page-window` opt out.
- Touch screens: window tabs are no longer capped at 12rem.
- Mobile panel: never opens without a tab.

## Open

- A double tap near the top of page 1 keeps the tapped line in place and can leave a blank strip above the page.
- The tool wall (grouping patch) and object labels at 1024.
- The "Documents on this device" date in the unfolded list on a phone has not been looked at.
- Forced colours was looked at on one desktop picture only; no screen reader was run.

## Tests

`vitest`: pinned chrome, phone primary window, reading camera, page window, touch, text edit, input contract (83 in the canvas set, all passing).
