@capability-staffage-house-drawings
@oracle-shapely-staffage-house-drawings
@comparison-ordered-json-v1
Feature: An architectural drawing is depicted mirrored, with its cut in the heavy pen and the cut-line markers of the other drawings of the set
  A house has an architectural drawing set per scale: floor plans, sections and elevations, each with its own shapes. A drawing that faces `reverse` is seen from the back, so paper x is mirrored (x becomes -x) while the numbers of the author stay as they are; its texts follow the mirrored anchor and keep their glyphs upright with start and end swapped.
  Shapes with `cut: true` are drawn in the heavy section pen, one ISO 128 step above the body pen. A floor plan hosts the cut-line markers of the sections, a section the markers of the floor plans (the cut height), as the section views do, at 1:200 and larger.
  The agreement of a drawn cut with the cut of the volume is measured in paper millimetres from the distance of a point to the cut region.

  A text may carry `rotationDeg`, a counter-clockwise turn about its anchor in (-90, 90] (dimension text is read from the bottom or the right), so figures stand along vertical and slanted dimension chains. A reverse drawing mirrors the baseline and turns it back by 180 degrees where it would read upside down, which swaps start and end of the anchor.

  A section may be turned about the vertical axis by `angleDeg` in (-90, 90), counter-clockwise on plan, so that it runs along a wing that is not parallel to the axes of the house: the cut plane and the view turn together, paper x is the distance along the cut and the plan carries the marker along the turned cut line.

  THE REFERENCE is shapely: it mirrors the box and the text anchor with affinity.scale, places the cut line, its thick ends and its arrow tips with substring and translate, and measures the point to region distance with its own Polygon.distance. For the turned section it intersects the turned cut line with the footprint of the house and with the extent of the plan and projects the pieces on the line. The hand-computed numbers of the fixture agree with it.

  @id-mirrored-elevation
  @level-quick
  @mode-differential
  Scenario: A reverse elevation is mirrored on paper
    Given the box house with the reverse elevation south at 1:100
    When it is depicted with the room name Living
    Then the facade and the text anchor equal the shapely mirror of the forward drawing

  @id-rotated-text
  @level-quick
  @mode-differential
  Scenario: A text is turned about its anchor and stays readable in a reverse drawing
    Given the box house with texts turned by 90, 60, -30 and 90 degrees in a plan and a reverse elevation
    When they are depicted and the extent of a turned text is measured at 0, 90, 30 and -45 degrees
    Then the angle, the anchor, the position and the extent equal the shapely rotation and mirror of the text baseline and box

  @id-hosted-markers
  @level-quick
  @mode-differential
  Scenario: The plan and the section host the markers of each other
    Given the box house with the floor plan P-P and the section A-A at 1:100
    When both are depicted
    Then the lines, thick ends, arrow tips and letters equal the shapely placement

  @id-cut-pen
  @level-quick
  @mode-differential
  Scenario: The cut is drawn in the heavy pen
    Given the box house with a cut wall ring and an uncut slab
    When the section is depicted at 1:100
    Then the cut outline has the heavy pen and the uncut outline the body pen

  @id-cut-distance
  @level-quick
  @mode-differential
  Scenario: The distance of a point to a cut region equals the shapely distance
    Given a rectangular cut region of 6 m by 4 m
    When the distance of points inside, on and outside it is measured
    Then every distance equals the shapely distance

  @id-cut-rule
  @level-quick
  @mode-differential
  Scenario: The volumes-drawing-cut rule reports a drawn cut more than one paper millimetre from the cut of the volume
    Given a box volume 6 m by 3 m by 4 m at 1:100 and floor plans whose wall ring is shifted by 0, 0.05 and 0.2 m or marked nothing as cut
    When the rule volumes-drawing-cut checks them
    Then the distance of the drawn cut from the cut of the volume in paper millimetres equals the shapely distance and only the shift of 0.2 m and the missing cut are findings

  @id-turned-cut
  @level-quick
  @mode-differential
  Scenario: A turned section plane cuts the volume along the turned line
    Given a U-shaped volume of three boxes, 3 m high, and the section T-T turned by 15 degrees at 3 m from the vertical axis
    When the volume is cut by the plane of the section in its turned view
    Then the cut rectangles and their area equal the shapely intersection of the turned line with the footprint, projected on the line

  @id-turned-marker
  @level-quick
  @mode-differential
  Scenario: The plan hosts the marker of a turned section along the turned cut line
    Given the U-shaped house with its plan of 8 m by 5 m and the section T-T turned by 15 degrees at 1:100
    When the plan is depicted
    Then the line, thick ends, arrow tips and letters equal the shapely chord of the turned line across the plan, extended and translated

  @id-turned-cut-rule
  @level-quick
  @mode-differential
  Scenario: The volumes-drawing-cut rule measures a turned section in its turned view
    Given the U-shaped volume at 1:100 and sections T-T whose drawn cut is the turned cut, shifted by 0.05 and 0.2 m along it, or the cut of the unturned plane
    When the rule volumes-drawing-cut checks them
    Then the distance of the drawn cut from the turned cut of the volume in paper millimetres equals the shapely distance and only the shift of 0.2 m and the unturned cut are findings

  @id-paper-mask
  @level-quick
  @mode-differential
  Scenario: A mask keeps a hatched field clear for a label without an outline
    Given a plan with a hatched field 4 m by 2 m at 1:100 and a mask 1 m wide across it
    When the plan is depicted in a line and a solid view and the asset is validated
    Then the mask is filled in the paper tone and never stroked, the hatch and the outline of the field lose what shapely subtracts, and a mask outside a drawing or without fill is refused
