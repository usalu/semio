@capability-staffage-dimension
@oracle-jsdom-staffage-svg
@comparison-ordered-json-v1
Feature: Overall dimension per viewpoint
  The dimension line measures what the viewpoint draws along the paper's vertical axis: the height in the elevation, the depth in the plan.

  @id-elevation-height
  @level-quick
  @mode-differential
  Scenario: the elevation of the gas hob
    Given the gas hob drawn in elevation at 1:50 with dimensions
    When the SVG is read back
    Then the dimension is a height of 0.088 m and the label reads "0.09 m"

  @id-plan-depth
  @level-quick
  @mode-differential
  Scenario: the plan of the gas hob
    Given the gas hob drawn in plan at 1:50 with dimensions
    When the SVG is read back
    Then the dimension is a depth of 0.52 m and the label reads "0.52 m"
    And the extension lines are 0.52 m apart at 20 mm per metre
