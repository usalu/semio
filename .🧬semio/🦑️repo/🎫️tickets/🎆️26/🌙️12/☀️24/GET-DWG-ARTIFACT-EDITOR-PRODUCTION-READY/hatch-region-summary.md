# Picked hatch region

Closed outlines are split at finite curve intersections and the directed pieces bordering the pick’s membership signature are traced into the connected outer face and its islands. Arc segments retain their bulges; point containment uses analytic line and circle crossings. Coincident edges, tangencies, endpoint contacts, degenerate geometry and ambiguous junctions are refused.

The shared neutral fixture covers an overlap, its intersection, and an enclosed island, with region sample points. The ticket’s hatch-oracle.mjs checks those cases against polygon-clipping 0.15.7; all four passed on 2026-12-27. Rust tests were submitted through repo test-rust and await the shared capacity queue; no native pass is claimed.

The trace limits candidates to conservative bounds overlapping the smallest enclosing frame and uses conservative piece bounds before intersection tests. Large drawings still need spatial indexing and a cancellable background workflow. Unsupported ambiguous contacts return no picked boundary.

## Indexed click lookup

The picked-region path runs on hatch click, not pointer motion: current hover rendering only shows manually entered hatch points. The click now uses the existing scene spatial index to find visible enclosing outlines near the pick and then outlines overlapping the selected frame before converting entities to curve outlines. This follows the current scene and needs no separate revision or visibility cache. It still scans the drawing object list when resolving the indexed handles, and dense overlapping candidates retain pairwise tracing cost.

The neutral projection fixture contains 34 rectangles; independent bounding-box enumeration finds 1 enclosing-frame candidate and 2 frame-overlap candidates. The integration regression compares indexed and full-scene tracing across picks, a hidden outline and a new drawing edit. The polygon-clipping oracle and independent projection count passed; native test requests are queued and have not completed.

## Picked separate edges

The picked path discovers LINE and ARC components by querying the scene index along a ray and at successive endpoints, then reuses the selected-ring assembler. It discovers complete inner chains within the enclosing frame, retains arcs including arcs split into multiple pieces, and uses the existing analytic face tracer for crossings. Incomplete edges touching a boundary and ambiguous networks affecting the selected frame are refused; unrelated ambiguous networks outside the frame are excluded. The initial ray and each endpoint query are bounded by the scene index; resolving entity handles still indexes the drawing object list and dense local geometry can require quadratic checks.

The neutral picked-chain fixture covers ten cases: separate rectangles and islands, a closed-outline/edge island, two semicircles, an arc over half a turn, intersecting chains, branches and disjoint branches. The ticket’s hatch-pick-oracle.mjs independently checks polygon regions with polygon-clipping and curved area and separation analytically. All ten passed on 2026-12-27. Native interaction tests were added but not run because the release build owns local capacity; no native pass is claimed.
