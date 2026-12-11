@capability-staffage-physical-invariance
@oracle-fast-deep-equal-mathjs-staffage-physical-invariance
@comparison-ordered-json-v1
Feature: The physical state does not depend on the drawing
  Dimensions, bones, anchors, loads, thermal inputs, respiration, the thermal field, the structural solution and the air transport are identical for every
  representation selector and every viewport zoom; only the drawn geometry differs between scales.

  THE REFERENCE is fast-deep-equal, a structural equality shared with no code of the owned evaluator, and mathjs for the nominal height: the subject states the verdicts by comparing canonical JSON text, the oracle by deep equality of the parsed documents.

  @id-selector-invariance
  @level-quick
  @mode-differential
  Scenario: Same physics at every scale
    Given the fixture figure evaluated at 1:200, 1:100, 1:50, 1:120 and the symbol, for four poses and clips
    When bones, anchors, loads, thermal inputs, respiration and kinematics are compared
    Then they are identical for every selector

  @id-drawn-geometry-differs
  @level-quick
  @mode-differential
  Scenario: The drawn shape sets differ between scales
    Given the stand pose at 1:200, 1:100, 1:50 and 1:120
    When the elevation shapes are compared
    Then 1:200, 1:100 and 1:50 differ pairwise and 1:120 equals 1:100

  @id-solutions-invariance
  @level-quick
  @mode-differential
  Scenario: Same thermal and structural solutions
    Given the carry-bag pose evaluated for every selector
    When the thermal field and the structure are solved from each
    Then the results are identical

  @id-transport-purity
  @level-quick
  @mode-differential
  Scenario: Transport is the same at every time regardless of the selector
    Given the stand pose at 3 s
    When the air transport is solved twice
    Then the results are identical and carry at least one emitter

  @id-nominal-dimensions
  @level-quick
  @mode-differential
  Scenario: The nominal height holds at every authored scale
    Given the default pose at 1:200, 1:100 and 1:50
    When the bounds are measured
    Then the height equals the nominal height within 0.05 m
