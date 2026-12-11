@capability-staffage-house-drawings
@oracle-shapely-staffage-house-drawings
@comparison-ordered-json-v1
Feature: An architectural drawing is depicted mirrored, with its cut in the heavy pen and the cut-line markers of the other drawings of the set
  A house has an architectural drawing set per scale: floor plans, sections and elevations, each with its own shapes. A drawing that faces `reverse` is seen from the back, so paper x is mirrored (x becomes -x) while the numbers of the author stay as they are; its texts follow the mirrored anchor and keep their glyphs upright with start and end swapped.
  Shapes with `cut: true` are drawn in the heavy section pen, one ISO 128 step above the body pen. A floor plan hosts the cut-line markers of the sections, a section the markers of the floor plans (the cut height), as the section views do, at 1:200 and larger.
  The agreement of a drawn cut with the cut of the volume is measured in paper millimetres from the distance of a point to the cut region.

  A text may carry `rotationDeg`, a counter-clockwise turn about its anchor in (-90, 90] (dimension text is read from the bottom or the right), so figures stand along vertical and slanted dimension chains. A reverse drawing mirrors the baseline and turns it back by 180 degrees where it would read upside down, which swaps start and end of the anchor.

  THE REFERENCE is shapely: it mirrors the box and the text anchor with affinity.scale, places the cut line, its thick ends and its arrow tips with substring and translate, and measures the point to region distance with its own Polygon.distance. The hand-computed numbers of the fixture agree with it.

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
