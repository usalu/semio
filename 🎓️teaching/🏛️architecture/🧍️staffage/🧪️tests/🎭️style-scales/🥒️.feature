@capability-staffage-style-scales
@oracle-python-numpy-staffage-style-scales
@comparison-ordered-json-v1
Feature: A style is drawn and modelled at every scale
  A rendition holds a drawing (`representations`) and a 3D body (`volumes`) per preset scale 1:50, 1:100, 1:200 and 1:500, and the style registry holds the pens of every scale and, where
  the ink edge of the 3D body must be another width, `look.outline.scales`. Everything is in paper millimetres, so a pen or an edge reads the same on paper at every scale; the 3D hull is
  that width times the denominator over 1000 metres. A rendition is measured against the realistic asset of the same scale (2D envelope per view, 3D envelope per axis), its valid range
  equals the asset's, and it is offered exactly at the scales it has drawn and modelled; a body without a drawing is allowed only where the asset itself has no drawing at that scale.
  A request takes the drawn scale of the rendition that the asset's own rule picks among the scales the rendition has (the nearest in the logarithm of the denominator among those whose
  valid range holds it); nothing is substituted outside them.

  THE REFERENCE is a python oracle (numpy over the logarithm of the denominator, python-jsonschema for the schema) for the pick, the outline width, the pens and ranges of the fixtures and the schema verdicts; the subject answers with the owned evaluation, three and the Khronos glTF validator for the GLB, MuPDF for the rasterised drawing and ajv for the schema.

  @id-pick-and-outline
  @level-quick
  @mode-differential
  Scenario: Which drawn scale answers a request and how wide the outline is
    Given an asset with the valid ranges 20..75, 75..150, 150..350 and 350..1000, renditions drawn at several scales and styles with outline widths per scale or per figure
    When every vector is requested
    Then the answer is the drawn scale of the vector and the outline is the width of that scale or of the figure

  @id-scale-envelope
  @level-quick
  @mode-differential
  Scenario: Every scale is measured against its own realistic scale and its own range
    Given a rendition with four scales
    When its 2D drawing of 1:200 or its 3D body of 1:500 leaves the envelope, its valid range differs, a style has no pens for a scale or bodies and drawings differ
    Then only that scale is reported, the range, the pens or the mismatch is named, and a body without a drawing passes only where the asset has none

  @id-drawn-scale
  @level-quick
  @mode-differential
  Scenario: The drawing of a scale uses the pens of that scale
    Given the rendition at each of the four scales
    When it is drawn and rasterised
    Then the outline is the pen of that scale times the factor

  @id-partial-rendition
  @level-quick
  @mode-differential
  Scenario: A partial rendition is offered exactly where it has drawn
    Given a rendition drawn at 1:50 and 1:200
    When 1:50, 1:200, 1:300, 1:100, 1:500 and 1:120 are requested
    Then the nearest drawn scale in the logarithm of the denominator among those whose valid range holds the request answers and the others are refused

  @id-model-scale
  @level-quick
  @mode-differential
  Scenario: The model of a scale uses the body and the outline of that scale
    Given the rendition at each scale and one document over the scales
    When it is modelled
    Then the hull is the outline width of that scale in paper millimetres times the denominator over 1000 metres and only the modelled scales are present

  @id-glb-files
  @level-quick
  @mode-differential
  Scenario: The files of a scale are valid GLB
    Given a GLB of 1:200 and of 1:500
    When three loads it and the Khronos validator checks it
    Then both are valid

  @id-figure-hull
  @level-quick
  @mode-differential
  Scenario: A small figure has a thinner hull than its style
    Given a styled body at 1:500 that states `outlineMm` and a style with an outline
    When the model, the GLB and the axonometric drawing of 1:500 are made
    Then the hull and the ink edges have the width of the figure, the other scales keep the width of the style, and a style without an outline refuses the field

  @id-fixtures-conform
  @level-quick
  @mode-differential
  Scenario: The multi-scale fixtures conform to the schema
    Given the style and the rendition with four scales and broken variants
    When ajv and python-jsonschema judge them
    Then both accept the fixtures and refuse an outline width at a scale that does not exist, a negative width and a figure hull width that is not positive
