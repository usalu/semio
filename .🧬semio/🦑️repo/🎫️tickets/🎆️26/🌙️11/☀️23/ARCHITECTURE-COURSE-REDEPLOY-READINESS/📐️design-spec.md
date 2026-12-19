# Design specification, Semio idiom edition: architecture course UI (German first, English second)

Status: binding for the work packages in section 10. Supersedes the earlier generic edition (kept for reference only at `🗑️generated/design/old-generic-spec.md`; its radii, shadows, pills, round switches, gapped tiles, shadowed sheet and course-specific components are all withdrawn). Author: design lead. Evidence: screenshots under `🗑️generated/design/shots/` (`<viewport>-<scheme>-<state>.png`), baseline numbers from `ui/design-metrics.mjs`, idiom measurements from `ui/idiom-audit.mjs`.

Path shorthands (relative to the repository root): `R` = `🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react`, `M` = `R/🔨️modules`, `S` = `R/🎨️styles`, `UI` = `🧰️framework/🔨️modules/🖱️ui`, `E` = `UI/🧱️elements`, `T` = `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️23/ARCHITECTURE-COURSE-REDEPLOY-READINESS`.

Ground truth studied for this edition: README "💯️ Brand" (do: visual over text, compact = more information = faster to understand; don't: rounded corners, shadows, several unicode symbols in a row; sharp corners, borders, basic geometric shapes; primary `#FF344F` highlights interactive elements and is the background of the one important element); `E/🗂️WindowChrome` (`shared-border.ts` compositor, title chip overlaid on the frame), `E/🪢️SharedBorderRow`, `E/🃏️OverviewCard`, `E/🃏️CardStack` (`CardGrid`, `CardGridCell`, `useCardInterlock`), `E/📜️Scrollable`, `E/🌈️Surface`, `E/🎛️ToggleGroup`, `E/🔳️ButtonGroup`, `E/🔀️Toggle`, `E/☑️Checkbox`, `E/📝️Field`, `E/📶️Progress`, `E/📑️Tabs`, `E/📊️Table`, `E/🗨️Popover`, `E/💬️Dialog`, `E/🔝️Navbar`, `E/🔚️Footer`, `UI/🎯️targets/⚛️react/🚦️status-surface` (`Badge`, `StatusChip`, `StatCard`, `EmptyState`), `UI/🎨️styling/🖌️ui/🎨️.css` (all `--radius*` are `0rem`), and the volleyball site's `🔨️modules/🪟️chrome` (`Bar`, `Column`, `Cell`, `Section`, `Notice`, `Segmented`, `SelectField`, `NumberField`, `SliderField`, `CheckField`, `ProgressNotice`, `PageFrame`, `ScrollPane`), which is the reference for a product page built from nothing but shared-border rows.

---

## 0. Verdict on the current UI (inventory)

Root cause in one sentence: the course inherits the design system's IDE-like density (14.4 px base text, 28.8 px navbar, 22 px chip rows, 16 px "titles", every cell a hairline-bordered rectangle that fills its whole grid track) and a single loud state colour (`--active-base` = brand red `#ff344f`) that is used as a fill for every selected, on, hovered or primary thing. There is no type scale, no spacing scale, no max width, no hierarchy between page, card, section and control.

### 0.1 Measured baseline (light, German, `ui/design-metrics.mjs`)

| Screen | Viewport | Accent-filled area of viewport | Title (h1/h2) px | Smallest text px | Smallest interactive target (CSS px) |
|---|---|---|---|---|---|
| Settings (`#prefs`) | 375x812 | 21.4 % | 16 | 12 | 44 (ok); pager rails 28 |
| Settings | 1440x900 | 11.6 % | 16 | 11.2 | 15 (segment rows), nav buttons 29 high |
| Quiz page (`#physics`) | 375x812 | 12.1 % | 16 | 12 | 44 |
| Overview | 375x812 | 4.0 % (footer pets block + Öffnen) | 16 | 12 | 28 (pager rails and bands), 17 (a chip) |
| Overview, desktop | 1440x900 | 0.3 % but 70 % of every card is empty | 16 | 11.2 | 29 (all top bar buttons) |
| Leaderboard | 375x812 | 5.8 % | 16 | 12 | 44 |

Targets (acceptance, section 10): accent-filled area at most 3 % on any screen (dialog primary button and one primary action excepted), title at least 28 px (phone) to 40 px (desktop), smallest text 13 px (caption) and never below 12 px, targets at least 48 px on touch and 36 px with a fine pointer.

### 0.2 Problems, by category (every one is visible in a referenced screenshot)

Hierarchy and type
1. Page title, card title, section label, list item title and body are all 12.8 to 16 px and nearly the same weight (the display face Anta has only one weight, the code asks for `font-semibold`, which the browser fakes). The title is a 22 px high "tab chip" in the top left corner (`375x812-light-s-prefs.png`, `1440x900-light-s-prefs.png`). Result: the owner's "titles are too small".
2. The results screen shows the score "Deine Wertung: 0 %" at body size, the histogram at 270 px wide beside empty space (`1440x900-light-f-results.png`).
3. Section labels ("Sprache", "Farbschema") are 12 px grey strips with a hairline above and below that look like table headers.

Color
4. Selected state is a solid red fill: every segmented control, the Mittel challenge row, the selected task tab, the "Anonym" option, both toggle rows (the toggle "on" fills the whole row), "Deutsch" in the top bar, "Allzeit" and the filter chip in the leaderboard, "Tierchen anzeigen" in the footer (`375x812-light-s-prefs.png`, `375x812-light-s-physics.png`, `1440x900-light-f-task-1.png`, `1440x900-light-f-identity-dialog.png`, `375x812-light-s-board.png`). Red text-on-fill is 5.36:1 (ok) but the area is 11 to 21 % of the viewport: the accent stops being a signal.
5. The note in the sign-in dialog is a green-teal block with no relation to the palette; the intro bubble is a third grey-green; cards are glass over a greenish grey, the page canvas is cream: four unrelated surfaces.
6. Locked topics are drawn with reduced opacity text (greyed to below 4.5:1) and a heavy "Noch nicht freigeschaltet" chip, repeated six times (`1440x900-light-s-quizzes.png`).

Layout and space
7. Nothing has a max width. Settings at 1440 and 2560 stretches every control from edge to edge, the lower 45 to 65 % of the screen is empty (`1440x900-light-s-prefs.png`, `2560x1440-light-s-prefs.png`). Text lines reach 190 characters on the overview.
8. Overview cards fill their grid track whatever their content: on 1440x900 the "Quizze" card is 480x280 px for one sentence of 12.8 px text, "Anmelden" has its button 250 px below its text, "Lernclips" and "Einstellungen" are empty (`1440x900-light-s-overview.png`). On a phone the same card is a 375x600 box (`375x812-light-s-overview.png`, `375x812-light-s-learner.png`, `375x812-light-s-quizzes.png`, `375x812-light-s-clips.png`).
9. Row heights of the 2-column tablet grid differ (234 / 234 / 234 / 232 / 234 / 220 px, `768x1024-light-s-overview.png`): rows are sized by weights, not content.
10. 2560x1440 renders 12.8 px text on a 27 inch screen: the root scaling starts at 2048 px and then only reaches 20 px (`2560x1440-light-s-overview.png`).

Navigation and affordances
11. Top bar: 28.8 px high, 12 px labels, buttons 63 to 100 x 29 px at every width (`1440x900`); on phones the five icon buttons are 44 wide but 44 high with no labels and the connection state is a lone check mark (`375x812-light-s-overview.png`). Forward and Up are disabled most of the time and take a quarter of the bar.
12. The page picker "Übersichtsseiten" select plus "Öffnen" is a duplicate of the pager and of the cards; its "Öffnen" button is solid red and 28 px from the title (`375x812-light-s-prefs.png`).
13. Pager rails on phones: 28 px strips along four edges with vertical (rotated) labels ("Übungen", "Quizze") and arrows; they eat 56 px of a 375 px screen and read as raw strips, not as navigation (`375x812-light-s-overview.png`). Their targets are 28 px (accepted before, rejected now).
14. Footer on phones is two rows (presence row plus a second row with the privacy link) and covers 56 px of the scroll area; "Tierchen anzeigen" is a red block (`375x812-light-f-task-2.png`, `375x812-light-f-badges-after.png`).
15. The connection text "Alle Antworten gespeichert" is a sentence in a 12 px strip between the navigation and the language switch and is cut at 768 to 1000 px; on phones only a check mark remains and there is no way to learn what it means (`768x1024-light-s-overview.png`, `375x812-light-s-overview.png`).
16. The language switch "English | Deutsch" is a filled red segment in the top bar on every screen even though language is a once-only choice that also lives in the settings.

Controls
17. Segmented controls stretch to 100 % width; text and icon are centred in 1400 px wide cells so the eye cannot connect label and value (`1440x900-light-s-prefs.png`).
18. Toggles are full-width rows; their state is only the row colour (on = red fill, off = flat). No switch shape, no on/off word, disabled rows are grey text without explanation (`768x1024-light-s-prefs.png`).
19. The "Gerät" (Desktop / Tablet) setting is shown on tablets and desktops but does nothing a user can predict; the heading says "Gerät" but not what it changes.
20. Selects and buttons are 22 to 28 px high on desktop and visually identical to labels (same grey, same border); primary, secondary and chip actions differ only by a sliver of border.

Intro and sign-in
21. The introduction bubble sits on its own target: at 1440 the bubble of step 3 lies inside the "Quizze" card; at 768 the bubble of step 2 covers the lower half of the "Anmelden" card including where its button is; on 375 and 430 it covers the bottom 35 % of the card and the card's own button (`1440x900-light-intro-3.png`, `768x1024-light-intro-2.png`, `375x812-light-intro-2.png`, `430x932-light-intro-2.png`).
22. Bubble text is 12.8 px, auto-hyphenated in a 340 px column ("Na-men", "anony-me"), at 2560 it is a 495x115 px postage stamp on a 2560 px screen (`2560x1440-light-intro-2.png`). Skip and step controls are 28 px high.
23. The sign-in dialog fills the full width at every size, has a body paragraph, a section strip "Identität", option cells with 12 px hints and an unrelated teal note, and its actions are 22 px chips in the corners (`1440x900-light-f-identity-dialog.png`).

Quiz, results, leaderboard, badges
24. The challenge chooser is a stack of four rows where the chosen one is a red slab; the "Starten (Mittel)" button is a 28 px chip right-aligned under the explanation (`375x812-light-s-physics.png`).
25. The task header repeats the quiz title block and the task title chip; "Quiz abgeben" is a chip in the progress bar row; pets walk across the text (`375x812-light-f-task-2.png`, `1920x1080-light-s-physics.png`).
26. Classification rows put a 190 px select beside item text that wraps to three lines (`1440x900-light-f-task-1.png`).
27. Results table at 1440: 13 columns of 12.8 px text in 1440 px width (long lines, 250 characters); phone shows results as stacked blocks of 6 lines each that look identical for right and wrong except for a "Nicht richtig" label (`375x812-light-f-results.png`).
28. Leaderboard filter: 11 topic chips wrap into 5 rows on a phone (`375x812-light-s-board.png`); on desktop a row of 12 tiny segments (`1366x768-light-s-board.png`).
29. Badges: one row of 13 icon cells cut off at the card edge in the overview card; the page is a single column of full-width rows with 12 px description lines at 1440 (`1440x900-light-s-badges.png`).
30. Pets roam over text and controls at 1920 (`1920x1080-light-s-physics.png`) and the toggle for them is the loudest element on every screen.

---


---

## 1. The Semio idiom, as binding rules (I1 to I14)

A screen is one frame divided into segments by hairlines. Everything else follows from that.

| # | Rule | Where it is enforced |
|---|---|---|
| I1 | Every layout is a frame (`data-shared-border-frame`) divided into cells by ONE shared hairline. Adjacent cells, tiles, rows, segments, controls and chips touch and share their border line. There is no gap, margin or bordered box floating inside another bordered box, ever. | geometry test (section 8) |
| I2 | Space lives inside cells (padding), never between bordered siblings. `gap`, `margin`, `space-*` between sibling boxes is 0. Gaps are allowed only between unbordered inline content inside one cell (icon and label, words). | geometry test, CSS lint |
| I3 | Radius is 0 everywhere. `border-radius`, `rounded-*`, `50%` and `999px` do not exist in course or site CSS. Dots, avatars, radios and switches are squares or other straight geometry (square, diamond, bar, triangle). | CSS lint, computed-style test |
| I4 | No `box-shadow`, `drop-shadow`, `text-shadow`, glow or blur backdrop shadow. An accent indicator on a cell is its border (the compositor paints the active cell's border in `--active-base`), a state fill, or an inset hairline made with a border, never a shadow. | CSS lint, computed-style test |
| I5 | Selected, pressed, focused and invalid are border states of the compositor: normal (grey), focus (3 px), active (`aria-pressed`, `aria-selected`, `aria-current`, `data-active`, `data-state=on`), invalid (`aria-invalid`), waiting, loading, introduced (secondary), celebrated, hover. The course writes the ARIA attribute, never its own colour for it. | review, `idiom.cases.json` |
| I6 | Primary red is for the one interactive highlight and the one important element per screen (background), plus the active border. It is never a whole-row, whole-card or whole-bar fill. At most 2 % of the viewport is accent-filled, outside of the active border lines. | `design-metrics.mjs` accent area |
| I7 | Surfaces are levels of the grey ramp (`base`, `window`, `pane`, `panel`, `dialog`, `menu`, from `🌈️Surface`): a child sits one level above its owner, step 5 %. Chips are pane-level glass, floating cards own a dialog surface. The course adds no colours of its own; semantic status shows in the ink (`success`, `warning`, `info`, destructive), never as a filled block. | token lint |
| I8 | Titles are title chips (`windowChromeTitleChipClass`) overlaid on the top-left of their frame, with glyph and text; the content plane fills the frame edge to edge and clears the chip with the dead-line inset. Footer actions are chips overlaid on the bottom edge. A frame never has a separate header box above it. | structure test |
| I9 | Anything that can overflow is a `Scrollable` (`📜️Scrollable`, `data-slot="scroll-area"`, with `orientation`, `viewportClassName` and the window-content dead-line edge treatment). The page itself does not scroll on desktop and tablet; on phones the single page `Scrollable` scrolls under the top and bottom band. No `overflow:auto` in course CSS. | CSS lint, structure test |
| I10 | Density is compact: the framework's own scale (`--text-base` 14.4 px, `--text-sm` 12.8 px, `--text-xs` 11.2 px, `--ui-spacing` 3.2 px). Titles stay prominent by size and position (title chip scaled up, section frames as the largest unit), not by whitespace. On coarse pointers every interactive cell is at least 48 px high (`--layout-touch-min`, 44 px absolute floor in the framework; the course raises it to 48 px with a token). | metrics test |
| I11 | Controls are the framework's: `Button`, `ButtonGroup`, `ToggleGroup`, `Toggle`, `Checkbox`, `Select`, `Input`, `Textarea`, `Field`, `Form`, `Tabs`, `Table`, `Progress`, `Dialog`, `UIDialog`, `Popover`, `Navbar`, `Footer`, `Stepper`, `OverviewCard`, `CardStack`/`CardGrid`, `LayeredOverview`, `Divider`, `Sparkline`, `Gauge`, `StatCell`, `StatusChip`, `Badge`, `EmptyState`, `Skeletons`, `Scrollable`, `UiLabel`. The course builds no control that one of these can be. | import audit |
| I12 | Anything generic (square radio, a title-size variant, a wrapping chip footer, a toggle cell with description) is added to `🖱️ui` additively, keeps the look of the other products unchanged (default prop value or `data-*` variant that is off by default) and is covered by that element's own test and story. The course layer adds only tokens (`--course-*` that are values, never shapes) and `data-*` attribute variants. | review, UI test suite |
| I13 | Symbols: one symbol per label (a glyph before a word, not a string of emoji), `…` is one character, `.` is not used as a separator. Dots and bullets are written `·` only inside running text, otherwise a divider cell is used. | i18n lint |
| I14 | Motion is the framework's (`prefers-reduced-motion` respected), icon loops stay; there is no animation of box shape or shadow. | review |

What was kept from the earlier edition because it was right: strong hierarchy and prominent titles, content-sized tiles with real previews (no giant empty cards), settings grouped and width-capped, the intro never covering its target, accent never flooding rows, a compact connection status, a visible language choice, a calm pet toggle.

---

## 2. Mapping: what each current course component becomes

The course layer already uses the right primitives in places (`SharedBorderRow`, the markers `CELL` / `GROUP` / `FRAME` / `ROW`, `CourseCard` on `OverviewCard`, `Segments`, `ToggleCell`, `RadioChoice`, `ElementsSurfaceDevice`). The rework replaces its own shape language (89 `border-radius` / `box-shadow` uses and the tokens `--course-radius`, `--course-radius-sheet`, `--course-radius-pill`, `--course-shadow`, `--course-shadow-color`) with the elements below. Measured on the live page at 1440x900 (`ui/idiom-audit.mjs`, 37 to 142 rounded boxes and 2 to 7 shadowed boxes per screen): `course-bar-button`, `course-bar-segments`, `course-connection` (999 px), `course-plate`, `course-tile`, `course-radio-card`, `course-radio-mark` (50 %), `course-switch` and `course-switch-thumb`, `course-segments`, `course-segment`, `course-select`, `course-action`, `course-meter` (999 px), `course-tag` (999 px), `course-block`, `course-badge-tile`, `course-badge-plate`, `course-page-next-link`, `course-profile-panel`, `course-notice`, `course-poster`, `course-poster-play`, `course-group`; shadows on `course-bar-button` (3 px inset red), `course-segment` (3 px inset red), `course-radio-card` (1 px inset red), plus `--course-shadow` on sheet and popover. The gap measurement found 0 gaps between sibling cells on those screens already (the compositor rows are right); the failures are shape (radius, shadow) and the controls drawn by the course itself.

| Today (course-specific) | Becomes (semio element) | Notes |
|---|---|---|
| `course-bar-*`, top bar buttons | `Navbar` band with `ButtonGroup` cells (`SharedBorderRow overlay="chip"`), selected page = `aria-current="page"` (active border), not a red inset shadow | `bands.cases.json` already tests the band; 48 px band on coarse pointers via `--layout-touch-min` |
| `course-bar-segments`, `course-segments`, `Segments` | `ToggleGroup` kind `single` (roving focus, selected cell has the active border and `--active-base` text fill is NOT used; selection = border plus `aria-pressed`) | segment width = label width, row wraps with `SharedBorderRow wrap` and the wrap placement law (`wrap.cases.json`) |
| `course-switch`, `ToggleCell` | `Toggle` (pressed button cell) with a visible `An`/`Aus` state word and a square 12 px mark (filled square = on, empty square = off) inside the cell | no round track, no thumb |
| `course-radio-card`, `course-radio-mark`, `RadioChoice`, `RadioCards` | a vertical `SharedBorderRow` of `Radio` cells (new additive `E/🔘️Radio`, native `input[type=radio]` with a square mark; selected cell = active border) | description is a second line inside the cell |
| `course-select`, selects | `Select` / `SharedBorderRowField` cell with its label inside the cell | label left, value right, one hairline |
| `course-action`, `CardAction`, `CardLink`, `BodyButton`, `RowLink` | `Button` (or `OverviewCardAction`) as a chip cell; primary = the one `variant="primary"` per screen | actions of one card are chips of ONE shared row on the card's bottom edge |
| `course-tile`, `course-plate`, `CourseCard` | `OverviewCard` (`as="section"` or `as="button"`) in a `CardGrid`/`CardStack` (no gap, `useCardInterlock`); title chip with glyph, body, footer chips | tile content decides height: `CardGrid` `rows="auto"` plus `minColumn` |
| `course-group`, form groups | `Field` / `Group`-style vertical `SharedBorderRow` (label cell, control cells) as in the volleyball `Group`; section title is the frame's title chip | width cap with `max-w-[var(--course-measure)]` on the frame, aligned start |
| `course-notice`, `course-block`, locked / empty states | `EmptyState`, volleyball-style `Notice` (a column of cells: words, then a row of action cells); tone shows in the ink and a glyph | locked item = the card's footer chip says `Ab {{date}}`; text keeps full contrast |
| `course-meter`, `ProgressLine`, `Meter` | `Progress` (native `progress` in a cell, label and count in the neighbouring cell) or `Gauge`; square ends | |
| `course-tag`, `Tag` | `Badge` (glass chip, ink = tone) as a cell of the row it belongs to; or a plain text cell | never a stand-alone bordered pill |
| `course-connection` | a `StatusChip` cell in the Navbar end group (see 5.3) with a `Popover` for detail | square dot, compact label |
| `course-poster`, `course-poster-play` | clip card = `OverviewCard` whose body is the poster image edge to edge; play = a triangle glyph in the title chip, no circle | |
| `course-badge-tile`, `course-badge-plate` | badges as a `CardGrid` of `OverviewCard`s (title chip = glyph and name, body = description, footer chip = date) | locked badge: ink muted, same frame |
| `course-profile-panel` | `StatCell` row plus `Table` | |
| `Dialog` (course), sign-in sheet | `UIDialog` (dialog surface, frame, title chip, footer chips) | no shadow, one frame, content in `Scrollable` |
| intro bubble | the framework `🎓️introduction` (`UiIntroduction`: callout chips on one hairline) | course supplies steps and target ids only |
| `course-page-next-link`, `PageNext` | footer chips of the page frame (`OverviewCard`-style footer: previous left, next right) | |
| `course-poster`, mockups | mockup frame = `WindowChrome` with title chip, content edge to edge | |
| pager rails (phone) | removed; replaced by the footer previous/next chip cells | |
| pets toggle | a `Toggle` cell in the footer end group, quiet variant | |

---

## 3. Tokens: additions only

The course layer defines values, never shapes. Remove from `S/🪙️tokens/🎨️.css`: `--course-radius`, `--course-radius-sheet`, `--course-radius-pill`, `--course-shadow`, `--course-shadow-color` and every use. Add, all under `.course-root` (or the scope the file already uses), light and dark identical unless noted:

| Token | Value | Use |
|---|---|---|
| `--course-title-size` | `clamp(1.25rem, 1rem + 0.9vw, 1.75rem)` (20 to 28 px) | the page title chip text, the h1 |
| `--course-section-size` | `clamp(1rem, 0.9rem + 0.4vw, 1.125rem)` (16 to 18 px) | section title chips |
| `--course-body-size` | `var(--text-base)` (14.4 px; 16 px on coarse pointers via `--text-base` of the touch scale) | running text |
| `--course-meta-size` | `var(--text-sm)` (12.8 px, never below) | secondary text, labels |
| `--course-touch` | `3rem` (48 px) under `@media (pointer: coarse)` and `[data-ui-device="tablet"]` and phone; otherwise the framework band (28.8 px) | min height of every interactive cell |
| `--course-measure` | `72ch` for text columns, `44rem` for form frames, `60rem` for record tables | max width of frames, aligned to the start; the page itself centres nothing |
| `--course-tile-min` | `15rem` desktop, `13rem` tablet, `100%` phone | `CardGrid` `minColumn` |
| `--course-pad` | `calc(var(--ui-spacing) * 3)` (9.6 px; 14.4 px on coarse) | cell padding, the only spacing token |

Colours: none new. Roles map to framework variables only:

| Role | Variable | Light on base (contrast) | Dark on base (contrast) |
|---|---|---|---|
| ink | `--foreground` | `#001117` on `#f7f3e3`, 17.3:1 | `#f7f3e3` on `#001117`, 17.3:1 |
| muted ink | `--muted-foreground` | `#3e494a`, 8.4:1 | `#91968f`, 6.4:1 |
| hairline | `--border-normal-color` | `#7b827d`, 3.54:1 (non-text 3:1 met) | same family, 3:1 met |
| active (border, one background) | `--active-base` | `#ff344f` border 3.22:1 (non-text ok); text on it `#001117` 5.36:1 | `#ff344f` on `#001117` 5.36:1 |
| text that needs the accent hue | `--course-accent-ink` = `#b00f29` light only | 6.4:1 | use `--active-base` (5.36:1) |
| hover | `--hover-interactive-fill` | | |
| surface levels | `--base`, `--panel`, level fills of `🌈️Surface` | step 5 % | step 5 % |

Never use `#ff344f` as text on light (3.22:1). Selected cells are border plus a 10 % primary tint (`color-mix(in srgb, var(--active-base) 10%, var(--panel))`, `#f8e0d4` on light, `#291720` at 16 % on dark), text stays ink, so the contrast of the text is that of the surface.

Typography: Anta (single weight, no faux bold; hierarchy by size and by the title chip), Kelly Slab for editorial headings where the volleyball site uses it (page h1 only), Share Tech Mono for values, ranks, times and counts. Scale (px at 16 px root): phone 14.4 / 12.8 / 20 (title) / 16 (section); desktop up to 1920 the same plus the title clamp; 2560 root raised to 20 px so 14.4 becomes 18 px (keep the existing rule but start at 1920 and reach 20 px at 2560). Zoom to 200 % and text spacing overrides must not clip (`scroll-area` takes the overflow).

Device classes: phone portrait up to 767 (`UI_MOBILE_MAX_WIDTH_PX`), tablet 768 to 1023 (`UI_TABLET_MAX_WIDTH_PX`), laptop 1024 to 1599, desktop 1600 and up, each also landscape. Priority: desktop, then phone, then tablet (CLAUDE.md: desktop, mobile, tablet).

---

## 4. Layout per device class

Every page is `Navbar` band, one page frame with a `Scrollable` body, `Footer` band. The page frame is a vertical `SharedBorderRow` of section frames; sections are cells separated by one hairline; each section's title is a title chip on its top-left.

| Class | Shell | Content |
|---|---|---|
| Desktop 1366 to 2560 | Navbar 28.8 px (compact), brand chip left, page cells (Übersicht, Quizze, Rangliste, Abzeichen, Profil, Einstellungen) as one `ButtonGroup`, then flexible spacer, connection `StatusChip` cell, language `ToggleGroup`, theme toggle. Footer 28.8 px: previous/next chips, presence avatars as square cells, pets toggle | the page frame is capped at `--course-measure` for text and form pages, full width for grids and tables; `CardGrid` with `minColumn: --course-tile-min`, 3 columns at 1440, 4 at 1920, 5 at 2560 (never stretched: tiles keep their content height, the grid ends where the last row ends, the rest of the frame is the base surface) |
| Laptop 1024 to 1365 | same as desktop | 2 to 3 columns |
| Tablet 768 to 1023 | bands 44 px min (`--layout-touch-min`, course raises to 48 via `--course-touch`); page cells collapse after Übersicht into a `Select`-style menu cell "Mehr" only when they do not fit (`SharedBorderRow wrap` otherwise: wrapped lines share hairlines) | 2 columns; forms single column capped |
| Phone portrait 375 to 430 (and landscape up to 767) | Navbar 48 px: brand chip, current page title chip (the h1), a menu cell that opens a `Popover` listing the pages as a vertical `SharedBorderRow`; connection state is the dot cell (square). Footer 48 px: previous and next as two equal chip cells, nothing else; the presence row moves into the menu popover. No pager rails | one column; overview is the vertical `CardStack` (swipe pager removed: a stack that scrolls is the semio idiom); every cell min 48 px |

Content sizing rule (kept): a tile is as tall as its content (title chip clearance + preview + footer chips). `CardGrid` uses `rows="auto"`; where the owner wants equal heights per row the grid's own snap (`useCardInterlock`) equalises the row, but never stretches a tile to fill the screen. Empty remainder of the frame is surface, not a tile.

Settings, profile and sign-in are width-capped frames (`--course-measure`) aligned start on desktop, full width below 768.

---

## 5. Components, redlined for the idiom

### 5.1 Title chip and page title
`windowChromeTitleChipClass` chip overlaid top-left on the frame. Add (in `E/🗂️WindowChrome`, additive): `data-chip-size="prominent"` variant that sets chip text to `--course-title-size` and the chip row height to `calc(var(--course-title-size) * 1.9)`; default stays unchanged for every other product. The page h1 is the title chip's heading element (one h1 per page). Section titles use the default chip with `--course-section-size`. The body below the chip uses the dead-line inset so nothing slides under it.

### 5.2 Navbar, Footer
Use `Navbar` and `Footer` with `SharedBorderRow` content: all items are cells, the end group is anchored with a flexible spacer. Selected page: `aria-current="page"` gives the active border; no inset shadow. Language: `ToggleGroup` single (`Deutsch` | `English`), always visible from tablet up, inside the menu popover on phone. Min cell width = label width + 2 x `--course-pad`.

### 5.3 Connection status (compact)
A single `StatusChip` cell at the end of the Navbar: square dot (4 px square via border, tone in the ink, never a filled block), label from `course.connection.chip.*` (`Gespeichert`, `Speichert …`, `Verbinde …`, `Offline`, `Lokal gesichert`), truncating with `…` and a title attribute, never wrapping into a second line. Click or Enter opens a `Popover` (menu surface, one frame, vertical rows): `Verbindungsstatus` title chip, last sync, waiting count, a `Button` `Erneut verbinden`. Offline adds a `Notice` row above the page frame only when the user has unsent answers (waiting > 0); otherwise the chip alone. On phones the chip is the dot plus a visually hidden label.

### 5.4 Segmented choice
`ToggleGroup` single. Each segment is a cell sized to its label (never stretched to 100 % unless the group has at most 3 options on a phone, where equal widths are used and `flex-1`). Selected cell: active border, 10 % tint, `aria-pressed`. Label of the group is the left cell of the same row (inline) on desktop and the first cell of a vertical row on phone.

### 5.5 Toggle (settings on/off)
`Toggle` cell: label left, state word right (`An`/`Aus`), a square mark (10 px square, filled when on). On = active border plus 10 % tint; off = normal border. Disabled shows the reason in a second line of the cell, ink muted at 4.5:1 or better, never reduced opacity. Pointer target = the whole cell, 48 px on coarse.

### 5.6 Radio choices
`Radio` cells (new `E/🔘️Radio`): `input[type=radio]` with `appearance:none`, a 12 px square mark (border square, filled inner square when selected), label and description in the cell. Arrow keys per the APG radio pattern (`Segmented` in the volleyball site is the behaviour reference). Used for challenge level, identity type, "Antworten anderer".

### 5.7 Fields
`Field` (label cell + control cell sharing one hairline), `Input`, `Textarea`, `Select`; number and unit like volleyball `NumberField`. Invalid = `aria-invalid` (destructive border), message cell below in destructive ink. Min height 28.8 px desktop, 48 px coarse.

### 5.8 Buttons and actions
`Button` cells. Exactly one `variant="primary"` per screen region (the next best action): primary background `--active-base`, text `#001117` (5.36:1). Secondary actions are default cells; destructive uses `tone="destructive"` border. Actions of a card or dialog are chips of one footer row, equal height, sharing hairlines, wrapping with the wrap law.

### 5.9 Overview tile = `OverviewCard`
Title chip (glyph + title, prominent size on the overview), body (real preview: for Quizze the six topic glyphs as a `CardGrid` cell row, for Rangliste the top three rows, for Abzeichen the earned glyphs in a wrapping row, for Anmelden the current identity), footer chips (action left, state right). Locked: the same frame, body muted at 4.5:1, footer chip `Ab {{date}}`, no extra heavy chip. The whole card is a `button` when it has one action, a `section` when it has several.

### 5.10 Lists and tables
`Table` with sticky header cells, `Scrollable orientation="both"` for wide tables, a fold: below 768 each row becomes a vertical `SharedBorderRow` (label cell + value cell per line, hairlines shared) instead of stacked blocks. Right/wrong in results uses a glyph cell plus ink (`success`, destructive), not only colour. Leaderboard topic filter: `Select` cell below 768, `ToggleGroup` with `Scrollable orientation="horizontal"` from 768, never 5 wrapped rows.

### 5.11 Notices, empty and locked states
`EmptyState` / `Notice`: one frame, glyph + title cell, text cell, action row. Tone in the ink and a glyph (nothing conveyed by colour alone). No tinted teal blocks.

### 5.12 Dialogs, sheets and the intro
`UIDialog`: dialog surface, one frame, title chip, `Scrollable` body, footer chips; desktop width `min(44rem, 100%)`, phone full width with the frame touching all four screen edges (no inset, no radius, no shadow, no scrim blur beyond the framework's veil). The intro uses `🎓️introduction` callout chips: the callout never overlaps its target rectangle (placement picks the side with room; on phones the callout is a footer-docked chip row above the Footer band with the target scrolled into view above it). Progress `Schritt x von y` as a cell, `Überspringen`/`Zurück`/`Weiter` as chips, 48 px on coarse.

### 5.13 Scrollable regions
Page body, dialog body, tables, long lists, leaderboard, clip list, results: all `Scrollable`. `viewportClassName` carries only layout (`min-h-0`, `overscroll-contain`). The window-content dead-line inset clears the title chip. No nested scrollables for the same axis. Horizontal scroll only for tables and filters.

---

## 6. Per-screen redlines (idiom edition)

Problem numbers refer to section 0.2. Every screen: Navbar, one page frame (title chip = h1, body in `Scrollable`), Footer. "Cells" always means cells of a shared-border row.

### 6.1 Settings, `#prefs` (problems 4, 7, 12, 17 to 20)
Page frame capped at 44 rem, start-aligned. Sections as vertical rows, each with its own section title chip: Darstellung (Farbschema `ToggleGroup` Hell | Dunkel | System; Sprache `ToggleGroup`; Gerät `ToggleGroup` Desktop | Tablet with the one-line hint cell), Tierchen (`Toggle` cell, hint cell), Zusammenarbeit (Präsenz `Toggle`, Antworten anderer `Radio` cells with the hint inside the selected cell), Bewegung (`Toggle`). Caption cell under the title: `course.preferences.caption`. The page-picker select and `Öffnen` are removed (the Navbar and footer chips are the navigation). Accent area: only active borders and tints; target below 2 % of the viewport.

### 6.2 Overview, `#` (8, 9, 13, 14)
Desktop: `CardGrid` of `OverviewCard`s (Quizze, Rangliste, Abzeichen, Lernclips, Aufgaben, Profil/Anmelden, Einstellungen), content-height, 3 columns at 1440, 4 at 1920, 5 at 2560, no gap, no fill of the remainder. Tablet: 2 columns. Phone: `CardStack`, no swipe pager, no rails. Offline: the Navbar chip says `Offline`, the `Notice` row sits above the grid only with waiting items. Intro targets the card ids and never covers them.

### 6.3 Topic grid, `#quizzes` (6, 8)
`CardGrid` of topic `OverviewCard`s: title chip glyph + topic, body = number of quizzes and best result as `StatCell`s, footer chip = state. Locked topics: footer chip `Ab {{date}}`, muted ink at 4.5:1, never opacity.

### 6.4 Topic page, `#energy`
Page frame with the topic title chip; body is a vertical `CardStack` of quiz `OverviewCard`s (title, `Progress` cell with best result, footer chip primary only for the next unfinished quiz).

### 6.5 Quiz page and challenge chooser, `#physics` (24)
Frame 1: quiz summary cells (task count, state, best result as `StatCell`s). Frame 2 titled `Herausforderung`: `Radio` cells (Leicht, Mittel, Schwer, Prüfung) each with its rule line, the selected cell has the active border; footer chip row: `Starten ({{level}})` primary, `Zurück` default, equal height. Below 768 the frames stack, the footer chips are 48 px equal-width cells.

### 6.6 Run view and tasks (25, 26)
Run frame: title chip = task number and title (no duplicated quiz title block), top row = `Tabs`-style task strip as `ToggleGroup` (answered = glyph `✓`, open = square outline, current = active border) inside `Scrollable orientation="horizontal"`; body = task in `Scrollable`; footer chips: `Vorherige Aufgabe`, `Nächste Aufgabe`, `Quiz abgeben` (primary only on the last task or when all are answered). Classification rows: a vertical `SharedBorderRow`, item text cell (wraps) + `Select` cell; below 768 the select goes under the text in the same row-cell. Pets never enter the run view: pet layer is clipped to the footer band and the page's outer margin, `pointer-events: none`.

### 6.7 Results (2, 27)
Top frame: `Deine Wertung` as a prominent `StatCell` (value in Share Tech Mono at `--course-title-size`), `Progress` cell, rank cell. Detail: `Table` in `Scrollable orientation="both"` with sticky first column from 768; below 768 vertical row cells per task. Histogram: `Sparkline`/bar frame filling its cell's width (not 270 px beside emptiness).

### 6.8 Leaderboard, `#board` (28)
Filter row = `Select` (phone) or horizontally scrollable `ToggleGroup` (tablet and up); `Table` of ranks (rank, name, score, topic, `Details`); own row has the active border. Empty state via `EmptyState` with `Zu den Quizzen` primary.

### 6.9 Badges, `#badges` (29)
`CardGrid` of badge cards (min 11 rem): title chip = glyph + name, body = description (12.8 px minimum, 4.5:1), footer chip = `Erhalten am {{date}}` or the unlock rule. No one-row overflow strip.

### 6.10 Profile and sign-in, `#learner` (23)
Profile frame: identity cell, `StatCell` row, `Table` of recent results. Sign-in is a `UIDialog` (section 5.12): `Radio` cells Anonym (hint cell `Kurzer Code, Fortschritt nur auf diesem Gerät.`), Pseudonym (field cell appears inside the selected cell), footer chips `Anmelden` primary, `Abbrechen`. Ink-toned note via `Notice`, no teal block.

### 6.11 Clips, `#clips`, `#clip-*`
`CardGrid` of clip cards: poster edge to edge in the body, triangle play glyph in the title chip, duration `Badge` in the footer. Clip page: media frame (`WindowChrome`, title chip), captions in `Scrollable`.

### 6.12 Assignments, `#assignments`
Vertical `Table` frame (assignment, due, state `Badge`) in `Scrollable`; below 768 vertical row cells.

### 6.13 Introduction, steps 1 to 6 (21, 22)
`🎓️introduction` callout chips; text at `--course-body-size`, `hyphens: manual`, measure 36 ch; callout placed on the side of the target with the most free space and never over the target; phone: docked above the Footer, target scrolled into view; 2560: callout width = `min(28rem, 100%)` at root 20 px. Buttons 48 px on coarse.

### 6.14 Connection and offline (15)
As 5.3. The sentence `Alle Antworten gespeichert` lives in the popover, not in the bar.

### 6.15 Locked items
As 6.3. Dark mode: the same classes with the dark ramp (`--base` `#001117`); every contrast figure of section 3 holds; hairline `--border-normal-color` stays visible at 3:1 against both surfaces.

### 6.16 Dark mode, all screens
Switching only swaps framework variables. No course colour exists to swap, so the only dark-specific rule is the tint (16 % primary on `#001117` = `#291720`).

---

## 7. Shared contracts between work packages, and the additive UI changes

### 7.1 Additions to `🖱️ui` (WP-0, first; everything else codes against these names)
1. `E/🔘️Radio` (new element, own dir with component, test, story, tui target not needed): `Radio` and `RadioGroup` (cells of a vertical or horizontal `SharedBorderRow`, native radios, square mark, roving tabindex, `aria-checked`), selected cell = active border via `data-state="active"`. Test: keyboard model from the APG radio pattern plus geometry (cells share a seam). Story `🎭️radio`.
2. `WindowChrome` title chip variant `data-chip-size="prominent"` (off by default), documented in the element docstring, with a static test that default chips are unchanged.
3. `Toggle` additive props: `description` (second line, muted ink) and `stateWord` (`{on, off}` strings, visible state word and square mark). Default: both undefined, no change.
4. `CardGrid` additive props: `rows="auto"` content-height rows (default stays as today), `data-card-grid-align="start"` so the last row does not stretch.
5. `Navbar`/`Footer` coarse-pointer minimum: bands already use `--layout-touch-min`; raise the token's default from 2.75 rem to 3 rem only under `[data-ui-device]` scope set by the course (`--course-touch`), so other products keep 2.75 rem.
6. `StatusChip` additive `shape="square"` (default unchanged) if the current dot is not already square; its dot is a `size-tiny` square today (no radius class), so no change is needed if the check in 8.2 passes.
All six keep other products identical; each ships with its element test and a story.

### 7.2 Course contract after WP-0 (names every WP uses)
- Markers: `CELL`, `GROUP`, `FRAME`, `ROW` from `M/🪟️chrome/🎚️controls`, exported once; no new marker constants elsewhere.
- Components the course keeps (thin wrappers only, no styling of its own): `PageFrame`, `CourseCard` (= `OverviewCard` wrapper), `PageHeader` (= title chip), `Records` (= `Table` wrapper), `Dialog` (= `UIDialog` wrapper).
- Components deleted: `Segments`, `ToggleCell`, `RadioChoice`, `RadioCards`, `CardSection` styling, `Meter`, `Tag`, `BodyButton`, `RowLink`, `CardAction`, `CardLink` (replaced by `ToggleGroup`, `Toggle`, `Radio`, `Progress`, `Badge`, `Button`/`OverviewCardAction`).
- Tokens: section 3 only.
- Data attributes the course may add: `data-course-page`, `data-course-size` (`compact`|`touch`), `data-course-locked`; they set token values only.

---

## 8. Acceptance test the implementers must add (lint-style, language-agnostic, with a third-party twin)

Location: `🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/` (new dir, owned by WP-F), cases file `🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🧬️idiom.cases.json` (schema-first, validated with Ajv as in `wrap.cases.json`), runners `🟦️.test.ts` (vitest, static) and `🌐️browser.test.ts` (Playwright, geometry). Reference measurement script: `T/ui/idiom-audit.mjs` (already written, same logic; promote its `audit` function).

### 8.1 Static lint (CSS and TSX, course plus the staffage and volleyball sites)
Scope: `S/**/🎨️.css`, `R/🎨️.css`, `🎓️teaching/🏛️architecture/📚️course/🎨️.css`, `M/**/*.tsx`, and the site layers named above. Rules (each a case in `idiom.cases.json`):
- `border-radius` other than `0` (values `0`, `0px`, `0rem`, `var(--radius*)` which is `0rem`): none. `rounded-*` classes other than `rounded-none`: none. `50%`, `999px`: none.
- `box-shadow`, `drop-shadow(`, `text-shadow`, `filter: blur` used as shadow, `--course-shadow*`, `--course-radius*`: none (a `box-shadow: none` reset is allowed only as exactly `none`).
- `gap`, `row-gap`, `column-gap`, `margin*` or `space-*` between children of a shared-border owner: none (selectors under `[data-shared-border-cells]`, `[data-card-grid]`, `.course-*` grids).
- `overflow: auto|scroll` outside `Scrollable`: none in course CSS.
- `font-weight` above 400 on Anta text: none (single-weight face).
Third-party twin: parse the same CSS with `postcss` (or `css-tree`) and compare the violation list with the regex-based lint; the test fails if they differ. Also run Stylelint's `property-disallowed-list` for `box-shadow` and `border-radius` as a cross-check (dev dependency only).

### 8.2 Computed-style and geometry test (browser, every screen at 375x812, 768x1024, 1440x900, 2560x1440, light and dark)
For each visible element not inside `svg`, `canvas`, `img`, `video` and the pet layer:
- the four computed corner radii are 0 and `box-shadow` is `none` (the audit's `radius` and `shadow` lists must be empty);
- for each shared-border owner (`[data-shared-border-cells]`, `[data-shared-border-group]`, `[data-card-grid]`, `[data-card-stack]`, `[data-overview-card-stack]`) with at least two visible cells: computed `row-gap` and `column-gap` are 0, no cell has a margin above 0.5 px, and the nearest neighbour of every cell on the same line (horizontal) or column (vertical) is at distance at most 1.5 px (rects coincide on the seam; the framework's own snapping guarantees whole device pixels);
- every interactive element is at least 48 x 48 CSS px under `pointer: coarse`, and at least 24 px high otherwise (WCAG 2.2 target size);
- text contrast of every text node at least 4.5:1 (3:1 for 18.66 px and larger), computed with `axe-core` (third-party twin) and with our own contrast function; both must agree on pass/fail;
- the intro callout rectangle does not intersect its target's rectangle at any viewport;
- the page never has page-level scrollbars on desktop and tablet (`document.scrollingElement.scrollHeight <= innerHeight`), and every region with overflow is a `[data-slot="scroll-area"]`.
Third-party twin for the geometry: Playwright `locator.boundingBox()` alongside our `getBoundingClientRect` reading; both are asserted equal within 0.5 px, and the shared-border compositor overlay (`svg[data-shared-border-overlay]`) is asserted to contain exactly one line per seam.

### 8.3 Metrics (from `ui/design-metrics.mjs`)
Accent-filled area at most 2 % (settings), title at least 20 px (h1 title chip text), smallest text at least 12.8 px, smallest target 48 px coarse, `h1Count` exactly 1, main width at most `--course-measure` on form pages.

---

## 9. Verification flow for the implementers
1. `repo` targets for the UI package tests (`E/🔘️Radio`, WindowChrome, Toggle, CardGrid) first, then the course tests (`🧪️tests/🧬️idiom` plus the existing areas named in section 10).
2. Dev page on 6061 (coordinator's), screenshots with `ui/design-shots.mjs`, audit with `IDIOM_REPORT=1 node ui/idiom-audit.mjs 375x812,768x1024,1440x900,2560x1440 light` and `dark`; exit code must be 0 without `IDIOM_REPORT`.
3. A work package is done when its files contain none of the section 8.1 violations, its screens pass 8.2, and its tests of the existing areas still pass.

---

## 10. Work packages (disjoint file ownership; WP-0 and WP-F first)

Order: WP-0 (UI additions) and WP-F (test and token purge scaffold) start immediately; WP-A to WP-E start by planning and begin writing as soon as WP-0 lands `E/🔘️Radio` and the `WindowChrome` variant (target 20 minutes). Each WP also deletes every radius, shadow, gap and overflow rule in its own files and the course-specific components section 7.2 lists for them.

| WP | Owns (files) | Delivers |
|---|---|---|
| WP-0 UI additions | `E/🔘️Radio/**` (new), `E/🗂️WindowChrome/🟦️.tsx` (title chip variant only), `E/🔀️Toggle/🟦️.tsx`, `E/🃏️CardStack/🟦️.tsx`, `UI/📖️stories/🎭️radio/**` (new), the additive region of `UI/🎨️styling/🖌️ui/🎨️.css` (one new block `/* course-neutral additions */`), exports in `UI/🎯️targets/⚛️react/🟦️.tsx` and `UI/🎯️targets/⚛️react/📦️packages/🟦️typescript/📥️source/🟦️.ts` | section 7.1 items 1 to 4, their tests and stories; confirms 7.1 item 6 |
| WP-F Idiom test and purge scaffold | `🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/**` (new), `T/ui/idiom-audit.mjs` promotion, `S/🪙️tokens/🎨️.css` (remove radius/shadow tokens, add section 3 tokens), `S/🔤️text-and-glyphs/🎨️.css`, `S/🎞️icon-motion/🎨️.css`, `S/⚖️footer-and-forced-colors/🎨️.css`, `R/🎨️.css` | section 8.1 and 8.2 tests, token layer, forced-colors parity (system colours, borders only) |
| WP-A Shell | `M/📚️app/**`, `M/🚏️navigation/**`, `M/🌐️i18n/**` (section 11 keys), `S/🔝️bars-and-status/🎨️.css`, `M/👥️presence/**`, `M/🐾️pets/**`, `M/🪟️chrome/🔊️announce/**` | Navbar and Footer per 5.2, connection chip and popover 5.3, phone menu popover, pager rails removed, pets confined to the margin, presence as square cells |
| WP-B Controls, settings, dialogs | `S/🎚️controls/🎨️.css`, `M/🪟️chrome/🎚️controls/**`, `M/🎛️preferences/**`, `M/🎚️config/**`, `M/🔓️access/**` | `ToggleGroup`/`Toggle`/`Radio` migration (Segments, ToggleCell, RadioChoice, RadioCards deleted), `Select`/`Field`, `Notice`/`EmptyState`, `UIDialog` wrapper, settings page 6.1 |
| WP-C Overview, cards, pages, clips, assignments | `S/🏠️chrome-and-home/🎨️.css`, `S/🖥️mockups/🎨️.css`, `M/🏠️home/**`, `M/🪟️chrome/🧱️cards/**`, `M/📖️quiz-page/**`, `M/🎬️clips/**`, `M/📝️assignments/**`, `M/🖥️mockup/**`, `M/🪟️chrome/📏️scrollport/**`, `M/🧷️scroll-thumb/**` | `CardGrid`/`CardStack` overview, topic grid and page, quiz page 6.5, clips, assignments, scroll regions on `Scrollable` |
| WP-D Run, results, board, badges | `S/🧩️task-layouts/🎨️.css`, `S/🏁️results/🎨️.css`, `S/🗃️record-tables/🎨️.css`, `S/📊️plots-and-crowd/🎨️.css`, `S/🎚️challenge-keys/🎨️.css`, `S/🤏️drag-and-spider/🎨️.css`, `S/👥️peer-marks/🎨️.css`, `M/▶️run/**`, `M/🧩️task/**`, `M/🏁️results/**`, `M/🏆️leaderboard/**`, `M/🏅️badges/**`, `M/🗂️classification/**`, `M/🃏️matching/**`, `M/↕️sorting/**`, `M/🤏️drag/**`, `M/🕸️radar/**`, `M/📊️plot/**`, `M/🗳️crowd/**`, `M/⛰️challenge/**`, `M/🪟️chrome/🧮️records/**` | run view 6.6, results 6.7, leaderboard 6.8, badges 6.9, tables and plots without radii, shadows or gaps |
| WP-E Introduction, identity, profile | `S/👋️onboarding/🎨️.css`, `M/👋️introduction/**`, `M/🎓️onboarding/**` (if it exists in the tree), `M/🪪️identity/**`, `M/📇️profile/**`, `M/🌍️language-choice/**` | intro 6.13 on `🎓️introduction`, sign-in `UIDialog` 6.10, profile |

Shared files and who owns them: `R/🎨️.css` (WP-F, import order only), `M/🪟️chrome/🟦️.tsx` re-exports (WP-B, adds nothing without the other WPs' request in the ticket), i18n bundles (WP-A only; other WPs ask by adding the key to section 11's table in their own section of this ticket and WP-A adds it within one step), `UI/**` (WP-0 only; any other WP needing an additive change appends a request line to `T/ui/ui-requests.md` and WP-0 implements it).

Integration agent: keeps typecheck, i18n and tests green in the live tree; it must not restyle. Visual markup is owned by the WP that owns the file.

---

## 11. New and changed strings (both languages; German informal, "du")

Added by WP-A in Step 0 to `M/🌐️i18n/🔡️german-bundle/🟦️.ts` and `M/🌐️i18n/🔠️english-bundle/🟦️.ts` under the existing namespaces (`course.<module>.<key>`):

| Key | Deutsch | English |
|---|---|---|
| `course.brand.short` | A&T | A&T |
| `course.home.caption` | Quizze, Übungen und Lernclips zu Energie, parametrischem Entwerfen, Grasshopper, Excel, BIM und Optimierung. | Quizzes, exercises and clips on energy, parametric design, Grasshopper, Excel, BIM and optimisation. |
| `course.home.allTopics` | Alle {{count}} Themen | All {{count}} topics |
| `course.home.soon` | Bald verfügbar | Coming soon |
| `course.home.nextPage` | Weiter: {{title}} | Next: {{title}} |
| `course.home.previousPage` | Zurück: {{title}} | Previous: {{title}} |
| `course.pager.previous` | Vorherige Seite: {{title}} | Previous page: {{title}} |
| `course.pager.next` | Nächste Seite: {{title}} | Next page: {{title}} |
| `course.nav.more` | Mehr | More |
| `course.nav.languageMenu` | Sprache wählen | Choose language |
| `course.connection.chip.saved` | Gespeichert | Saved |
| `course.connection.chip.saving` | Speichert … | Saving … |
| `course.connection.chip.connecting` | Verbinde … | Connecting … |
| `course.connection.chip.offline` | Offline | Offline |
| `course.connection.chip.local` | Lokal gesichert | Saved locally |
| `course.connection.details` | Verbindungsstatus | Connection status |
| `course.connection.retry` | Erneut verbinden | Reconnect |
| `course.connection.lastSync` | Zuletzt synchronisiert {{time}} | Last synced {{time}} |
| `course.connection.waiting` | Noch zu senden: {{waiting}} | Still to send: {{waiting}} |
| `course.preferences.caption` | Gilt nur auf diesem Gerät und wird in deinem Browser gespeichert. | Applies to this device only and is stored in your browser. |
| `course.preferences.groupAppearance` | Darstellung | Appearance |
| `course.preferences.groupPets` | Tierchen | Pets |
| `course.preferences.groupCollaboration` | Zusammenarbeit | Collaboration |
| `course.preferences.groupMotion` | Bewegung | Motion |
| `course.preferences.deviceHint` | Layout dieses Geräts: Desktop (Raster) oder Tablet (große Ziele). Standard ist die Wahl, die zu deinem Bildschirm passt. | Layout of this device: desktop (grid) or tablet (large targets). The default fits your screen. |
| `course.preferences.othersNeverHint` | Du siehst nie, was andere geantwortet haben. | You never see what others answered. |
| `course.preferences.othersSubmittedHint` | Du siehst die Antworten der anderen, sobald du das Quiz abgegeben hast. | You see the others' answers once you have submitted the quiz. |
| `course.preferences.othersAlwaysHint` | Du siehst die Antworten der anderen sofort. | You see the others' answers right away. |
| `course.preferences.on` / `.off` | An / Aus | On / Off |
| `course.preferences.allSettings` | Alle Einstellungen | All settings |
| `course.quiz.best` | Bestes Ergebnis {{percent}} % ({{challenge}}) | Best result {{percent}} % ({{challenge}}) |
| `course.quiz.summaryCounts` | {{tasks}} Aufgaben · {{state}} | {{tasks}} tasks · {{state}} |
| `course.run.previousTask` / `.nextTask` | Vorherige Aufgabe / Nächste Aufgabe | Previous task / Next task |
| `course.run.answered` / `.open` | Beantwortet / Offen | Answered / Open |
| `course.results.score` | Deine Wertung | Your score |
| `course.results.you` | Du | You |
| `course.board.topic` | Thema | Topic |
| `course.board.details` | Details | Details |
| `course.board.toQuizzes` | Zu den Quizzen | To the quizzes |
| `course.badges.earnedOn` | Erhalten am {{date}} | Earned on {{date}} |
| `course.identity.recommended` | Empfohlen | Recommended |
| `course.identity.anonymousHint` | Kurzer Code, Fortschritt nur auf diesem Gerät. | Short code, progress on this device only. |
| `course.identity.signOut` / `.switch` | Abmelden / Identität wechseln | Sign out / Switch identity |
| `course.introduction.progress` | Schritt {{current}} von {{total}} | Step {{current}} of {{total}} |
| `course.access.lockedPage` | Dieses Thema ist ab {{date}} freigeschaltet. | This topic opens on {{date}}. |

---


---

## WP-0 done

Landed in `🖱️ui` (additive, other products unchanged): `E/🔘️Radio` (`Radio`, `RadioGroup`, native square-mark radios, APG keyboard, tests incl. `keyboard.cases.json` with a user-event twin), `WindowChrome`/`OverviewCard` `chipSize="prominent"` (`data-chip-size`, title text `--chip-prominent-size`, chip row 1.9x), `Toggle` `description` and `stateWord`, `CardGrid` `rows="auto"` and `align="start"`, and new React `Progress`, `StatCell`, `Divider`. The slim entry `@semio-tech/ui-react/chrome` re-exports every control the course needs. 7.1 item 5 (touch minimum): `--layout-touch-min` is already read by bands and by the new cells; the course raises it to 3rem on its own scope. Item 6: `StatusChip`'s dot has no radius class; the 8.2 geometry check decides. CSS lives in the block `course-neutral additions` of `UI/🎨️styling/🖌️ui/🎨️.css`; stories `🎭️radio`, Toggle `Cell`, OverviewCard `ProminentTitle` and `GridRowsAuto`. Also fixed: `OverviewCardAction` lost its `min-height: var(--chip-row-height)`. Remaining UI suite failures (19: Layout, Tree text-flow, owned-locale shell) do not involve these elements.

## WP-F done

Test: `🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/` (`🧬️idiom.cases.json` + schema, `🧮️lint.ts`, `🟦️.test.ts` static, `📐️audit.mjs` + `🏃️run.mjs` browser side, `🌐️browser.test.ts`, `📋️report.ts`, `🎚️config/🟦️.ts` registered in `📦️packages/🟦️typescript/📋️project.json` of `@semio-tech/course`). Static twins: postcss, the TypeScript compiler, Stylelint; browser twins: Playwright `boundingBox`, axe-core. `T/ui/idiom-audit.mjs` now only calls the test's runner (same numbers).

How to run (paths relative to the repository root, `P` = `🧰️framework/🛍️products/📚️course/📦️packages/🟦️typescript`):
- Static: `sh T/🗑️generated/gate/vt.sh $P ../../🧪️tests/🧬️idiom/🎚️config/🟦️.ts` (per-file counts: `bun 🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/📋️report.ts`).
- Browser (dev page 6061, never started by the test): `IDIOM_BROWSER=1` plus the same command; narrow with `IDIOM_VIEWPORTS=1440x900 IDIOM_SCHEMES=light IDIOM_SCREENS=,prefs`; or `node T/ui/idiom-audit.mjs 375x812,1440x900 light` (JSON per screen and per intro step, `IDIOM_REPORT=1` for exit 0).
- `stylelint` and `axe-core` are declared in the root `package.json` but not installed yet: the Stylelint and axe cases fail until `repo dependencies sync` (and `bun.lock` is locked).

Tokens: `--course-radius*`, `--course-shadow*`, `--course-shadow-color`, `--course-gap`, `-section-gap`, `-group-gap`, `-label-gap`, `-control-gap`, `-switch-*` and `-veil-blur` are removed from `S/🪙️tokens/🎨️.css` and `🧬️schema/🎨️design-tokens/🔣️.json`; added `--course-title-size`, `-section-size`, `-body-size`, `-meta-size`, `-touch` (3rem under coarse or below 1024), `-measure` (72ch), `-measure-form`, `-measure-table`, `-tile-min`, `-pad`. Root size now 16 px at 1920 and 20 px at 2560. Footer section lost its fill, gap, radius and scroll; forced-colours: outlines for selected/current page/expanded/active, dashed for invalid (pressed, current task and drag label keep the fills pinned by `🌗️contrast-states`).

Baseline (live tree at 06:30, 4 viewports x 2 schemes x 10 screens):
- Static CSS: 12 violations: `S/👥️peer-marks` filter 1; `S/📊️plots-and-crowd` gap 1; `S/🖥️mockups` weight 5, overflow 1, shadow 1, radius 3. TSX: 0. Site layers: 0.
- Browser: radius 0, shadow 0, gap 0, contrast 0 (our function; axe pending install). Open: 768 overview and clips scroll outside a `Scrollable` (`pointer-events-auto` root 768x1110, clips 768x3474); 1440 and 2560 board: 8 `toggle-group-item` 20 px high (< 24) and clips root overflow (1440x2218, 2560x2731); 768 overview boundingBox mismatches (13 cells wrapping in a row; re-measure after settle); 375 introduction step 6 callout overlaps its target by 123 px2.

## WP-B idiom done

Controls, settings, dialogs, access gate (`S/🎚️controls`, `M/🪟️chrome/🎚️controls`, `M/🎛️preferences`, `M/🔓️access`): `Segments`, `ToggleCell`, `RadioChoice`, `RadioCards` deleted; `BodyButton` is the framework `ButtonGroup` cell (variants as `data-variant`), `Notice`/`EmptyState`/`ProblemNote` are `SharedBorderRow` frames of cells (tone in ink, danger border), `Dialog` is one frame on the dialog surface (title row, `Scrollable` body, footer cells; edge to edge on phones), `LanguageSwitch` and all settings choices are `ToggleGroup` radio cells, yes-or-no settings are `Toggle` cells with state word and second line, "Antworten der anderen" is a `RadioGroup`. Settings is one `OverviewCard` frame (prominent h1 chip, caption cell, four group cells), centred, 44 rem cap, one fold (label above control below 768). Selected = active border plus 10 % tint (accent area 0.03 %). The sheet has no radius, shadow, gap, overflow or colour literal. `idiom-audit.mjs` prefs: zero radius, shadow, gap, target, scroll and contrast findings at 375, 768, 1440, 2560 light and dark; idiom lint: zero violations in these files. Leaderboard period choice and the challenge chooser were moved to `ToggleGroup`/`RadioGroup` (two small edits in WP-D files, needed because the old components are gone). Not visually reviewed: the dialog and `LanguageChoice` (proctor offline, no trigger); covered by unit tests only.

---

## WP-D idiom done

Run, task layouts (classification, sorting, matching), results, leaderboard, badges, records and crowd door are frames of cells on one shared hairline (`SharedBorderRow`, `Progress`, `StatCell`, `Scrollable`, `CardGrid`, `OverviewCard`, `Zone`); no radius, shadow, gap or foreign overflow remains in the WP-D styles. The run screen's h1 is the quiz name (prominent), the task title is its h2. Records fold inside their `Scrollable`. `ChallengeChooser` is a flush, unframed `RadioGroup` (R7; medium's icon is no longer a check).

Verified: typecheck clean; idiom static lint has no violation in `course-css` or `course-tsx` (the remaining failures are the Stylelint twins, which need `repo dependencies sync`); tests green for results, leaderboards, learner-pages, task-keyboard, challenge, navigation, adaptive-layout, crowd-client (except the quiz-page "learning now" test, which asserts the reserved invisible place that WP-C's `hidden` cell dropped). `touch-and-large-screens` (2) asserts CSS rules that WP-A's chrome stylesheet no longer has.

Browser: played physics at 1440, 768 and 375 (light and dark) to results; fixed the overlay-padding bug that skewed hairlines in `Zone`s, stacked icons in item rows, sticky rows under the footer band, the badges lead growing, and the results hero. Not re-verified after the last CSS edits: heating/grasshopper, 2560, `IDIOM_BROWSER=1` (the dev page on 6061 stopped answering).

## Pets in the idiom layout

Decision record of the pets re-plan (round 14 follow-up, pet-walk specs). Supersedes the pets lines of 5.3 and of the section 10 WP-A row ("pets confined to the margin").

**Cause of the 12 red specs.** The pets stand on the footer line only, and the lane above it was reserved only at the end of a scroller (`--course-clear-bottom: band + 3.5rem` as bottom padding of the page frames). At the top of every page, the settings page included, text and controls covered the strip, so no pet found ground, "Play with the pets" never appeared and every spec that needs a pet on stage failed. The old behaviours (ladder, rope, circling at a card, task-row lift) additionally needed the edges of cards, chips and rows, which the idiom removed.

**Plan.**

1. One floor: the footer's top hairline (`COURSE_PET_SURFACES = ".course-app > footer"`). Pets stand and walk there on every screen, the settings included.
2. A permanent lane above that floor (`usePetsLane`, `data-pets-lane` on the client root): while the site has pets, the learner's choice is not `off` (after the power module's hold) and the device does not force colours, the main area ends above the footer by `--course-pets-lane` (4 rem; 3.25 rem under 768 px, where pets are drawn at 0.8 and the tallest species is 46 px). It is the base surface and holds nothing but pets: no text, no control, no sticky bar can enter it, so a pet never covers content by construction. Both shells (glass bands at 768 and up, opaque bars below) use the same rule: `#course-main` gets `margin-block-end: var(--course-pets-lane)` and `--course-clear-bottom` is 0 (the old end-of-scroll padding rule is gone; `ScrollThumb` reads `--course-clear-bottom` instead of the band).
3. The lane is reserved from the first paint on, from the learner's wish and not from the arrival of the layer, so nothing shifts when the deferred layer arrives (no layout shift); the layer itself still starts after load plus quiet (`whenIdle`, 1.5 s quiet, 12 s ceiling), `off` loads nothing and gives the strip back (footer switch, settings), a forced-colours device or a site without pets keeps no lane, reduced motion changes nothing (the learner's choice holds), `still` stands motionless, a run is quiet (`quiet`) and keeps the lane so the pets rest where they stand.
4. Per-frame cost is unchanged: one perch means the survey sees one surface and no card edges, ladders or ropes, and the lane is two CSS declarations, no script after the first render.

**Perches considered for the old behaviours, and what became of them.**

| Behaviour | Candidate perch | Verdict |
|---|---|---|
| ladder (lean against a higher edge) | frame or gutter edges of the overview, the top bar's bottom hairline | removed: a pet standing on the bar's hairline would stand on the bar (its body over the navigation); gutter edges hold no element to stand on, and a shelf in the lane would need a lane two pets tall (about 120 px, a tenth of a phone) for a gag |
| rope (hang from a higher edge) | same | removed for the same reason |
| circling | the footer line | kept: the pointer circles a pet on the floor; the circle's lower half crosses the footer, so the spec looks for a free span of the line (`floorSpot`), exactly as before |
| task-row lift (copy of a task pushed out of its place) | none | removed: the copy by definition leaves the page's own box and lies over neighbouring text; pets could not reach a row from the floor either |
| peek above the footer | the lane | is the lane itself: pets stand in it, in the open, never over content |

**Removed cleanly (greenfield, no leftovers).** Course glue: `petProp`, `PetTopic`, `usePetTopic`, `COURSE_PET_PROPS`, the layer's `props` and `mischief`, `data-pet-prop` on quiz-page tasks, run and results items, classification, matching and sorting rows, the stealable title wrapper and `data-pet-topic` and the `topic` prop of `CourseCard`, the preference `petsMischief` (reader, panel toggle, i18n keys `course.preferences.petsMischief` in en and de, presence preferences wire: `🧬️schema` TS and JSON schema, `presence-wire/🦀️.rs`, 14 fixture uses and the two invalid-value cases of `🧫️fixtures/👥️presentation`), the fixture `🐾️pet-contexts/📋️task-topics`. Settings keep one switch ("Pets react to clicks and can be picked up") and the "Play with the pets" group. Species keep their authored gear (ladder, grapple): data of the ensemble, inert while the floor is the only perch. Not run: cargo (the Rust field removal is a one-line deletion of an optional field; the prebuilt proctor still accepts what the client no longer sends).

**Tests.** Unit: `pets-on-stage/client` (lane while pets show, kept before they arrive, given back on `off` and absent on a site without pets), `pet-allowances` (one switch, `petsMischief` gone from storage and panel, layer gets neither `mischief` nor `props`; new `🔸️hand-and-lane` replaces `hand-topics`: grips and drop zones stay the hand's, one perch and three keepouts, no element carries a pet mark on overview, quiz page, run, results), `pet-companions` (layer props), `controls` (toggle count). End-to-end `pet-walk`: the ladder, rope and two lift specs are removed with their kit code (`ROPE_*`, `MISCHIEF_*`, card-edge selectors, `ladderFeet`); `mischief-ladder-and-phone` became `📱️phone-pets` (phone spec only); new spec "pets stand on the footer line of every page, the settings included, in a lane that holds nothing else" at 390, 1024 and 1440 (a pet on quizzes, board, badges and prefs, lane at least 48 px, `misplaced` empty, no overflow); `misplaced` now checks the footer line as the only edge; `floorSpot` no longer takes card parts.

## Show modes

The hidden URL argument `show` (`?show=normal|peak|everything`) chooses how much of the not yet unlocked course shows. It is never linked, labelled, translated or explained on the website, is read from `location.search`, survives hash navigation and is not persisted. An absent or unknown value is `normal`.

How unlocking works today: only the course `unlocks` map (topic, quiz and `quiz/task` keys, Unix ms, `null` = awaiting schedule; a child needs every ancestor) gates anything, on the client (no server enforces it) and by the clock only; no learner progress gates anything. The build ships every quiz body, every assignment PDF and the clip posters; clips have no hosted address yet except the five energy ones; the topic `ai` has no quiz. Assignments and clips wait for the release of their `topic`.

Decision (pure, in `🔨️modules/👁️views`, TS and Rust twin, one `ShowMode`): `pageVisibility` gives `open`, `locked` or `hidden`; `courseVisibility` lists the ids; `shownCourse` is the course a client lists.

| Mode | Released | Not released |
| --- | --- | --- |
| `normal` | open | hidden: no tile, count, pager chip, overview entry, address (an unknown page) |
| `peak` | open | locked: today's inert preview tile with lock and date |
| `everything` | open | open when the build ships the material, else locked preview (a topic without quizzes, a clip without an address) |

The React target only reads the parameter (`showOf`) and applies `shownCourse` once, at the top of the client, so grids, counts, pager, addresses, profile, leaderboard categories and question lists all derive from what exists. Fewer tiles stay idiomatic: the last tile of a topic or collection grid stretches over the columns left in its row (shared hairlines, no holes; the root overview keeps its spans). Counts follow the "Label: n" convention (no plural forms), so one topic or one exercise reads well. The static first view shows the welcome and an empty home frame without any topic, so it already equals `normal`.

Vectors: `🧪️tests/🧫️fixtures/👁️show-modes/🔣️.json` (course, instant, mode to open and locked ids), read by the TS test and the Rust twin, judged independently with Ajv. Checked at 390, 768, 1024 and 1440 px, light and dark, in all three modes on the dev page.

---

## Idiom regressions (browser acceptance, 2026-12-18)

- Preferences pet-deed button group: the labels of the `course-button` cells wrap to two lines inside a 3.2 px block padding, and the text box of a wrapped label overshoots its line box by about 1.2 px, so the text came within 1 to 3 px of the hairline. Fix: `.course-app .course-button [data-slot="button-group-item"]` keeps half of `--course-pad` above and below and a line height of 1.25 (`🏠️chrome-and-home/🎨️.css`).
- Home tile presence chips (`course-card-peer`, "Anonym ... (du)") had no block padding and sat flush on the bottom hairline of their cell (the "inset 2" of overview/quizzes). Fix: block padding of half of `--course-pad` on the chip (same file). The last-tile grid rule and the opaque bars were not the cause and stay.
- Open, not caused by the idiom: the matching-selects test judges the score with `/\d+[,.]?\d* ?%/`, but the German score is formatted by `Intl` with a no-break space ("37,3 %"), so `scored` is false. The product text is typographically right; the test regex needs `\s` for the space.

### Seam rules (small gaps and double borders)

The idiom browser test measures two more rules on every screen (`🧪️tests/🧬️idiom/📏️seams.mjs`, one pure function run in the page and again on Playwright `boundingBox` rectangles):

- `float`: two boxes that draw a border, a hairline or a fill (cells, chips, frames, bands, buttons, badges, navbar, footer) that face each other, or a box and the inner edge of the drawn box that holds it (minus its border or hairline width), with 0.5 px < distance < `--course-pad` - 0.25 px, nothing between them. They sit flush or a full cell padding apart.
- `double`: two drawn borders or hairlines that are parallel, overlap and lie more than 1.5 px and at most 3 px apart. There is one shared line instead.
- Indicators are not boxes of the frame and are skipped: toggle marks, the bar inside a progress cell (the cell counts), radio and checkbox inputs, histogram marks, avatars. Boxes inside a scroll viewport are only compared with each other.
- Fixes made: the page header is a `SharedBorderRow` whose chip and lead are cells (flush on the navbar line and the page edge, no padding of its own); title chips round their padding and line height to whole pixels; a cell that holds a badge keeps the full cell padding; an inline-text `ToggleGroup` item grows to fill its shell; the board topic scroller and select fill their cell; on a phone the connection cell absorbs the free space of the navbar instead of a gap spacer; the last cell of a tile takes the height the grid gives it.
- Root cause of the sub-pixel family: `measureWindowFrameMetrics` (WindowChrome) snapped the clearance to whole pixels but left the cap and chip heights fractional, so the first and last cell sat 0.6 to 0.9 px off the cap and the footer chips. The chip and cap depths are now the exact heights, and the tile, the settings panel and the badge tile let their last cell fill the body, so cap, cells and footer share one line. The title chip of a tile fills its row, a tag on glass mixes its muted ink a fifth towards the foreground (AA in dark), and popover, dialog, menu and select content use the same padded cell rule as the page.
- Test hardening: popover states (`geometry.states`) are audited with their floating content as its own layer, an element clipped to a 0 px box is not drawn, a twin mismatch is re-read after the layout settled (up to twice), and a matching-selects replay accepts the learner's `Nochmal` button besides `Starten`.

### States swept with the seam rules (2026-12-18, second round)

The idiom browser run now audits, besides the screens, `geometry.states` (the status popover on overview and prefs, the phone "Mehr" menu, the phone roster popover, the privacy dialog) and `geometry.journeys` (per quiz of physics, ventilation, heating, demand and parametric-design at the easy level: every task as it shows, the submit confirmation and the results). The task kinds of the course are classification, sorting and matching. Floating content (popover, dialog, menu, select content) is its own layer for the float and double rules; a collapsed `details` hides what it holds from them.

Fixes: a dialog's footer action is a cell (cell padding beside its label); a bar cell keeps the touch size of the course also inside a popover (`--course-touch` is set on `.course-popover`); the submit confirmation is a frameless `SharedBorderRow` of cells (caption, title, list), no padded body with gaps; the figures of the results are flush with the frame (the table's header line runs from edge to edge, its text and the other figure parts keep the cell padding, a plot column is wide enough for its label: `3.5em + 2 pad`); the page chip fills a wrapped header on the phone; a status in a title chip wraps and keeps the cell padding; the last cell of the settings panel fills the panel's body like a tile's.

Pet perches are data (`🧬️schema/🪵️pet-perches/🔣️.json`): the floor (the footer line), the keep-outs, the controls and the layouts (phone, tablet, desktop) with the lane each keeps clear; `COURSE_PET_SURFACES`, `COURSE_PET_KEEPOUTS`, `COURSE_PET_CONTROLS` and `COURSE_PET_LAYOUTS` are read from it and `🧪️tests/🪵️pet-perches` holds the layouts to a gapless partition of the widths and to the lanes of the footer styles.

Audit refinements of this round: a sticky or fixed bar (the run's action bar) is a layer of its own for the float and double rules, because it overlays scrolled content by design; text cut by the edge of a horizontally scrolling region (the plot tables of the results) is not judged for inset, since it is reached by scrolling. Plot tables are never narrower than their columns (`3.5em + 2 pad` each), so they scroll instead of squeezing labels; a status in a tile keeps its width (`min-content`) and the cell padding. The card content of every card is a column that fills the card, so the last cell of a tile fills it.

Pet-walk (Playwright project `pets`, 23 specs, one at a time against the dev stack): all green. `🪜️mischief-ladder-and-phone` is deleted (ladder, rope, lifted task row and a second phone test, all removed layout, and not in the project's `testMatch`); the topic-cast spec visits only topics that have quizzes (`ai` has no page yet).


## Pets and the away lane (2026-12-19)

Since cursors cross devices, a peer whose cursor anchor is not on this screen shows as a name in the away lane along the bottom edge (`data-edge="away"`) instead of hiding. `peerGlances` (`🐾️pets/🎪️stage`) skips those marks, so pets only glance at cursors that point somewhere on this screen. The `🐾️pet-companions` layer test asserts both (22/22). The full course React suite passed in 10 chunks: 1258 of 1258 (`probe/react-chunks.sh`). tsc: 0 errors.
