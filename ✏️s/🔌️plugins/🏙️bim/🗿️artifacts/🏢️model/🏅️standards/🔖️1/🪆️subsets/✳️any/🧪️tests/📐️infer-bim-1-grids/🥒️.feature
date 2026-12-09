@capability-bim-1-infer
@oracle-bim-1-shapely-geometry
@comparison-floating-point-v1
Feature: Draw the grid lines, their bubbles and their labels on every plan and audit them with shapely and numpy
  `s.bim.model@1` stores a grid line as a building, a label and the two ends of a line. The plan of every storey of a building (`🗺️plan-linework`) draws every grid line of that building
  as a stroked line from its start to its end, a bubble of 0.3 m radius at each end whose centre lies one radius beyond the end along the line, and the label of the grid line at the centre of
  each bubble, the start first. A grid line of no length is not drawn, and a storey of a building without a drawn grid line has no grid primitive. The oracle is `🐍️.py` in this
  directory. It reproduces the primitives from the committed snapshots alone: `shapely` 2 measures the length of the `LineString` of the grid line and `numpy` moves the bubble centres along
  its unit direction. The committed expectation is written by that file, never by hand.

  @id-grids-plan
  @level-quick
  @mode-differential
  Scenario: Grid lines of the house, of the cut heights and of the scheduled house resolve to their lines, bubbles and labels on every storey
    Given the committed house model shared://💡️inferences/🗺️plan-linework/🏡️house/📸️snapshot/🔣️.json
    And the committed cut height model shared://💡️inferences/🗺️plan-linework/🔪️cut-heights/📸️snapshot/🔣️.json
    And the committed scheduled house model shared://💡️inferences/📋️schedules/🏡️house/📸️snapshot/🔣️.json
    When the plan of every storey is inferred
    Then the line, the bubbles and the labels of every grid line equal the table shared://💡️inferences/📐️grids/🔣️.json
