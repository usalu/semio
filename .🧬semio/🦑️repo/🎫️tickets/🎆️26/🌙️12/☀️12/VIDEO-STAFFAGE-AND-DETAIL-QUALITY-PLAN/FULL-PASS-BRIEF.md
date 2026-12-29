# Full pass over all five energy videos (night of 2026-12-28)

The author (an architecture teacher) asked, before going to sleep: read each scene of every video carefully once more; improve the scenes, the composition of the explanations, the graphics (as detailed as possible) and the animations; concentrate on the things we had problems with; check that no text or object lies over another; the workflow of each video must be easy to understand and follow. Nobody can answer questions tonight: decide, and record the decision.

## 1. The author's standing corrections (each one was said explicitly; breaking one is a defect)

**Walls and materials**
1. Walls, floors and roofs show layer lines only. No hatching, no brick or mortar courses, no zigzag, no wool fibres. Insulation may show small air pockets, never lines. This holds in every wall section, large or small.
2. Ground: a soil band with horizontal layer lines, no diagonal ticks.
3. Windows fill the full wall thickness, outer face to inner face, with wall above and below. Never a strip, never glazing beside a wall.
4. The red envelope line hugs the real house shape (`envelope_points`).

**Staffage**
5. No trees or other vegetation that this work added. (The oak beside the plant in primary-energy is older: leave it, note it.)
6. People and furniture at true metre, uncropped, standing on the floor; things on a table stand centred on it, nothing hangs over an edge.
7. Do not crowd a room: at most 4-5 people per floor, with air between them. No pointing people, talkers face each other.
8. In a section the radiator is the side view, at the wall under the window, not colliding with the wall. No front-view radiator in the middle of a room.
9. Sun shading hangs close in front of the window, no longer than the opening plus its head box (`window_blind`).
10. No "Detail A" inset in physics.

**Arrows and flows**
11. Energy balance (demand) video: no air-movement arrows or streams at all. Heat-loss arrows stay.
12. Ducts are one continuous pipe of constant width. Cables end at the device they feed.
13. Heat ripples come from every real source on screen, in sync, and from nothing that is not a source. Two equal devices behave the same.

**Text and order**
14. No text touches or covers another text, a line, a border, a window, a floor or a person, at any moment, including mid-animation. Formula panels keep at least 0.2 u from the floor slab, window or house above them and from the caption below.
15. Whatever belongs to the previous step is gone before the next step needs its place (old sun rays, old column heads, clocks, cards).
16. Texts sit inside their boxes with padding; boxes on one side share edges and sizes; no box is squeezed around its text.
17. A bar, band or patch lies exactly on the surface it measures and is visibly fed by its source. A bar chart keeps every bar on its month and on the axis.
18. A highlight ring frames exactly the term it names, also while it travels.

## 2. What to judge in every scene

Watch the whole scene with its captions, as a first-semester student who hears this for the first time, and answer in the log:
- **What is the one thing each caption says, and is exactly that what moves or lights up while it is on screen?** If the picture shows something else, or nothing happens, change the picture.
- **Is the order right?** Subject first, then the quantity, then the formula, then the number. A symbol is on the picture before it appears in the formula. The formula term, its colour and its place in the picture match.
- **Is there time?** After the last movement of a clause the result stands still long enough to read. No two unrelated things move at once.
- **Is the eye led?** One hero graphic, large in the free band; what is not being discussed is dimmed or gone; no small drawing in an empty canvas and no crowded corner.
- **Is it drawn properly?** Detail level consistent within a scene and between scenes of one video; the same house, wall and person look the same from scene to scene.
- **Is the animation physical?** Rate shown by density, temperature by colour, values counted live next to the thing they belong to; eased, without pops, and nothing reversing or jumping between clauses.
- **Are the numbers right?** Recompute what the scene shows.

More detail means a more truthful drawing, not more objects. If an element explains nothing, take it out.

## 3. Limits

- Keep caption texts, clause keys, the computed results and morph transition ids. Run times may change when a clause is too fast or drags; keep the transitions document and its tests in step.
- Shared visuals module: additions only, with a new name and a test. Do not change existing functions there. `open_window` / `pose_animation` are known not to move the sash; an earlier attempt to edit them was refused by the permission check, so do not edit them, and do not copy or wrap them to the same end. Where a window has to be seen open, use `window_opening` as cooling transmission-humidity does, or the opening already used in heating convection, and note the scene.
- No git command that changes anything. Edit only the clips you own. Re-read a file right before editing it.
- Do not weaken or delete a test to get it to pass. If a correction above makes a test wrong, change the test to the corrected behaviour and say so in the log.
- The disk has about 4 GB free. Keep your scratch below 300 MB and delete your own media after extracting frames. Stop and report if less than 2 GB is free.
- At most two renders at a time per agent. Run long renders in the background; split work so single commands stay near a minute.

## 4. Method

1. Baseline: render every scene of your clips as preview video with `LAYOUT_CHECK=1`, extract contact sheets (about one frame per 1.5 s, 3x3), look at all of them, write the defect list first.
2. Fix, worst first, scene by scene.
3. Re-render every changed scene completely, look at all its sheets again, and at 4 fps through passages where text or cards move. The checker only samples at the end of each play, so mid-animation overlaps are found by looking.
4. A scene is done when the checker is clean (name each false positive) and a full set of sheets of the final code was looked at. Say "not checked" where that did not happen.
5. Run the tests of your clips and the shared visuals tests that touch them.

Log per video in this folder, `FULL-PASS-<video>.md`, updated after each scene so that the work can be resumed: scene, what was wrong, what changed, checker result, sheets looked at (yes/no), open points.

Before/after stills at 1280x720 go to `~/Desktop/semio-screenshots/full-pass/<video>/`, one pair per changed scene.

## 5. Commands

From the repository root:

```sh
export SEMIO_TEACHING_PROFILE=preview SEMIO_TEACHING_LANGUAGE=de PYTHONPATH="$PWD"
BIN=".🧬semio/🎓️teaching/⚡️cache/python/bin"
LAYOUT_CHECK=1 "$BIN/manim" render -ql --media_dir <scratch>/<scene> "<clip>/🐍️.py" <SceneClass>
"$BIN/python" -m unittest "<dotted module path>"     # or run the test file directly
```

`-s -n 0,N -qm` writes a still after animation N. macOS has no `timeout`.
