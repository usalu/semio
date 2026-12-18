# Integration report (architecture course redesign, seams of WP-A to WP-E)

Scope was cut mid-run by the coordinator: a semio-idiom visual rework is coming (shared borders, sharp corners, no shadows, compact), so tests that assert the current visual markup or CSS are listed as pending, not adapted.

## Done

| Item | File | Result |
| --- | --- | --- |
| Typecheck `BarPopover` custom properties | `R/🔨️modules/📚️app/📌️popover/🟦️.tsx` | cast like the rest of the code base (`["--x" as string]`); R typecheck exit 0 |
| Site typecheck | site package | 0 errors in course/site files; 94 errors only in `🦑️repo`, `🏃️process`, `📁️filesystem` library files of other teams, not fixed |
| Root exports | `R/🟦️.tsx` | added `ToggleCell`, `RadioChoice`, `RadioCards`, `Notice`, `EmptyState`, `Aside`, `Block`, `Rows`, `Tag`, `Meter`, types `ButtonVariant`, `NoticeTone`; dropped `COURSE_PET_OPEN` |
| Unused i18n keys | en + de bundles | removed 28 keys from both (`home.explore/best/cards/openPage/pagePicker/neighbour*`, `run.previous/next/answered/open`, `leaderboard.you/category`, `results.points/taskScoreShort`, `preferences.allSettings`, `identity.confirmTitle/stepChoose`, `assignments.open`, `clips.playPoster/notes`, `home.clipsSoonSummary/moreTopics`, `learner.notPlayed/openProfile/signedOutLead`); both bundles 507 keys |
| `topCaption` | both bundles | top 3 text |
| `PENDING_KEYS` | `🧪️tests/🗣️translation-completeness` | set and mechanism removed entirely; the used/registered check is now strict; 14 of 14 pass |
| Pets stage | `R/🔨️modules/🐾️pets/🎪️stage` | real defect: surfaces still named WindowChrome frames/chips that no card has any more, so pets had no foothold; now `COURSE_PET_SURFACES` = footer line only (spec 5.3: never over text or controls), keepouts/controls reduced, `COURSE_PET_OPEN` and the layer `open` prop removed; tests `pet-companions/layer`, `pets-on-stage/client`, `pet-allowances/hand-topics` rewritten to it (quiz tiles on the quizzes page, `[data-block=course-tasks]`) |
| Root scale test | `🧪️tests/👆️touch-and-large-screens` | regex to the new token formula (from 1920 px, 0.833333vw) |
| Sign-in flow in tests | `🧪️tests/🌍️language-choice`, new helper `signIn` in `🧰️learner-journey-kit`, used by deputy and journey tests | tile radio card, Continue, dialog steps, Sign in |
| Course h1 | deputy / journey tests | sr-only "Kurs"/"Course" h1 is gone by design; tests expect the course title |
| Dead CSS | `S/🔝️bars-and-status/🎨️.css` | WP-A's `.course-chip` pill rule removed (WP-D owns it in task-layouts) |
| UI vitest include | `🖱️ui/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts` | `coachmark.test.ts` registered; with docking and the Introduction suite 63 of 63 pass |
| Locked deep link | `useAddress` / `🔓️access` | already opens the locked page (WP-C); access suite green |

## Pending the semio-idiom rework (not adapted, listed)

- `🏠️home-grid` leaderboard numeric cells (WP-D page table not `.course-nowrap`); `📇️learner-pages` 2 badge tests (tile region "Badges", earned icon markup)
- `📐️adaptive-layout` (+ fixture `.course-chip` row, tier table): rewrite vectors after the rework, keep the coverage
- `🚏️navigation` ("Quiz heating" h1 after Resume: run header markup), `🚶️journey-and-tabs` (connection sentence now only in the status popover, phone wrap CSS regex on tokens, "no passwords" copy now at the enter step), `🧩️deputy-and-contract` (same connection sentence, quiz/run h1 names), `📚️course-shell` (4: pointer-events on footer actions, h1 names)
- `.course-app { --layout-touch-min }` (needs the tokens JSON), `PetsSwitch` (still a checkbox label; spec: icon button with `aria-pressed`, then the pet tests query that role), README row for the pets switch, stale `data-layered-*` CSS (`[data-layered-veil]`, `[data-layered-overview-button]`, `[data-layered-neighbour]` in touch rule) and the swipe wording in `COURSE_PET_CONTROLS` history
- Other failures not from this work: 21 in `🖱️ui` (OverviewCard chip-row height token, Layout canvas, Tree, owned-locale suite) in a tree others are editing; 1 site `local-stack` (Vite CLI per runtime)

## Final counts

- Course React target: 1186 passed, 22 failed of 1208 (21 pending-rework above plus one timing flake in `identity-step`, "about 35 s" vs 36 s; green on the earlier run)
- Site: 928 passed, 1 failed of 929 (`local-stack`, infrastructure)
- `🖱️ui` react: 1820 passed, 21 failed, 2 skipped of 1843 (Introduction, coachmark and WindowChrome suites green)
- Not run: course TS core (untouched), `repo test-file` onboarding adapter, cargo.

## WP-A shell (idiom edition)

Green: course-shell, navigation, live-regions, language-choice, controls, privacy-notice footer test, deputy-and-contract (26/27), journey-and-tabs (connection tests, language switch). `openConnection(user)` in the journey kit opens the status popover; the sentence now lives in the popover and the polite announcer, the chip carries `aria-label="Connection: <chip>. <sentence>"`.
Still red, not WP-A: deputy `[data-board-local]` (WP-D leaderboard), journey "lets long texts wrap" (stylesheet regexp on WP-F tokens), journey presence cursor in `[data-layered-pane="board"]` (stale layered markup, WP-D/E), journey "no passwords" sign-in text (WP-E), privacy dialog `overflow-y-auto` backdrop (WP-0/B dialog), pets/pets-on-stage `group "Pets"` (WP-B ToggleGroup now role radio group).
Removed: `BodyButton` `row`/`cell` props (always a cell; all call sites stripped), `course-dock-host`, stale layered CSS, `mx-auto` on the language card, app `popover` folder.
