Feature: The playground composes figures at true paper offsets
  Scenario Outline: A placement lands at margin plus its metres times millimetres per metre minus its origin
    Given a composition 10 m long drawn at 1:<scale> with a 20 mm wide part whose ground point is 10 mm from its left edge
    When the part is placed <metres> m from the left end of the ground
    Then the exported SVG puts the part's left edge at <left> mm from the left of the paper
    And an independent rasteriser at one pixel per millimetre shows the drawn pixels starting at column <left>

    Examples:
      | scale | metres | left |
      | 100   | 2      | 18   |
      | 50    | 3      | 58   |

  Scenario: A mirrored placement flips around its own ground point
    Given a part drawn in its left five millimetres placed 2 m along at 1:100
    When it is mirrored
    Then its drawn pixels start at column 33 instead of 18

  Scenario: The file names what it contains
    Given a composition of two assets at 1:100 in the light line view
    Then its title contains "1:100" and its metadata lists both asset ids, the scale and the view

  Scenario: Placement events keep figures on the ground and survive a reload
    Given an empty playground
    When a figure is added, moved beyond the ground's end, moved below its start, duplicated and one copy removed
    Then positions stay between 0 and the ground length
    And a reloaded store holds the same composition, and the address round trip keeps scale, view, pick, offset and mirroring
  Scenario: The drawing is exported at the playhead
    Given a figure has an eight metre path from its starting point
    When the composition is exported halfway through the track
    Then the figure is drawn four metres beyond its starting point

  Scenario: Two figures use a pattern with the same name
    When the composition is exported
    Then each figure references the pattern defined in its own drawing

  Scenario: A route turns towards the top of the plan
    When the composition is exported from above
    Then the figure turns about its own ground point

  Scenario: Raster resolution preserves the drawing proportions
    Given a composition with paper dimensions 116 by 24 millimetres
    When the raster resolution is two pixels per millimetre
    Then its raster dimensions are 232 by 48 pixels
    And a higher resolution is capped at 8192 pixels on its longest side

  Scenario: PDF preserves the current vector composition
    Given a styled figure moving along a route and turned in plan
    When the composition is exported at the playhead as PDF
    Then an independent PDF reader finds one page at the SVG paper size
    And the vector figure has the same position, rotation and mirroring as the SVG
    And cancelling before encoding starts produces no file
