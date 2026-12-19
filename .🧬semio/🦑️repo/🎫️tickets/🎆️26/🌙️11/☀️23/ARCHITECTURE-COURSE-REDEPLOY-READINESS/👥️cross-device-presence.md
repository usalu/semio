# Cross-device presence: phone, tablet and desktop

Report: "On the phone I see the others but can't follow them and I don't see the cursors; cursors and touch should be synchronised across phone, tablet and desktop."

## Cause

Two causes in the client (device-dependent), one in the older proctor (not device-dependent), none in the relay's handling of phones.

1. **No follow control on a phone (client).** `PresenceFooter` hid the learner list with `max-md:hidden` below 768 px (design note R9 in `👁️visual-review.md`) and showed only the count and a "you" cell. The follow buttons (`[data-follow-user]`) live only in that list, so a phone could count the others (count, learner card, card badges) but never follow one. Desktop and tablet always had the buttons.
2. **Cursors that cannot be seen (client).**
   - `placePeers` hid every mark whose anchor was not on screen. On a phone the home is a list of tiles that scrolls, so a desktop cursor on a card below or above the fold was clipped by the fixed layer, and a cursor on an anchor not laid out (tile not mounted yet, `useMountedTiles` slices the tiles of a phone) was hidden outright.
   - `usePresencePointer` cleared the pointer on every `pointerleave` of the root. A touch pointer fires `pointerleave` right after `pointerup`/`pointercancel`, so a phone's cursor existed only while the finger pressed; it also stopped once the browser took over for a pan (`pointercancel`, no more `pointermove`). Desktop and tablet therefore almost never saw a phone cursor, and a tap vanished at once.
3. **Older proctor (relay, not phone-specific).** The proctor admits a roster state only if `presence_issues` passes. In the last commit (`HEAD`) the contract check of the view (`contract_matches`, string arm) answered `false` for every `pattern` other than the slug (`^[a-z0-9]+(?:-[a-z0-9]+)*$`), the id (`^[0-9a-f]{32}$`), the tag (`^[0-9a-f]{8}$`) and the handle. The `PresencePresentation` reaches two more patterns:
   - `^[A-Z]{1,2}$` (`ExcelMockup.columns[]`)
   - `^\{[0-9]+(?:;[0-9]+)*\}$` (`MockupBranch.path`, the grasshopper tree path)

   A learner whose run shows an excel or grasshopper mockup publishes a view with such a value, and the older proctor refuses the **whole state** (`value-invalid /view`). A refused frame is dropped with a `refused` frame; the socket stays open and the room keeps the learner's previous state. Peers then see that learner at a stale place with a stale (or no) view, so the follow button is disabled (`disabled={learner.view === undefined}`) or follows something stale. The current source adds `pattern_holds` with both patterns checked by hand and accepts those views. The same applies to phones, tablets and desktops alike: the older proctor does not treat device types differently, no message is refused because of the device.

   Other difference between `HEAD` and the working tree in the presence contract: `PresencePreferences.petsMischief` is in `HEAD`'s schema and gone from the working tree (someone's open work, not mine). A `petsMischief` sent to a proctor built from the working tree would be refused (`additionalProperties: false`); the older proctor accepts what `HEAD` knows. If the release build still sends it, redeploying only the proctor would turn this around.

   Whether the production proctor image is `HEAD` or older cannot be seen from here; compare its `presence_issues` with the two patterns above. Anything older than the pattern check refuses a view with more than these.

Roster views carry no device-specific field that a relay refuses: `layout.grid` is `desktop|tablet` and `layout.mode` is always `strip` (a phone reports `desktop`/`strip`), `preferences.device` is `desktop|tablet` or absent (a phone publishes none, which the schema allows), `swipe` and `pressed` are plain. The Rust tests prove a phone, a tablet and a desktop view are admitted.

### What was checked and found fine
- Follow on a phone of a desktop peer renders usably: `followedPreferences` adopts `device` only as `desktop|tablet`; `elementsSurfaceDeviceForLayout` keeps a measured `mobile` device `mobile` whatever the peer chose, so the observed screen uses the phone's own responsive layout, not a scaled desktop. The reverse (desktop follows a phone) renders the desktop's own layout with the phone's normalised scroll and camera. Both are layout-responsive observations, not scaled copies.
- There is no swipe mode any more: `homeLayout` always returns `mode: "strip"`; the tiles are one grid at every width (a list on a phone). The "other swipe page" case of the brief is the tile scrolled out of view, handled with the edge pin below.

## Fix

Client only (`🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react/`):
- `🔨️modules/👥️presence/🟦️.tsx`
  - `PresenceFooter`: the roster list with follow buttons shows at every width (own entry in the list, the phone-only "you" cell is gone).
  - `usePresencePointer`: a touch pointer's `pointerleave` no longer clears the cursor; its last position stays. After `pointercancel` of a touch (the browser's pan) a passive `touchmove` listener keeps sharing the finger's position over the anchor it started on (clamped to its box), so a scroll or drag still moves the shared cursor. Mouse and pen leave, window blur and a hidden tab still clear it.
  - `placePeers`: a cursor beyond the area between navbar and footer is pinned to the edge it lies beyond (`data-edge="top|bottom|left|right"`) with its name label inside; a cursor whose anchor this device does not lay out is lined up along the bottom (`data-edge="away"`). Focus frames of such anchors still hide.
- `🎨️styles/👥️peer-marks/🎨️.css`: an edge mark shows no arrow, only its name with a direction glyph.

Fixture and tests:
- `🧪️tests/🧫️fixtures/📲️cross-device-presence/🔣️.json`: roster states of a phone, a tablet and a desktop, touch event sequences with the expected shared cursor, and edge-pin vectors.
- `🧪️tests/📲️cross-device-presence/🟦️.tsx` (React, `lodash/clamp` as oracle of the pinned positions); registered in `🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`.
- `🔨️modules/👥️presence/🧪️tests/🔬️unit/🦀️.rs`: `every_device_publishes_a_view_the_proctor_admits` (same fixture) and `the_older_proctor_refused_exactly_the_excel_column_and_grasshopper_path_views` (reachable patterns minus the four the older proctor checked are exactly the two above; the excel and grasshopper vectors of `🧫️fixtures/👥️presentation` are admitted now).
- `🎓️teaching/🏛️architecture/📚️course/🧪️tests/📲️cross-device-presence/🟦️.ts` (Playwright, phone with `isMobile`/`hasTouch` beside a desktop and a touch tablet; registered in the `presence` project of `🎭️e2e/🎚️config/🟦️.ts`, README row added). `🎭️e2e/🚶️learner/🟦️.ts`: `device(locale, language, window?)` opens a device in another window.
- `🪟️presence-screens/🔶️places-observed-card-cursors`: an inactive grid now pins the cursor (`data-edge="away"`) instead of hiding it; the focus frame still hides.

## Results

| Check | Result |
| --- | --- |
| course React tests: `cross-device`, `pointer-and-focus`, `presence-screens` | 3 files, 49 tests passed |
| `follow`, `presence-roster`, `presence-room`, `presence-places`, `touch-and-large`, `lazy-presence`, `stylesheet` | 6 files, 88 tests passed |
| `journey-and-tabs` | 14 passed |
| site node tests `presence`, `deploy` | 54 passed |
| tsc of the React target and of the site package (includes the e2e spec) | clean |
| Rust `semio-framework-course-presence` (native toolchain) | 15 passed, including the two new tests |

## Phone roster redesign (second round)

Below 768 px the footer roster is one cell (people icon, count, coloured marks of those online, at least 44 px high). It opens a popover of full-width cells in the "⋯" menu's idiom (shared hairlines, no gaps, `course-popover`): a stop-following cell on top while following, then one cell per learner with mark, name, place and "(away)", `aria-pressed` while followed, disabled without a view; the list scrolls in `Scrollable` within 60 dvh. Following closes the popover; Escape closes it and focus returns to the cell. Tablet and desktop keep the inline roster. Existing i18n keys only (no new strings). `📚️app/🟦️.tsx` treats `[data-presence-menu]` like the footer, so a pointer in the portaled popover does not end following. The pinned edge name now stays above the pets lane (`--course-pets-lane`) as well as above the footer.

## Results of the second round

- e2e `📲️cross-device-presence` against 6061, one browser: passed (phone, tablet and desktop contexts; the spec counts only its own three learners).
- React: cross-device (17: phone observer uses the popover, tablet and desktop the inline list, Escape focus return, pets-lane vector), pointer-and-focus, presence chunks, follow, touch, lazy-presence, stylesheet: 138 passed; journey-and-tabs 14 passed. tsc of the React target clean. Rust presence tests (15) rerun on the changed fixture: passed.
- Screenshots at 390x844 in `🗑️generated/cross-device/`: `phone-footer-closed.png`, `phone-roster-popover.png`, `phone-desktop-cursor-pinned.png`.

## Third round: popover geometry

The popover spans the screen: `left:0; right:0`, width 100 dvw, no collision padding, no side or bottom border of its own, and its bottom is the footer's top edge (measured from the trigger), so the footer's hairline is the one shared line. The cells (`.course-popover-person`) keep the 48 px touch height and the cell padding. The footer's own stop-following cell is hidden on phones; the popover's is the only one. The pets lane stays under the popover; with the popover closed the pinned name sits above the lane (screenshot).

Idiom seam check on the opened popover (the audit and judge of `🧬️idiom`, probe run once, not kept), 375 and 390, light and dark: float, double, radius, shadow, gap, inset, frame, overlay and target all empty for the popover. At 390 the audit reports one float on the page behind (`course-page-chip` 1.3 px inside `course-card-title-chip`), which is not part of this change.

## Not done

- Production proctor untouched; which release it runs is unknown (the older-proctor finding comes from the source diff and the Rust tests).
- Tablet and desktop were not re-screenshotted.
