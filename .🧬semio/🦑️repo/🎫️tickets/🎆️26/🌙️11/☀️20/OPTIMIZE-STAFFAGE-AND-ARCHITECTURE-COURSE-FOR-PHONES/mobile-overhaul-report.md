# Course site on phones: result (2026-12-24)

Details: `mobile-shell.md`, `mobile-pages.md`, `mobile-tables.md`, `mobile-touch.md`, `mobile-pets.md`; reviews: `mobile-shell-review.md`, `mobile-touch-review.md`.

## Result
- Header and footer leave on scrolling down and return on scrolling up. Content: 82 % of a 375x812 screen before, 88 % at rest, 100 % while scrolling.
- Edges of scrollers fade where content continues.
- Leaderboard on a phone: rank, name, total, badges (60/155/72/88 px at 375 px), no sideways scroll; a tap on a name opens the rest.
- Items are carried from the grip at once or from anywhere after a still press; a tray of large targets appears; near misses land; tap-then-tap works.

## Found only with real touch input or live data, and fixed
- Page jumped about 350 px when a drag began and edge scrolling stuck: the focus helper scrolled to the tapped step. It now follows keyboard focus only and never while an item is carried.
- Chrome hands a finger near a dropdown to that dropdown, so presses and taps on an item's text were lost. The point first touched decides now.
- A leaderboard with many rows made the page 12,280 px tall, so the footer was out of reach and the bars never left.
- No target tray in landscape; a near miss inside the tray landed nowhere; answer figures overflowed on a 768 px tablet; a locked topic's address opened the start page.

- Hairlines were painted at level 40, above the fading edges and everything pinned, so they ran through titles and buttons and never faded. Named layers (`--course-layer-*`) now lie above them.
- Card titles squeezed by a long note; the top bar scrolled sideways at 320 px without a connection.

## Tests (production build, local course backend, Chromium)
- End to end: phone 30 of 30 (real touch input, 320, 375, 430 px and landscape, English and German), layout 4 of 4, pets on phones and footer line 7 of 7, desktop 45 of 45. The desktop leaderboard spec needs a fresh database: it failed once after many runs and passed twice on a new one.
- Release build with a backend the specs stop, freeze and restart (`site-rehearsal.ts`): boot, presence, connection shortage and server faults 12 of 12, server away 2 of 2 on a fresh database (one failed when other specs had filled the top three), crowd at reduced size (3 phone-sized browsers and 30 protocol learners, 63 runs, 2 kills, 1 freeze), reconnect at reduced size (3 learners, 6 restarts).
- Safari's engine (the system's WebKit, driven by `course-webkit.swift` with `course-webkit-steps.json`; pointer events are synthetic): bars leave and return, no sideways overflow on nine pages at 320 px and in landscape, grip, long press, near miss, cancel and sorting all land right without a page jump.
- Unit: course React 1382, site 995, pets 1166, all pass. No type errors in course files.
- Light stack for these specs: `course-static-stack.mjs`.

## Not verified
- A real finger on an iPhone or an Android phone.
- Pets specs outside phones and the footer line; crowd and reconnect specs at full size (24 browsers and 76 protocol learners; 10 learners and 16 restarts).

## Outside the course
- Seven missing workspace dependencies added to the drawing plugin's `Cargo.toml`; styling tokens regenerated after another session's change had broken the build.
- The site graph test no longer counts `import.meta.vitest` blocks as production imports.
- Blockers reported: g1-m02-320 (test-file refusal), g1-m02-321 (idle services reserve 1 GB each).
