@capability-staffage-depth-order
@oracle-shapely-staffage-depth-order
@comparison-ordered-json-v1
Feature: A part that moves behind another is hidden by it in every view
  The authored paint order (z, then authored position) is the truth at rest. In a pose or at a clip instant two shapes of different bones are painted the other
  way round only when their physical depth along the view direction reverses against the rest pose by more than 2 mm: nearer is higher in the plan, further
  forward in the front, and on the right of the asset (smaller lateral z) in the elevation. Shapes of one bone, ground shapes and pairs whose order did not
  reverse keep their authored order, so a static drawing is unchanged.

  A bone whose view direction, seen in its rest frame, differs by more than 30 degrees from that of the rest and of the default pose is turned: every pair with a
  shape of it is painted by the depth of the pose where the two cover each other, shapes of one bone included, so what lies on the face turned away is hidden.

  THE REFERENCE is shapely: it places the rectangle profiles by the hand-computed world angle of their bones, reads the depth and rebuilds the paint order with
  its own topological sort.

  @id-at-rest
  @level-quick
  @mode-differential
  Scenario: At rest the authored order stands in every view
    Given a riser on the left thigh and a level part on the pelvis, the riser authored first
    When the rest pose is prepared in the elevation, the front and the plan; shapely sorts the front and the plan
    Then the paint order is ground, riser, level in every view and shapely derives the same

  @id-stride-pose
  @level-quick
  @mode-differential
  Scenario: A rising thigh paints over the level part
    Given the same shapes in the stride pose, where the riser top is 0.018730 m and its foremost point 0.214932 m
    When the elevation, the front and the plan are prepared; shapely sorts the front and the plan
    Then the level part is painted before the riser in the front and the plan, the elevation keeps its order and shapely derives the same

  @id-spread-thigh
  @level-quick
  @mode-differential
  Scenario: A spread thigh comes towards the viewer of the elevation
    Given the left thigh abducted by -30 degrees so that its tip is 0.225 m to the right
    When the elevation is prepared
    Then the pose offset is the abduction and the riser is painted over the level part

  @id-shapely-orders
  @level-quick
  @mode-differential
  Scenario: A third-party library derives the same paint orders
    Given the hand-computed world angles of the bones
    When shapely places the profiles and sorts them for every pose of the table
    Then its paint orders equal those of the preparation in the front and the plan

  @id-turned-group
  @level-quick
  @mode-differential
  Scenario: A turned rigid group is painted from the side it now shows
    Given a plate with a mount under it, a knob on it and a strap above on a second bone, and a face before a back in the front
    When the root moves the figure, or turns it by 20, 60, 120 and 180 degrees about the lateral axis
    Then up to 60 degrees and after a move the authored order stands, turned over the plan and the front reverse, the elevation never changes and shapely derives the same

  @id-strokes-on-a-pane
  @level-quick
  @mode-differential
  Scenario: A stroke of a turned pane stays visible and lies on it
    Given a pane with strokes swept through it, one of them without any projected area in the front and the plan, and one on the face turned to the viewer
    When the root moves the figure, or turns it by 20, 60, 120 and 180 degrees about the lateral axis
    Then every stroke of a turned view is drawn as at least a line, views that are not turned keep their drawing, the strokes are painted over the pane, turned over the pane hides the mark of the other face and shapely derives the same
