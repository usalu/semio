# UI report: architecture course (mobile, tablet, desktop)

Method: headless Playwright (`ui/lib.mjs` audit: overflow, clipped/truncated text, touch targets, contrast, labels, fixed-band overlap; `ui/screens.mjs` hash sweep, `ui/flow.mjs` full quiz flow, `ui/run-modes.sh` dark/forced-colours/reduced-motion/English/200% zoom). The proctor does not compile in the shared tree (Rust E0521, other agents' edits), so everything ran in offline mode; the console 500/WebSocket errors are exactly that.

## Fixed defects

| Screen | Viewport | Issue | Cause | Fix | File |
|---|---|---|---|---|---|
| Introduction steps 2-6 | phones | Box blurred, dimmed, unclickable; a click ended the tour | The introduction's own box was tagged `data-introduction-veiled` | `veilBeside` skips `data-slot^=introduction` | `🖱️ui/🎯️targets/⚛️react/📐️introduction-geometry/🟦️.ts` |
| Every card chip (Anmelden, Starten, Quiz abgeben, Weiter) | phones, 768, 820 | 31 px high | Inline `minHeight` beat touch rules; phones had none | Inline style removed; coarse-pointer rule for all controls | `🖱️ui/🧱️elements/🃏️OverviewCard/🟦️.tsx`, `🏠️chrome-and-home/🎨️.css` |
| All screens | 1024x768 touch tablet | Desktop-sized 24 px controls | Device class by width only | `useMeasuredDevice` (coarse pointer = tablet) | `🪟️chrome/🟦️.tsx`, `📚️app/🟦️.tsx`, `🎛️preferences/🟦️.tsx` |
| Navbar "Einfuehrung" | phones | 25x44 icon button | No min inline size | Coarse rule `min-inline-size` | `🏠️chrome-and-home/🎨️.css` |
| Navbar connection banner | 768-1000 | Ellipsis, text unreachable | No title | `title` with full sentence | `📚️app/🟦️.tsx` |
| Intro labels, window caps | all | 9.6 px text | `text-tiny` token | Course override to 12 px | `🔤️text-and-glyphs/🎨️.css` |
| Intro "Weiter Enter" | touch | Keyboard hint on touch | Hotkey badge | Hidden on hover:none + coarse | `🏠️chrome-and-home/🎨️.css` |
| Leaderboard category filter | phones | Chips capped at 192 px, uneven right edge | `max-w` of mode-dock chip | `max-w-none` on Segments | `🪟️chrome/🟦️.tsx` |
| Radar "Werte als Tabelle" | all | No disclosure affordance | `display:flex` removes marker | CSS chevron | `🏠️chrome-and-home/🎨️.css` |
| Whole page | 2560x1440 | Tiny text on huge canvas | Fixed root size | Root font grows with window from 2048 px (`max(100%, 0.78125vw)`) | `🔤️text-and-glyphs/🎨️.css` |
| Classification bins with radar | >=1024 | Radar hugging the left, empty area right | Left-aligned figure with max width | `margin-inline:auto` | `🤏️drag-and-spider/🎨️.css` |
| Estimate unit select | phones | "kWh/[m²·a]" wrapped over three lines, 16 rem column | Select wrapped, narrow guess column | `white-space:nowrap`, column 20 rem | `🧩️task-layouts/🎨️.css` |
| Card links (PDF herunterladen) | all touch | 134x31 download link | Inline `minHeight` on `CardLink` | Inline style removed | `🪟️chrome/🟦️.tsx` |
| Top/bottom pager hint bands | phones | Bands grew 28 to 44 px and covered the card's title chip | My coarse-pointer `min-block-size` hit `[data-layered-neighbour]` | Excluded the hints from the block rule | `🏠️chrome-and-home/🎨️.css` |
| Results crowd-plot cell labels | phones | 10 px "100 %" labels | `0.625rem` | `0.6875rem` | `📊️plots-and-crowd/🎨️.css` |

## Tests

- New `🧪️tests/👆️touch-and-large-screens/🟦️.tsx` (8 tests: touch min sizes, hotkey hiding, root scaling, text-tiny, chevron, radar centring, no inline chip height, Segments `max-w-none`), registered in the vitest config.
- `📱️device-choice` extended (touch screen wider than tablet band = tablet).
- Introduction veil test added in the `🖱️ui` package (`uiintroduction-veil-and-elevation`); not run: the UI package needs an explicit vitest policy.
- Ran: touch-and-large-screens, device-choice, stylesheet-tree, adaptive-layout: 32/32 pass.

## Accepted (by design)

28 px phone swipe-hint bands (full edge length, WCAG 2.5.8), whole-card links, off-screen pager neighbours, intro box docked to edge on phones, results chart marker `●` 3.22:1 (non-text, 3:1), unlocked/locked grids with an empty cell, text-overlap reports under sticky bands/tables (audit false positives).

## Second pass (live proctor, native binary)

- Light/German sweep at all 11 viewports x 10 screens (overview, topics, energy, ai, assignments, clips, leaderboard, badges, preferences, learner, physics) against the live proctor: no issues besides the accepted ones (and the two defects fixed above). Dark, forced colours, reduced motion, English and 200% zoom at 390x844, 820x1180, 1440x900: clean. 200% zoom at 390 means a 195 px CSS viewport (below the 320 px reflow requirement of WCAG 1.4.10): pager hints leave a tiny card there, accepted; 820 and 1440 at 200% clean.
- Signed-in flows (physics medium, heating easy/expert, ventilation medium, ai has no quizzes yet) at 390, 1280 and partly 820: runs submitted to the proctor, results, presence footer ("Online: 1", own pseudonym), leaderboard seeded with 5 learners (phone table scrolls horizontally, sortable headers), badges, banner "Kursserver nicht erreichbar" after stopping the proctor mid-session (phone: warning glyph with full title).
- Screenshot-verified: unit selects on one line at 390, radar centred in bins at 1280.
- 🖱️ui package test file `owned-locale-detector-retirement` (incl. the new veil test): 569 pass, 8 fail in unrelated tests (icon hover keyframes, panel stack, tree sliders, ghost provider, chip-cap `relative`), none concerns the introduction.
- Typecheck of the course React target: one error, `🔋️power/🟦️.ts(83,33)` TS2367 (comparison `"normal"` vs `"low"`), another agent's module; none in files I touched.

## Open / not covered

- The `ai` topic has no quizzes yet (empty/locked card only).
- Empty box above the footer under the leaderboard footnote on phones in forced colours (cosmetic, not investigated).
