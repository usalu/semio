@capability-viz-chart-inference-result
@oracle-ajv
@comparison-viz-probe-v1
Feature: Closed print inference results are admitted exactly as JSON Schema admits them
  Every owned plan, scene, paint, frame, theme and diagnostic the chart inference publishes is admitted by the owned closed contract exactly where ajv admits it against the committed schema, and every malformed or partial publication is rejected by both.

  @id-result-admission
  @level-quick
  @mode-differential
  Scenario: Owned plans and scenes are admitted consistently
    Given the language-neutral inference-result base and mutation vectors
    When each derived result is admitted
    Then typed geometry, paints, frames, themes and diagnostics equal independent AJV admission
    And malformed variants and partial failed publications are rejected

  @id-render-scene-vocabulary
  @level-quick
  @mode-differential
  Scenario: Every owned drawing vocabulary remains admissible
    Given the all-valid-render-and-scene-variants language-neutral result
    When the complete result is admitted
    Then all six render items and eight drawing nodes equal independent AJV admission
    And all path commands, path segments, paint variants and styled strokes are admitted
    And incomplete ellipse, gradient, stroke and text variants are rejected

  @id-physical-text-size
  @level-quick
  @mode-differential
  Scenario: Scene text retains printed physical size
    Given the fontPoints language-neutral vectors
    When the same print plan is projected into a millimetre scene
    Then text size equals the independent D3 unit scale
    And native TeX point dimensions retain the same physical size

  @id-native-print-style
  @level-quick
  @mode-differential
  Scenario: Native print style remains a backend customization
    Given language-neutral TikZ style strings on all six print plan item variants
    When the result is admitted by the owned contract and independent AJV
    Then style text is accepted in the print plan
    And numeric and object style values and portable scene style properties are rejected

  @id-text-baselines
  @level-quick
  @mode-differential
  Scenario: Printed text admits owned vertical alignment
    Given alphabetic, middle, top and bottom text baseline vectors
    When complete plans are admitted by the owned contract and independent AJV
    Then all four text baselines are admitted
    And unknown baselines and baseline properties on rectangles are rejected

  @id-font-families
  @level-quick
  @mode-differential
  Scenario: Text font families remain an owned portable contract
    Given nonempty tracked and custom font family names on text plans and scenes
    When the owned contract and independent AJV admit the results
    Then the font family names are preserved
    And empty and numeric font names and font properties on rectangles are rejected

  @id-native-chrome-paints
  @level-quick
  @mode-differential
  Scenario: Native chrome paints are explicit inference theme values
    Given resolved native foreground and border paints in the print theme
    When the owned closed contract and independent AJV admit the result
    Then authored hexadecimal chrome paints are preserved
    And missing role paints, empty strings and numeric paints are rejected

  @id-semantic-and-text-boundary
  @level-quick
  @mode-differential
  Scenario: Semantic inference and native text output are separate closed contracts
    Given a language-neutral chart snapshot with its semantic and native result key sets
    When the snapshot is inferred semantically and as native text without mutating the input
    Then each result is admitted by its own contract and refused by the other, as independent AJV decides
