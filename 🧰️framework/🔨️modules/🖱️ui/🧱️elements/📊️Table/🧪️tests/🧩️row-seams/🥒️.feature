@capability-table-row-seams
@no-oracle-table-band-seam-structure
@comparison-ordered-json-v1
Feature: A table draws its seams only through the shared border compositor
  The bands of a table (the header and every row) own their bottom seam through the shared border
  compositor: each band is a frame with the `bottom` edge and none carries a hand drawn bottom border.
  The cells already contain the one pixel hairline the native border used to take, and the last band
  of a framed table keeps the row height so the frame edge and the seam coincide. No third party
  library knows these repository attributes and style rules, so the specification is the vector set
  below. See the recorded no-oracle decision `table-band-seam-structure`.

  @id-bands-draw-no-hand-drawn-border
  @level-fundamental
  @mode-conformance
  Scenario: The header, the rows and the skeleton rows are band frames without a hand drawn bottom border
    Given a table of two rows and the skeleton of a table of two rows
    When the markup of both is parsed
    Then every band has the bottom edge, delegates the seam to itself and has no bottom border class

  @id-cells-contain-the-seam-pixel
  @level-fundamental
  @mode-conformance
  Scenario: Every band cell contains the seam pixel inside its height
    Given a table of two rows
    When the markup is parsed
    Then each header and body cell carries the hairline stroke variable

  @id-last-band-keeps-row-height
  @level-quick
  @mode-conformance
  Scenario: The last band of a framed table keeps the row height
    Given the ui stylesheet
    When the rule of the last band of a framed table is read
    Then it removes the block padding so the frame edge and the seam coincide

  @id-density-sets-row-height
  @level-quick
  @mode-conformance
  Scenario: Every density sets its row height inside a two axis scroll area
    Given a table rendered with the compact, normal and comfortable density
    When the markup is parsed
    Then the cells carry h-small, h-medium and h-large and the table sits in an auto overflow scroll area
