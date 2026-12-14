# 🎭️ Houses in the Five Rendition Styles: Modeller Brief (2026-12-12)

Second wave of `design.md` ("Styles"): each of the 8 houses gets one handcrafted rendition per style (goofy, aquarell, manga, futuristic, retro), one lane per style.

Canon: `T2/🧑‍🎨️rollout-brief.md` with `T2` = `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES`, and every document it lists under Canon. All its Rules apply (handcrafted, one figure, every scale, rig, envelope, palette, valid, never touch realistic files, registries, manifest or other styles). Differences for this wave:

- No `queue.py`: your lane owns all 8 houses of its style. Output `S/🗂️catalog/🏠️houses/<slug>/🎭️styles/<style>/🔣️.json`, scripts `T2/🧰️<style>/<slug>.py`, report `H/reports/styles-<style>.md` (per house and scale: 2D shape count, 3D solid count, envelope, silhouette deviation, open issues).
- Order: garden-veranda-house, twin-cantilever-house, street-court-house (their realistic model is final), then slope-cantilever-house, courtyard-pool-house, corner-football-house, hillside-badminton-house, stacked-box-house. The last five are still being corrected in details: re-read the realistic file right before you start one, and re-check envelope and silhouette against the published file at the end.
- Architecture first: cantilever, tiny bridge-wall windows, glass front with loggia and glass railing, the single curved colourful pipe, the pool, veranda, swing or sports field and the terrain must stay recognisable in every style at 1:50, 1:100 and 1:200, and as a silhouette at 1:500. Reference renditions besides the approval set: the style's `components` (cantilever-balcony, spiral-stair) and vegetation.
- Drawings: elevation, front and plan per scale as the style schema asks. Moving parts (swing, sliding doors, water) stay bound to their bones.
- Memory: previews and checks one at a time under `repo capacity run` with the least memory that works. The Mac has 16 GB and is shared by several lanes.
- The coordinator adds the manifest rows after the review. Never close a ticket.

## Lessons of this wave

- **Paint order of L-shaped and set-back parts (2D):** sorting parts by their nearest corner draws an L-shaped core over the panes of a facade set back behind a wing (futuristic garden-veranda-house, 1:50 and 1:100; validators clean, visible only in the PNG). Draw a part after every part it actually hides in that view. Look for missing panes in elevation and front of every house with a wing or a recess.
- **Memory:** one house, one scale, validators plus PNG peaks at about 423 MB (1:500, 20 px per metre). Measure and request that plus about 30 %; one scale per process.
- **Silhouette:** compare like with like, terrain and water excluded on both sides or included on both. For houses the number that counts is `site` (terrain and water on both sides, limit 5 %). With the terrain left out on both sides the cellar, plinth and pool shell of the 3D body lie under the lawn that the 2D view draws in front of them, so that number measures the buried part; report it, and name the buried part when it exceeds 5 %. Any other cause is a fault to fix.
- A house is done only with engine validators clean, one pose and one clip checked, and the engine PNG of every scale looked at.
- **Realistic files republished today**, re-read them and re-check your rendition before reporting a house done: courtyard-pool-house and slope-cantilever-house (18:24; slope has 14 tiny windows per bridge wall at every scale), corner-football-house (19:14; the coping ends at the ends of the glass railing plate at the nose, only the thin plate runs along the nose). stacked-box-house and hillside-badminton-house are still to come.

## Acceptance (coordinator)

1. Schema check run, engine validators clean at every scale, one pose and one clip clean.
2. The per-scale generalisation follows `🎚️<style>-scale-rules.md`; details below the printable size are merged or dropped, every remaining excess is justified in `decisions` and in the report.
3. One contact sheet per house (1:50 elevation, front, plan, axonometric, plus 1:200 and 1:500 elevation, at most 1600 px wide) in `H/🗑️generated/review/<style>/<slug>.png`. The coordinator looks at them, then registers the style in the manifest.

### Generalisation ceiling for houses (all five styles)

Target: the ladder in `🎚️<style>-scale-rules.md`. Ceiling against the 1:50 sheet of the same style, for solids and for shapes per view: 75 % at 1:100, 60 % at 1:200, 40 % at 1:500. Between target and ceiling: give the reason in `decisions`. Above the ceiling: make real cuts by hand (treads, mullions, door leaves, thin edges, terrain parts, merged window rows); never pad 1:50 to improve the ratio. The only exception is a part that moves on its own bone or carries the recognisable architecture, named one by one in the report.

A rendition counts as published only when its file is in `🗂️catalog/🏠️houses/<slug>/🎭️styles/<style>/`; a draft under `🗑️generated` is not published.

### Findings of the visual review (check these in every style)

- corner-football-house has two aligned rows of tiny windows. Thin both rows at the same positions; alternating removal gives a zigzag.
- stacked-box-house has a row of five tiny windows on each long side of the middle box, down to 1:500 (two or three enlarged ones are enough there).
- A wall or roof hides what is behind it: no pipe or lower edge showing through a wash or tone.
- Backing frames go behind panes, never in front.
- All eight realistic files are final since 2026-12-12 20:45; the last envelope and silhouette comparison uses them.

### Compare with the final realistic files (tool: `🧰️futuristic/house_survey.py` in the styles ticket)

- hillside-badminton-house (final 20:12): no regular window rows any more. One light per ground wall; upper storey 6 east, 7 west; top storey 13 east, 11 west, with gaps and a 0.2 m offset between the sides.
- slope-cantilever-house (final 18:24): 14 tiny windows per bridge wall (6 on the house, 8 on the cantilever); the terrace around the pool is paved.
- garden-veranda-house: the final file has four 0.36 m windows on the cantilever, on the south and on the north bar wall (read from the file by the aquarell lane).
- Parts below ground stay hidden by the terrain in front; hill faces seen from the street are slope green, not cut brown; rails stand on posts or glass at every scale; a thinned window row still reads as a row (at least four at 1:500 where the house has a long row).
- Every survey or frame cache must be newer than the final realistic file.

Tiny windows (both sides up to 0.7 m) in the final realistic files, reference for every 1:50 sheet (futuristic survey by size, 2026-12-12 21:40):

| House | Tiny windows |
|---|---|
| corner-football | 40 west, 32 east |
| courtyard-pool | 5 west, 7 east, 2 east leg, 5 + 5 cantilever, 1 north |
| garden-veranda | 4 + 4 cantilever, 1 north, 1 east wing |
| hillside-badminton | 1 + 1 ground, 6 + 7 upper, 13 + 11 top |
| slope-cantilever | 14 + 14 (6 house, 8 cantilever each) |
| stacked-box | 5 + 5 middle box |
| street-court | 7 east, 5 west, 4 + 4 cantilever |
| twin-cantilever | 12 + 12 |
