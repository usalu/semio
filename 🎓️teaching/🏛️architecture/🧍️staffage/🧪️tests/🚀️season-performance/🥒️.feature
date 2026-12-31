@capability-staffage-season
@oracle-shapely-staffage-season-performance
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: A change of season is drawn fast without changing a picture
  A reader drags the day of the year, so a new state has to appear at once. The work is cut by exact shortcuts only: a convex solid casts the hull of its projected corners, a solid
  that did not change, or only changed its paint, is not projected again, and a mesh that was only moved or resized is not tessellated again. The vectors live in `🧫️fixtures/🚀️season-performance/🔣️.json`.

  THE REFERENCE is shapely, which unites the projected triangles of every mesh one by one; numpy judges which meshes are convex (🐍️.py).

  @id-convex-outlines
  @level-quick
  @mode-differential
  Scenario: A convex solid casts the hull that uniting its triangles gives
    Given a capsule, an ellipsoid, a box and a ring, each seen from the side and turned
    When the outline of every mesh is cast
    Then the convex ones give one ring, and every area equals the area shapely unites from the triangles

  @id-resized-meshes
  @level-quick
  @mode-differential
  Scenario: A resized solid has the mesh the kernel tessellates
    Given every solid of the fixture moved, turned, resized and mirrored
    When its mesh is made from the mesh of its unplaced geometry
    Then every vertex and triangle equals that of the kernel

  @id-paper-deviation
  @level-quick
  @mode-differential
  Scenario: The axonometric tessellation stays within 0.02 mm of the true surface on paper with few triangles
    Given small, flat, big, round and lofted solids of the fixture, among them a tapering and a knotted twig, turned in three ways, and heavy plants
    When each is tessellated with the fewest segments its curvature and the scale 1:50 ask for
    Then every outline on paper is within 0.02 mm of that of a fine mesh and no solid or plant exceeds its triangle ceiling

  @id-paint-only
  @level-quick
  @mode-differential
  Scenario: A state that differs by paint alone reuses the outlines and draws the same picture
    Given a stage of a plant in which only the colour changes with its progress
    When a later progress is drawn after an earlier one, and also by itself
    Then both pictures are identical and every outline drawn from the body is the one of the earlier state

  @id-cost-axonometric
  @level-quick
  @mode-differential
  Scenario: The heaviest plants are drawn axonometrically within their budget, with progress and cancellation
    Given the plants of the catalog whose axonometric view costs the most
    When each is drawn, and drawn again with a signal that aborts after a few steps
    Then every drawing stays within its budget of processor seconds, its progress only rises to the end and the aborted one stops at that step

  @id-cost-season-change
  @level-quick
  @mode-differential
  Scenario: A new state costs a fraction of the first and stays within the budget
    Given a plant of the catalog with its season file
    When its stages are drawn one after the other
    Then the first drawing and every change stay within their budget of processor seconds

  @id-model-budget
  @level-quick
  @mode-differential
  Scenario: The 3D model of every plant in its fullest stage stays within the triangle budget
    Given every plant of the catalog with a season file, in the stage that shows the most organs
    When its body is meshed at 1:50 as the viewer and the exports mesh it
    Then the model kernel accepts every solid and no plant holds more triangles than the budget of a model
