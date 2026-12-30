# Hatch boundary overlap audit

In `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🕹️interaction/🦀️.rs`, `boundaries_at` (lines 416–421) treats a smaller closed outline as an island solely because its starting point is inside the chosen outer outline. It does not check whether the rest of that outline crosses the outer boundary.

Create a closed rectangle A from (0,0) to (10,10) and a smaller closed rectangle B whose first vertex is (8,2), then (12,2), (12,4), (8,4). Pick hatch point (2,2). B starts inside A but extends outside; the function includes all of B as an island, creating intersecting hatch loops instead of respecting the actual bounded region.

A neutral fixture should specify these outlines and point, assert valid nonintersecting hatch boundaries and the expected filled region against a third-party polygon Boolean oracle such as Shapely, and cover a fully enclosed island as a control. Trace and split intersecting boundaries before classifying islands. Source-derived; no desktop reproduction or test was executed.
