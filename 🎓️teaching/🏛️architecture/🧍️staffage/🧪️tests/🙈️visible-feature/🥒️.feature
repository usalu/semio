@capability-staffage-visible-feature
@oracle-shapely-staffage-visible-feature
@comparison-ordered-json-v1
Feature: The print check measures the visible geometry
  A shape is part of the print only where nothing nearer paints over it. The minimum feature width is measured on the visible part of a filled
  shape: a thin piece completely behind a filled body contributes nothing, a piece partly covered is measured on the part that stays visible, and
  the paper inked by the outline of the covering shape is not visible either. Authors need no workaround (thick pens, dropped hidden pieces) for hidden parts.

  THE REFERENCE is shapely: it subtracts the union of the covering shapes grown by half their pen from the shape and applies the opening criterion. The vectors live in
  `🧫️fixtures/🙈️visible-feature/🔣️.json`; a verdict is judged against the hand-computed width of the vector within 3 % or 0.004 mm.

  @id-vector-widths
  @level-quick
  @mode-differential
  Scenario: Hidden, partly visible, wide, channel, inked and residue shapes are measured on their visible part
    Given a 1.0 by 0.1 mm bar completely inside a nearer filled body, a 2 by 1 mm rectangle of which the left 1.9 mm are covered, a rectangle covered over half, a 1 mm square covered on both sides leaving a 0.12 mm channel, bars covered up to the half pen of a 0.1 mm outline and a residue of 0.0005 mm2
    When the feature width of the visible part of every vector is measured
    Then each equals the hand-computed width or is invisible, and shapely finds the same by difference and opening

  @id-plain-width
  @level-quick
  @mode-differential
  Scenario: A shape that nothing covers is measured whole
    Given a thin bar with no occluder
    When its visible width is measured
    Then it equals the plain feature width within 1e-9 mm and the width shapely opens

  @id-widening
  @level-quick
  @mode-differential
  Scenario: Widening a shape widens its visible width
    Given bars of 0.06, 0.09, 0.15, 0.18 and 0.3 mm width whose left half is covered by a body drawn with a 0.1 mm pen
    When their visible widths are measured
    Then each equals the width of its bar and they increase strictly by more than 0.01 mm

  @id-hidden-bar-whole
  @level-quick
  @mode-differential
  Scenario: The hidden bar would be flagged if it were measured whole
    Given the thin bar completely behind a body
    When it is measured without its cover
    Then its width is below the minimum feature of 0.2 mm

  @id-suitability-depth-order
  @level-quick
  @mode-differential
  Scenario: The suitability of an asset follows the depth order
    Given the sample figure with a hairline bar added behind the torso, sticking out of it, or in front of it
    When the suitability at 1:100 is measured
    Then only the visible hairline is a feature violation: the bar behind the torso is not, the one sticking out and the one in front are

  @id-covering-shape
  @level-quick
  @mode-differential
  Scenario: The finding names the shape whose outline eats the feature
    Given a strip that passes alone, a slab with a heavy pen painted over it along one edge and a shape that stands clear of it
    When the suitability at 1:100 is measured
    Then the strip is a feature violation that names the slab alone as its cover, and shapely finds the same width and the same cover
