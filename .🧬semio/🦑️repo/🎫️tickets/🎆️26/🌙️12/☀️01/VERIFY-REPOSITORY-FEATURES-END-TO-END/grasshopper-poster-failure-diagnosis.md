# Grasshopper Poster Capture Failures

The managed English final-profile capture failed for all four sibling chapters. `🗑️generated/grasshopper-sibling-posters-en.log` records each scene and its actual traceback; no new English sibling poster was published by this run.

Capsule (`🎓️teaching/🏛️architecture/🦗️grasshopper/🎬️clip/💊️capsule/🐍️.py:1133`), Tower (`🎬️clip/🗼️tower/🐍️.py:297`), and Casting (`🎬️clip/🫗️casting/🐍️.py:739`) reach the shared `🎓️teaching/🏛️architecture/🔀️morph/🎞️full/🐍️.py:185` part matcher. Its explicit limit at line 194 refuses groups with more than 200 top-level parts. The logged groups have respectively 30,746 shapes in 18,563 parts, 15,340 in 769, and 5,232 in 3,136. These are authored morph planning failures, not evidence that the capacity gate refused memory. Properly bounded correspondences or another semantically valid morph treatment are needed for the full scenes.

Trees (`🎓️teaching/🏛️architecture/🦗️grasshopper/🎬️clip/🌳️trees/🐍️.py:504`) takes `_birth` → `_hatch` → `_fly` into `🎓️teaching/🏛️architecture/🔀️morph/🎭️stage/🐍️.py:198`. `bind` builds a `VGroup` for a collection containing a `Sprite`; Manim rejects that non-VMobject. The binding must support the actual mixed object types while retaining the stage's geometry and transition semantics.

`🎓️teaching/🏛️architecture/⚡️energy/🎬️clip/🔣️.json:789` through 849 declares one segment for each of the four chapters and no authored poster moment. The poster contract (`🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/🎬️clip/🪟️presentation/🖼️posters/🐍️.py:1`, 51 and 190) supports a chapter `poster` with `segment` and optional `animation`; it passes an authored animation as `--from_animation_number 0,N`, and validates image coverage. No earlier moment is presently authored or verified as a representative image. Choosing one requires visual verification and would not repair the failures during full scene rendering.

No rendering, tests, or product edits were performed in this diagnosis.

## Authored correspondence follow-up

Capsule's `types.minis-to-table` is an ordered scatter of four copied capsule drawings to four table cells (`💊️capsule/🐍️.py:1128–1135`). The four outer pairs already exist; the scatter builder then automatically splits each detailed individual drawing. The existing `capsule_pairs` helper expects an item token with ring and dot and cannot be presumed valid for table cells. An authored shell/window-to-cell-parts mapping needs verified meaningful target parts and bounded subgroups.

Tower's `parts` step constructs four fan-in gathers from named core, capsule, capital and podium maps (`🗼️tower/🐍️.py:256–262,285–297`). A gather recursively splits each individual mapped object in `_absorbed` (`🔀️morph/🎞️full/🐍️.py:419–423`); the traceback does not identify which of the four categories contains the 769-part object. Preserve the named object fan-in and measure each object's actual subgroup counts before implementing bounded real-outline groupings.

Casting's `wrong-way.plane-to-red` is a one-to-one `parts`/`auto` transition from a plane token to `full2.red` (`🫗️casting/🐍️.py:736–739`), produced by `_capsule_lite` (`:384–387,410`). That function builds a paint-ordered VGroup and discards its intermediate `groups` mapping (`🎓️teaching/🏛️architecture/🏢️nakagin/🎨️visuals/🐍️.py:868–873`). Exposing meaningful assembly groups could support explicit correspondences, but their sizes and geometry need an independent witness; neither a valid bounded mapping nor its counts were established by this read-only trace. Raising the global limit or replacing the full morph with a poster-only shortcut would not resolve the underlying requirement.
