# 👁️ Visual Review of the Redesign (Coordinator, 2026-12-18)

Checked on the live dev page (6061, proctor 8791) after WP-A..E, before integration finished.

## Verdict

A large step forward: prominent page titles, content-sized tiles with real previews, accent reserved for the primary action and a slim selection indicator, grouped settings with real switches, a clean challenge chooser. Not yet "perfectly handcrafted": the defects below are visible at a glance.

## Defects

| # | Screen | Viewport | Defect | Expected |
|---|---|---|---|---|
| 1 | Top bar | 375, 390 (overview) | the brand logo is clipped at the right edge after "DE" | every bar item inside the viewport; brand placement per spec 5.2 on phones |
| 2 | Top bar | 1440 | the brand logo touches "Einführung" (no gap); title not optically centred between the nav group and the status group | a defined gap token between groups; the brand block centred in the free space or left-aligned with its own gutter, consistently at every width |
| 3 | Footer | phones (375, 390) | two icon-only round buttons both showing a check (saved status? pets?) and a lock: unlabeled and unintuitive | each footer control says what it is (icon + short label, or an accessible pill like "Gespeichert" / "Tierchen"); no two controls with the same glyph meaning different things |
| 4 | Settings | 1920 | the two-column block (≈ 58 rem) is anchored left with a ≈ 155 px gutter and leaves the right third empty; the title block is not aligned to a centred content column | page column centred (same column as title), consistent with the overview's container at every width |
| 5 | Settings | 375 | "Farbschema" folds into icon-over-label cells while "Sprache"/"Textgröße" stay inline: mixed control shapes in one card; cell heights uneven | one consistent fold rule per card; equal cell heights |
| 6 | Quiz page | 390 | the sticky "Starten (Mittel)" button floats over the challenge cards with no backing bar; card text shows through behind it | a sticky action bar with surface background, top hairline and safe-area padding, content padded so nothing hides behind it |
| 7 | Overview, quiz page | 1440 | the pets stand on the footer line over tile content ("Fingerübung Large-…", "Weiter: Lüften") | content reserves the pets' lane (bottom padding equal to the pet strip) or pets stand on the footer line outside content |
| 8 | Welcome step | 1440 | the course logo floats alone between the title and the paragraph | logo in the title row (left of the title) or removed |
| 9 | Introduction | 375 | (WP-E note) the quizzes tile is taller than the room above the sheet; only its heading and first row stay visible | the sheet collapses to a compact height for tall targets, or the step targets the tile header |
| 10 | All | 430, 1024×1366, 1920, 2560, dark | not yet swept by WP-B/D | a full sweep and fixes |

# Second review: after the semio idiom rework (coordinator)

The verdict is that the idiom is now right: title-chip frames, cells on one shared hairline, square corners, compact density. Most of the earlier defects (1–8) are gone. The craft is not finished yet. All of the following were seen on the live page.

| # | Screen | Viewport | Defect | Expected |
|---|---|---|---|---|
| R1 | Overview profile tile | 1440, 390 | lime-green avatar block (the only saturated block on the page, about 100×55 px); the name wraps as "Anonym / #8c0f8 / 642", breaking the code; "Online" in tiny type; the body lines touch the left border (0 px padding) | avatar a square in ramp grey or the person's hue at a small size (≤ 40 px) inside the title row; the name on one line (ellipsis, code never broken); every cell's text on the standard cell padding (`--course-pad`) |
| R2 | All | all | cell padding is inconsistent: 0 px (stats row "Aufgaben: 3", profile lines, page description at 1440) next to 8 and 16 px | one cell-padding token for every text cell; nothing touches a hairline |
| R3 | Overview, quiz page | 1440 | grid rows stretch to fill the viewport, leaving large empty bands (Lernclips, Rangliste, the full-width "Einstellungen" row with one line, and the lower half of the quiz page under "Was alle geantwortet haben") | content-height rows (compact); the settings tile sits in the grid as a normal tile, not alone on a full row; the remaining height is page background, or the last row closes the frame |
| R4 | Overview | 1440 | a peer's cursor label ("Anonym #c40db25c") renders as a full-width black band inside the Quizze tile | the peer cursor is a small label next to the pointer and never a band; it never changes layout |
| R5 | Overview | 1440 | the leaderboard names use a larger type than every other body text | the type scale per spec: body size for names, tabular numbers |
| R6 | Quiz page | 1440 | the primary action "Starten (Mittel)" is a tiny chip in the bottom-right corner of the challenge cell, with no emphasis; "Weiter: Lüften" is a tiny chip at the far bottom-right of the page | the start action is the one primary element: a full-width (in its cell) primary cell, at least 48 px, primary fill; next/previous are a footer row of cells with labels |
| R7 | Quiz page | 375, 1440 | the challenge choices are a framed list inset by about 10 px inside the "Herausforderung" frame (a frame in a frame with a gap); the selected choice shows both a red square and a ✓ that replaces its icon | the choices are flush cells of the frame (shared hairline with the frame edge); one indicator (the active border plus the square mark); the icon stays |
| R8 | Quiz page | 1440 | the "Jetzt schon anzeigen" button is grey on grey, centred in a wide cell, and looks disabled | a regular secondary action cell with normal ink |
| R9 | Phone overview | 390 | the footer presence chip "Anonym #8c0f8642 [du]" wraps onto two lines; page content shows below the footer at the bottom edge | phones: the footer holds compact presence (count plus self dot) and fixed controls; the footer is the last row of the viewport frame, with no content after it |
| R10 | Profile/peer names | all | "Anonym #8c0f8642" is long everywhere | a short display form (e.g. "Anonym 8c0f") in compact places, the full code on the profile |

# Polish pass (integrator)

The dev page (127.0.0.1:6061) went down mid-pass (connection refused, no listener) and was not restarted, as briefed. All R fixes below are made from the source and the unit suites; the browser idiom sweep at 7 viewports and the screenshot review could NOT be run after them and are open. The `🧬️idiom.cases.json` geometry now lists all 7 viewports (375x812, 430x932, 768x1024, 1024x1366, 1440x900, 1920x1080, 2560x1440). The one baseline sweep that ran before the outage showed only `target` hits on the quiz pages (energy 5, physics 1: a 114x31 chip < 48 at 375 and 768 light); the chip is the footer action that R6 replaced.

| # | What changed | State |
| --- | --- | --- |
| R1 | `.course-avatar` is a 1.75 rem square on the person's hue (no longer filling its cell); the tile title is `.course-name-line` (one line, ellipsis, code never broken) and uses the compact name; the status "Online" and body lines take the cell padding | fixed in source, browser check open |
| R2 | one token `--course-pad` (across; half of it above and below) on every `SharedBorderRowCell` that does not opt out with `p-0`, fact and task items, `.course-pad-cell`, page caption, grid label, preview rows | fixed in source, browser check open |
| R3 | `grid-auto-rows: max-content` (rows no longer stretch); the "last" span (settings alone on a full row) removed from CSS, `SPANS` and `CourseCard.span`; quiz page and overview keep content height | fixed in source, browser check open (1024x1366, 2560 included) |
| R4 | peer label lost `data-glass-chip` and is `max-content`, max 12 rem, ellipsis, no pointer events, never a band | fixed in source, browser check open |
| R5 | leaderboard tile lines use `--course-body-size` and tabular numbers | fixed (WP-D CSS, two declarations) |
| R6 | quiz page: start/resume is one full-width `BodyButton` primary cell (`.course-start`, min 48 px) in the challenge cell with secondary actions as a row under it; previous/next are labelled cells of a `nav.course-page-pager` row ending the column (chips removed) | fixed in source, browser check open |
| R7 | not in scope | untouched |
| R8 | secondary `BodyButton` has normal ink and no fill; the crowd door button is left aligned, not stretched | fixed in source, browser check open |
| R9 | phones: footer shows the count and a compact self cell (`data-presence-self`), the learner list is `max-md:hidden`, names never wrap; below 768 px the clearance vars are 0 and `#course-main` no longer runs under the footer | fixed in source, browser check open |
| R10 | `learnerName(..., compact)`: "Anonym 8c0f" in presence (footer, roster, cursor labels) and the overview learner tile, full code on the profile and leaderboard | fixed |

Footer CSS (WP-A request): the radius, `.course-pill`/`.course-button` forced-colors entries and `.course-footer` fill rules were already gone; removed the stale `[data-layered-overview-button]` and `.course-page-picker` rules.

Test seams: journey-and-tabs (passwords text is checked in the confirm step of the dialog through `signIn(..., onConfirm)`, wrap rule is `.course-name` and `.course-nowrap`, no cursor in unopened pages, `data-page` instead of `data-layered-pane`, connection sentence through the status button), deputy (`[data-board-local]` on the overview tile, sentence through the status button), touch (coarse rule selector, root scale formula), privacy dialog (glass is a flex centre, the notice scrolls in its own `Scrollable`), pets and settings tests (radio group, `aria-checked`, toggles are `aria-pressed` buttons), translation completeness (4 unused keys removed from both bundles, scroller test follows `Scrollable`), device-choice, crowd-client, adaptive pager. Open for WP-D: journey test "goes from the introduction through a submitted run" stops at the results page (region "Climates" no longer exists under that name).

### Polish pass, browser round (integrator)

- Browser sweep (`sweep.sh`, 7 viewports x light/dark, 224 audits): 0 screens with hits, intro overlap 0. The first sweep showed 46 hits (quiz-page chips 114x31 on coarse pointers, a 400-880px gap above the pager on quiz and board pages, a margin on the settings column); fixed by raising `--chip-row-height` to the touch minimum on coarse pointers, moving the pager out of the scroller as a fixed last row, and centring the settings column with `align-self`. Board-target at 1440 dark, clips scroll in dark and the 768 overview overflow are gone.
- Screenshots reviewed (overview, quiz page, settings, clips, learner, phone and 2560): block titles and captions now use the section and body sizes; the rest holds up.
- Journey test "submitted run" fixed for the new markup (heading/details task blocks, radiogroup Period/Topic, tile text, page scope); coverage kept.
- WP-D task, results, record-table and plot paddings moved onto `--course-pad` (inline = pad, block = pad / 2).
- `PanePeers` deleted with its keys: the spec shows peers only in the opened pane, so it was dead code.
- Counts: course React suite 52 files, 1185/1185 passed; idiom static suite 20 passed, 11 failed (all Stylelint twins, stylelint not installed); tsc exit 0.

## Final polish

Fixed on the live overview (1440x900, light, de, one quiz played) and verified at 390, 768, 1440 and 2560, light and dark.

- G1: every text cell now pads with `--course-pad` (profile facts, settings tile summary, footer roster and follow buttons, summaries, radio/progress/toggle items, title chips, step and figure rows, stat cell).
- G2: tile cards are always flush, so the leaderboard "Du" row is a flush cell on the list's hairlines with the active border.
- G3: badge strip is an auto-fill grid with a fixed column width; the remainder stays empty.
- Results: `.course-result` no longer insets its list (frame in frame); stat cell padded; figures padded; the 390 sticky task navigation no longer floats above the footer; cells never exceed their row.
- Also fixed: the "Bald verfügbar" label was a floating strip (now screen-reader only), overflowing board filter cells, footer roster height.
- Idiom audit gained inset (text to hairline below pad/2), frame-in-frame, and track-width rules, measured through `display:contents` wrappers and skipping hidden text; 12 offline probe fixtures (all pass); the browser suite signs in a learner who played physics so profile and leaderboard are populated.
- Sweep: 10 hash screens x 5 viewports x light/dark at 0 hits; run and results of physics (3 tasks) and heating (2 matching tasks) at 4 viewports x light/dark are clean; introduction steps 1-7 clean at 390 light and 768 dark.
- HMR: the chrome hub's non-component exports moved to `🔨️modules/🪟️chrome/🔢️values/🟦️.ts`; about 230 exports in about 35 other module files remain.

Open: the introduction "Weiter" button on the accent red measures 4.30:1 (below 4.5); changing it means changing the accent token. Selecting options in heating matching selects freezes headless chromium in the audit script (not reproduced by the app tests). Radar and plot appear only in results and crowd views.

## Contrast and select

### Primary contrast (was 4.30:1)
- Cause: the introduction "Weiter" already had dark ink on `#ff344f` (5.36:1) at rest; the 4.29:1 was its hover (`color-mix(active-base 88%, foreground)` darkened the fill under the dark ink). Active, disabled and focus had no checked values anywhere. Brand primary stays `#ff344f`.
- New tokens (schema `design-tokens`, tokens CSS, forced colours): `primary` #ff344f both, `on-primary` #001117 (replaces `on-accent`), `primary-hover` #ff5a70 light / #f22d46 dark, `primary-active` #ff7d8e light / #ec2c44 dark. Dark steps go darker because the light focus ring (#f7f3e3) must keep 3:1 against the fill (window: fill luminance 0.20 to 0.25). Disabled primary = `well` fill, `ink-3` text, `line-control` border (no accent). Ring = `focus` 3 px inset.
- Ratios (text / ring): rest 5.36 / 5.36 light, 5.36 / 3.22 dark; hover 6.36 / 6.36, 4.80 / 3.60; active 7.85 / 7.85, 4.58 / 3.7; disabled 5.18 light, 7.26 dark; line-control on well 4.14 / 4.08. Forced colours: `Highlight`/`HighlightText`, disabled `Canvas`/`GrayText`.
- Primary fills found and moved to the tokens: `.course-button [data-variant=primary]` (quiz page Starten/Nochmal, dialogs), `.course-action[data-variant=primary]`, introduction coachmark primary. No other primary fill in the course or site CSS (selected cells use ink on a 10 % tint or `--active-foreground` dark ink).
- Tests: `🌗️contrast-states` +6 (4.5 text, 3 ring on fill and on canvas/surface/well, per state and appearance, own ratio vs `colord`; every family paints every state with the tokens; forced-colour rules), `🎨️design-tokens` pins and 21 new pairs; `topRules` now strips comments and splits selector lists only at top-level commas.
- Browser (dev page, Node Vite): introduction steps and hover/active/focus at 390 and 1440, light and dark: 0 bad states; idiom sweep of the 10 screens at 390x844 and 1440x900, light and dark: 40 screens, 10494 texts judged, 0 contrast findings and 0 findings of any other rule. axe-core is installed here and ran on every screen (the in-house function and axe agree; the last agreement count run was interrupted by dev-page reloads). Stylelint twins: not run (not installed).

### Matching select freeze: not reproducible, no product defect
- Driver: heating, Leicht, signed-in learner, every select of both matching tasks (16 selects at 390, 64 at 1440), then submit. Modes `selectOption`, keyboard (focus + ArrowDown) and mouse (click + ArrowDown + Enter). Headless at 390 and 1440 and headed at 1440 (select, mouse): all complete and score; slowest action 913 ms (mouse, 64 selects), every next animation frame under 20 ms, no page error. Some later runs failed only because the dev page was down or reloading.
- Unit: 6 tests (3 seeds x 2 tasks) choose every select with `user-event`; each choice is at most 12 renders, idle at most 40, the answer read from the selects equals the reported answer, is complete and scores with the perfect assignment at 1.
- Conclusion: the freeze was a quirk of the earlier script (settling and measuring loops against a busy shared dev server, native select popups), not an event loop or re-render storm in the matching view.
- Regression: `🎛️matching-select-flow` unit test and fixture, plus `matchingSelects` in `🏃️run.mjs` with 6 Playwright cases in `🌐️browser.test.ts` (modes x 390, 1440; `IDIOM_HEADED=1` for headed).

### Real defect found on the way: board page grew past the window
- At 1024 and 1440 the leaderboard (59 learners) pushed the footer off screen: `bindIntrinsicScrollport` counted the focusable scroll viewport as a control to be kept whole, so `#course-main` got `min-block-size` equal to the whole list, and it grew on every pass. Fix: scrollers are skipped (`scrolls`); regression test in `📐️adaptive-layout`. After the fix main is 768 px at 1024x768.
- Pets lane: the lane rule `data-pets-lane` already reserves `band + 3.5rem` at the end of scrolling pages; at phone width the band is not overlapped, so the lane is now `3.5rem` (was 104 px). Checked at 390, 1024, 1440 (board, learner, prefs): last content ends above the lane.

### Counts
Course React suite 55 files, 1214/1214; tsc exit 0.
