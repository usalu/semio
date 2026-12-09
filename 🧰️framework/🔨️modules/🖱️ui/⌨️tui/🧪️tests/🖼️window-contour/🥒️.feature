@capability-tui-window-contour
@oracle-tui-window-contour-networkx
@comparison-ordered-json-v1
Feature: One rectangular window box with chips inside it
  A window is one rectangle of cells whose chips hang inside its first or last interior row. The committed cases of
  `shared://🖼️window-contour/🔣️.json` declare the box size, the tabs with their corner, column and width, the emphasis and the
  role of the body.

  THE REFERENCE is the Python library networkx. It builds the contour of every case as a graph of cells and segments from the
  declared geometry alone, reads the directions incident to each cell as its box glyph, counts the connected components and
  derives the colour role of every shared cell. The Rust subject is the window chrome of `semio-ui-tui-frame`, which paints the
  case into a cell buffer in the dark and the light appearance and reports the glyphs, roles, surfaces and chips it painted.

  @id-box-outline
  @level-fundamental
  @mode-differential
  Scenario: The box outline is a plain rectangle
    Given a window with chips in any corner, in compact mode, or without chips from shared://🖼️window-contour/🔣️.json
    When the window is painted into a buffer of sentinel cells
    Then its outline is the four edges of one rectangle of cells
    And no cell of the rectangle is cut out, left to the floor or closed as a sliver

  @id-chips-inside
  @level-fundamental
  @mode-differential
  Scenario: Chips lie inside the box on the first or last interior row
    Given a focused or emphasized window with first, middle and last tabs in any corner from shared://🖼️window-contour/🔣️.json
    When the chip layout and the painted contour are read
    Then every chip lies within the box bounds on an interior row at its declared column and width
    And a chip draws only its inner walls, which meet the outline in one junction each
    And an outer chip edge is the frame outline itself
    And the outline keeps the highest priority state of the frame and the chips at every shared cell

  @id-chip-row-surfaces
  @level-fundamental
  @mode-differential
  Scenario: Chip rows paint content where no chip covers them
    Given a chip row with chips and free cells from shared://🖼️window-contour/🔣️.json
    When the surface of every interior cell of the chip rows is read
    Then every chip cell uses the opaque chip surface one elevation above the content
    And every uncovered cell paints the content surface and hits the content

  @id-junctions
  @level-fundamental
  @mode-differential
  Scenario: Junctions preserve every connected direction
    Given right-only, four-corner, short, compact and flat windows from shared://🖼️window-contour/🔣️.json
    When every contour glyph is read
    Then every visible box glyph matches the union of incident contour segments
    And the contour forms one connected graph
