# Mobile shell

## Contracts

- `.course-app[data-bars="shown"|"hidden"]`: bars state (`📚️app/🫥️bars`). Phone layout = `(max-width: 767px), (pointer: coarse) and (max-height: 499px)`.
- `data-scroll-edge-x` / `data-scroll-edge-y` = `none|start|end|both` (`bindScrollEdges`, `watchScrollEdges`, `scrollEdge` in `🪟️chrome/📏️scrollport`). The shell binds `.course-page-scroll`, `.course-home-grid`, dialog bodies and `[data-course-scroll-fade]` by itself.
- On phones main runs beneath both bars. `--course-clear-top/bottom` follow the bars (safe area while hidden); `--course-rest-top/bottom` are the constant scroller paddings. Stick to `--course-clear-*`, never to `0`.

## Measured at 375x812 (German, pets on)

- Before: main 664 px = 81.8 % (bars 96, pets lane 52).
- After: main runs the whole 812 px; at rest 716 px unobstructed (88.2 %, pets overlap the bottom 52 px), scrolling down 812 px (100 %).

## Decisions

- A connection alert shows the bars when it starts; it does not pin them (a lasting offline state would otherwise never give the room back).
- Pets keep `--course-pets-lane` as their planning height and reserve no lane on phones; they leave with the bars and stay out of the introduction and dialogs.
- Page frames on phones render without window chrome: one page scroller, title and pager scroll with the content.

## Open

- `🧩️task-layouts` sets `.course-task-nav { inset-block-end: 0 }` on phones; the shell overrides it with `--course-clear-bottom`. The owner can delete the old rule.
- Pets may stand over sticky bottom actions of a task.

## After the coordinator's audits

- Phone "Mehr" menu: back, forward and up with their destinations, imprint and privacy policy.
- Safe areas: bars already pad and are part of `--course-band-*`; page scrollers, alert notes, dialogs and popovers now inset at the sides, dialogs at the bottom.
- `introduction`, `identity`, `preferences`, `assignments`, `legal`, onboarding styles are owned by `pages`. Already edited there or for them: welcome coachmark fills the room between the bands (`👋️onboarding`), even option grids and full-height wide dialog (`🏠️chrome-and-home`).
- Pets on phones reserve no lane (`reserved: false` in the perches data); tablet and desktop unchanged. The stage keeps pets off controls by its own keep-outs.
- The bars decision has no second-implementation oracle: an SQL mirror of the same rules was not independent. The fixture journeys pin it.
