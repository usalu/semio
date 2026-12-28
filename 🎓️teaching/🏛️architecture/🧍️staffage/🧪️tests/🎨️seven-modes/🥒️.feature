@capability-staffage-seven-modes
@oracle-d3-staffage-seven-modes
@comparison-ordered-json-v1
Feature: All seven modes draw the selected representation
  Dark line, dark solid, light line, light solid, thermodynamic, structural load and structural moment render from the representation selected for the scale: the same shape
  set per scale in every mode, representation-specific pens, analytic overlays on that geometry, and the air transport overlay in any mode.

  THE REFERENCE is d3-array reading back the authored fixture figure: the shape sets per scale and viewpoint, the body pens of the representation and their set arithmetic. The contract statements that need no
  computation (a state of another representation is refused, the flow view adds only flow and legend items) are stated by the oracle.

  @id-same-shapes
  @level-quick
  @mode-differential
  Scenario: Same shapes in every mode, different shapes per scale
    Given the fixture figure at 1:200, 1:100 and 1:50 in the elevation, front and plan viewpoints
    When all seven modes are depicted
    Then each mode carries the fill shapes of its scale's representation and the shape sets differ between scales

  @id-body-pens
  @level-quick
  @mode-differential
  Scenario: Pens belong to the representation
    Given 1:200 and 1:50
    When the outline widths of the line view are read
    Then they are the body pen of the respective representation

  @id-representation-mismatch
  @level-quick
  @mode-differential
  Scenario: A state of another representation is refused
    Given a state evaluated at 1:100
    When it is depicted with the options of 1:50
    Then the depiction names a different representation

  @id-flow-view
  @level-quick
  @mode-differential
  Scenario: Flow view of the air
    Given the flow layers streams, moisture and pathlines after four seconds of developed air
    When the line and thermal views are depicted
    Then the scene gains flow marks and their legends and nothing else

  @id-shared-preparation
  @level-quick
  @mode-differential
  Scenario: Reused preparation preserves every scene
    Given a pose at three scales and each planar viewpoint
    When line and solid modes are drawn through the viewer pipeline
    Then every scene exactly matches its independent depiction
