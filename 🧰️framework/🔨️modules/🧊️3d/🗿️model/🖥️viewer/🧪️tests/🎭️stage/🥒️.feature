@capability-model.viewer.stage
@oracle-three-solid-geometry
@comparison-model-viewer-float-v1
Feature: Stage, many dynamic instances over one library
  A language-agnostic specification of the multi-instance drawing API of the model viewer. The reference
  is three.js, which computes bounds, area weighted normals, skinned vertex positions and view distances
  from the same documents without the viewer's code.

  @id-raw-geometry-scenes
  @level-quick
  @mode-differential
  Scenario: Raw geometry scenes
    Given triangle and line items with optional normals, colours and reserved capacity
    When a scene is built from them
    Then each item is one primitive laid out after the previous one with its bounds
    And missing normals are area-weighted and missing colours are white
    And reserved vertices carry the given colours and normals

  @id-merged-libraries
  @level-quick
  @mode-differential
  Scenario: Merged libraries
    Given two prepared scenes
    When they are merged
    Then primitives, materials, nodes, skins and vertices are re-indexed with the recorded offsets
    And drawing the parts through a stage equals drawing the one-document world pixel for pixel

  @id-instances
  @level-quick
  @mode-differential
  Scenario: Instances
    When one primitive is drawn at several matrices
    Then the picture equals the world of several nodes
    And a copied material slot recolours one instance only
    And an index count draws a prefix of the primitive
    And blended draws are sorted back to front after the opaque draws, lines last

  @id-skinned-instances
  @level-quick
  @mode-differential
  Scenario: Skinned instances
    When a skinned primitive is drawn with palette rows of its own
    Then its posed positions equal the one-document path wherever the rows sit

  @id-dynamic-vertices-and-capacity
  @level-quick
  @mode-property
  Scenario: Dynamic vertices and capacity
    Then vertices written into the scene are drawn by the next render
    And exceeding the draw or matrix capacity raises a range error
