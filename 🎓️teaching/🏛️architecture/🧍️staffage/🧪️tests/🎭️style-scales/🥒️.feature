@capability-staffage-style-scales
Feature: A style is drawn and modelled at every scale
  A rendition holds a drawing (`representations`) and a 3D body (`volumes`) per preset scale 1:50, 1:100, 1:200 and 1:500, and the style registry holds the pens of every scale and, where
  the ink edge of the 3D body must be another width, `look.outline.scales`. Everything is in paper millimetres, so a pen or an edge reads the same on paper at every scale; the 3D hull is
  that width times the denominator over 1000 metres. A rendition is measured against the realistic asset of the same scale (2D envelope per view, 3D envelope per axis), its valid range
  equals the asset's, and it is offered exactly at the scales it has drawn and modelled; a body without a drawing is allowed only where the asset itself has no drawing at that scale.
  A request takes the drawn scale of the rendition that the asset's own rule picks among the scales the rendition has (the nearest in the logarithm of the denominator among those whose
  valid range holds it); nothing is substituted outside them.

  THE REFERENCES are a python oracle for the pick and the outline width, three and the Khronos glTF validator for the GLB, MuPDF for the rasterised drawing and ajv for the schema.

  Scenario Outline: Which drawn scale answers a request
    Given an asset with the valid ranges 20..75, 75..150, 150..350 and 350..1000 and a rendition drawn at <drawn>
    When 1:<requested> is requested
    Then the answer is <expected>

  Scenario: Every scale is measured against its own realistic scale
    Given a rendition with four scales
    When its 2D drawing of 1:200 or its 3D body of 1:500 leaves the envelope
    Then only that scale is reported and the other scales are not

  Scenario: Valid range, pens and scales of drawings and bodies
    Given a rendition whose valid range differs, a style without pens for a scale, or bodies and drawings of different scales
    When the rendition is validated
    Then the range, the pens or the mismatch is named, and a body without a drawing passes only where the asset has none

  Scenario Outline: The drawing and the model of a scale
    Given the rendition at <scale>
    When it is drawn and modelled
    Then the outline is the pen of that scale times the factor, and the hull is the outline width of that scale in paper millimetres

  Scenario: The files of a scale
    Given a GLB of 1:200 and of 1:500
    When three loads it and the Khronos validator checks it
    Then both are valid

  Scenario: A small figure has a thinner hull than its style
    Given a styled body at 1:500 that states `outlineMm` and a style with an outline
    When the model, the GLB and the axonometric drawing of 1:500 are made
    Then the hull and the ink edges have the width of the figure, the other scales keep the width of the style, and a style without an outline refuses the field
