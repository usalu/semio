@capability-staffage-line-hierarchy
@oracle-python-jsonschema-staffage-line-hierarchy
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: Line hierarchy
  Outline weights follow the role of the shape and the drawing scale (ISO 128 pen series). The pens come from the representation authored for the scale; the texture pen is null at 1:500, so texture is not drawn there.

  THE REFERENCE is python-jsonschema: the subject draws the figure at every scale and hands over the layers it drew; the oracle builds a JSON Schema from the pen table of `🧫️fixtures/🖊️line-hierarchy/🔣️.json` and judges every outline stroke of every role and the ground line against it.

  @id-pen-table
  @level-quick
  @mode-differential
  Scenario: Outline pens follow the pen table at every scale
    Given a figure with body, detail, texture and glazing shapes
    When it is drawn as a line view at 1:500, 1:200, 1:100 and 1:50
    Then body outlines use 0.18, 0.25, 0.35 and 0.50 mm
    And detail and glazing outlines use 0.13, 0.13, 0.18 and 0.25 mm
    And texture outlines are absent at 1:500 and use 0.13 mm otherwise

  @id-ground-line
  @level-quick
  @mode-differential
  Scenario: The ground line uses the pen of the scale
    Given the same figure drawn at 1:500, 1:200, 1:100 and 1:50
    When the first item of the ground layer is read
    Then the ground line uses 0.25, 0.35, 0.50 and 0.70 mm
