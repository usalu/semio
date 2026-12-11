@capability-staffage-representation
@oracle-shapely-staffage-geometry
@comparison-ordered-json-v1
Feature: Every scale is redrawn, never copied
  A representation authored for one scale must not be another scale's drawing reused. Validation flags `representation-copied` when two authored
  representations have identical shapes, when every shape of the coarser one occurs identically in the finer one (a finer drawing with shapes deleted), or when one
  equals the other multiplied by a common factor. It also flags overlapping valid ranges and pens or hatches that are not plausible paper millimetres.

  THE REFERENCE is shapely: the oracle applies the same mutations to the fixture figure with its own code, measures the extent of the drawings with shapely, compares the raw shapes rounded to 0.1 mm
  and reads overlap, pen and limiting-size verdicts from the raw document, while the subject answers with `compareRepresentations` and `validateAsset`.

  @id-separately-authored
  @level-quick
  @mode-differential
  Scenario: The fixture figure is clean
    Given a figure whose 1:200, 1:100 and 1:50 drawings are separately authored
    When it is validated
    Then no copy, overlap or pen-unit issue is reported

  @id-identical-copy
  @level-quick
  @mode-differential
  Scenario: An identical copy
    Given the 1:100 drawing replaced by the shapes of the 1:50 drawing
    When it is validated
    Then representation-copied names 1:100

  @id-shapes-deleted
  @level-quick
  @mode-differential
  Scenario: A drawing with shapes deleted
    Given the 1:100 drawing replaced by the first six shapes of the 1:50 drawing
    When it is validated
    Then representation-copied names 1:100

  @id-scaled-copy
  @level-quick
  @mode-differential
  Scenario: A scaled copy
    Given the 1:200 drawing replaced by the 1:100 drawing multiplied by 2
    When it is validated
    Then representation-copied names 1:200

  @id-overlap-and-pens
  @level-quick
  @mode-differential
  Scenario: Overlapping ranges and pens in model metres
    Given the valid range of 1:100 stretched to 60…200 and the body pen set to 0.0003
    When it is validated
    Then valid-range-overlap and pen-units are reported

  @id-scaled-arc-copy
  @level-quick
  @mode-differential
  Scenario: A scaled copy with arc paths is still found
    Given a 1:100 drawing with an arc path in every view and a 1:200 drawing with all lengths doubled
    When the two drawings are compared
    Then the drawings are scaled copies, the arc radii and end points are doubled and its rotation and flags are unchanged

  @id-scaled-exponent-path
  @level-quick
  @mode-differential
  Scenario: A path number with an exponent is scaled without reading the exponent letter as a command
    Given a 1:100 drawing with a path whose number is written with an exponent and a 1:200 drawing with all lengths doubled
    When the two drawings are compared
    Then the comparison does not fail and finds a scaled copy

  @id-limiting-size
  @level-quick
  @mode-differential
  Scenario: An unavailable decision without a real limiting size
    Given the 1:500 decision with a limiting size of zero
    When it is validated
    Then limiting-size is reported
