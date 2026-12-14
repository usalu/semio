@capability-staffage-model-glyph-edges
@oracle-khronos-gltf-validator-staffage-models
@comparison-ordered-json-v1
Feature: The feature edges of glyphs follow their glyph
  A force arrow, a moment arc or the air flow (stream tubes, arrow heads, vapour and fog puffs) is drawn only by the variant of its view. The feature-edge pass gives the edges of the glyph solids a material of their own that each
  variant maps exactly as it maps the glyph surface, so the outline of a glyph never shows under a view that hides the glyph.

  THE REFERENCES are the Khronos gltf-validator, three's GLTFLoader (the parsed glTF) and the solid provenance of the kernel. The subject states the verdicts the contract claims for each asset; the oracle writes the GLB with the owned encoder
  and reads it with the validator and the loader.

  @id-glb-valid
  @level-quick
  @mode-differential
  Scenario: A GLB is valid
    Given the GLB of a pose of an asset with glyphs
    When the Khronos validator reads it
    Then it reports no error and no warning

  @id-no-hidden-outline
  @level-quick
  @mode-differential
  Scenario: No hidden glyph has a visible outline
    Given the GLB of a pose of an asset with force arrows, moment arcs or flowing air
    When the primitives with a visible material are collected by their glyph solid in every variant
    Then every visible glyph outline has its visible glyph surface in the same variant
