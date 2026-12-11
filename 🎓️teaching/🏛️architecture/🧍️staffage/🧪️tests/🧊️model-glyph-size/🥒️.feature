@capability-staffage-model-glyph-size
@oracle-mathjs-staffage-model-sizing
@comparison-ordered-json-v1
Feature: Glyphs never dwarf the body in the 3D model (amendment D1)
  The glyph solids of a 3D model (force and reaction arrows, moment arcs, the centre-of-mass mark) are the paper size at the scale but at most 0.35 (arrows) and 0.06 (centre-of-mass radius) of the largest extent of the asset, so that at 1:200
  and 1:500 the body still fills the frame; drawings keep pure paper sizes. The stream tubes of the air flow follow the same idea: half the paper width of the stream at the scale, but at most 0.012 of the largest extent in radius.

  THE REFERENCE is mathjs: the caps and the paper sizes are restated as expressions of the amendment and evaluated there; the subject answers with the sizes the owned modules build, the oracle judges the scenes of the owned model builder
  against the expressions.

  @id-cap-shares
  @level-quick
  @mode-differential
  Scenario: The cap shares are those of the design
    Given the shares of the amendment
    Then arrows are at most 0.35 and the centre-of-mass radius at most 0.06 of the largest extent

  @id-sizing-rules
  @level-quick
  @mode-differential
  Scenario: Paper stays paper
    Given the sizing of a drawing and of a model with a fine and a coarse paper size
    Then every glyph of a drawing is its paper size at the scale and nothing is capped, and a model takes the smaller of the paper size and the share

  @id-model-space-sizes
  @level-quick
  @mode-differential
  Scenario: Sizes in model space
    Given an asset with an authored volume at several scales
    When its structure scene is built at 1:50, 1:100, 1:200 and 1:500
    Then no arrow is longer than 0.35 of the largest extent of the asset, the longest arrow is the smaller of its paper length times the denominator and that cap, and the centre-of-mass sphere has a radius of at most 0.06 of the extent

  @id-stream-tubes
  @level-quick
  @mode-differential
  Scenario: Stream tubes of the air flow
    Given the thermal scenes of an asset with flowing air at 1:50, 1:100, 1:200 and 1:500
    Then every stream tube is round, its radius is half the paper width of the stream at the scale (0.09 to 0.3 mm of paper) and at most 0.012 of the largest extent of the asset, and every arrow head is 1.1 by 0.75 mm of paper shrunk by the same cap

  @id-coarse-arrow
  @level-quick
  @mode-differential
  Scenario: A coarse scale keeps the arrow as large relative to the body as the cap says
    Given the sample figure at 1:50 and 1:500
    Then the longest arrow at 1:500 is no longer than at 1:50
