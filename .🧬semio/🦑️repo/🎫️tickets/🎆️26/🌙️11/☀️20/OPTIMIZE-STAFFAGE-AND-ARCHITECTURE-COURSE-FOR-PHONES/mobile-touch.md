# 👆️ Mobile touch: dragging, tap path, dock and controls

## Decisions

- Decisions are pure functions in `🔨️modules/🤏️drag/🧮️decisions` and `🔨️modules/🧩️task/🧮️reveal`, with vectors in `🧪️tests/🤏️touch-decisions`.
- One threshold per pointer type (finger 8 px, mouse 4 px). A still press and release stays a tap.
- A finger aims with the lifted copy, and with itself while over the dock. No page scrolling over the dock.
- Only ancestors that scroll and the page are scrolled, never a shell that only clips.
- While an item is carried on a small screen, the run head and task actions are unpinned. The dock is capped at `min(35dvh, 14rem)` and scrolls. The band is at least 96 px.
- Dock places use `data-course-dock`, so `data-course-drop` locators stay unique.
- Touching 44 px controls keep the shared hairline as their divider.

## Open

- `🎓️teaching/🏛️architecture/📚️course/🎭️e2e/🚶️learner` `touchAssignClassification` puts the finger on the target bin. The lifted copy now aims above the finger, so move the finger lower by the distance between finger and ghost centre.
- Presence marks a drag only when it starts on the grip (`👥️presence`, not owned here).

## Not verified

No test suite has run on the changed code (the local queue never granted memory; the fleet runs them). No typecheck: only an esbuild syntax pass. Nothing of the tasks was seen in the browser (dev server down). Touch behaviour needs a real iOS and Android device.
