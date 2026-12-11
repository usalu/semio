@capability-staffage-axonometric-visibility
@oracle-polygon-clipping-staffage-axonometric
@comparison-ordered-json-v1
Feature: Hidden surfaces and hidden lines of the axonometric view are exact vector geometry
  The visible faces are convex polygons cut against every nearer triangle, the visible lines are the intervals of each silhouette, crease and interpenetration edge that no nearer triangle covers.

  THE REFERENCES are polygon-clipping (areas of differences and unions of the face outlines, exact) and three's `Raycaster` with front-facing meshes (the nearest hit at a point and along a line). The kernel viewer's software rasteriser judges the sample figure; the hand-computed numbers are in `🧫️fixtures/🧊️axonometric-visibility`.

  @id-box-scenes
  @level-quick
  @mode-differential
  Scenario: A box behind a box shows exactly the hand-computed area
    Given the scenes box behind box, box fully hidden, boxes side by side and box behind a corner
    When the visible fragments of the back face are summed and every grid point is owned
    Then the area equals the hand-computed value and polygon-clipping's difference of the two outlines, to 1e-9, and every grid point is owned by the nearest front-facing hit of three's Raycaster, none by two triangles

  @id-crossings-and-cycles
  @level-quick
  @mode-differential
  Scenario: Interpenetrating bars and a cycle of overlaps need no ordering
    Given two bars that cross each other and three bars that lie over one another in a cycle
    When the owner of every grid point is compared with the ray caster
    Then there is no mismatch and no point is covered twice

  @id-coplanar-faces
  @level-quick
  @mode-differential
  Scenario: Coplanar faces are covered once
    Given two boxes that share a flush front plane
    When the fragments of both fronts are summed
    Then the area is the union of the fronts, as polygon-clipping unites them, and no point is owned twice

  @id-hidden-lines
  @level-quick
  @mode-differential
  Scenario: A line is hidden exactly where something nearer covers it
    Given a segment behind a box, an edge in front of a box and an edge that passes through a box
    When the hidden intervals are computed
    Then they equal the shadow of the box, are empty, and end where the depth changes sign, and the ray caster agrees along the whole line

  @id-rasteriser
  @level-quick
  @mode-differential
  Scenario: The visible surfaces of the sample figure equal the kernel viewer's rasteriser
    Given the sample figure in the stand pose at 1:50 and the viewer's isometric camera fitted to it
    When every pixel centre is owned by a surface in the vector drawing and in the software rasteriser
    Then at least 99 % of the covered pixels agree
