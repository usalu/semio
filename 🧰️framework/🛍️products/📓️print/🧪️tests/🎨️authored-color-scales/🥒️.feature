@capability-viz-scale-color-authored
@oracle-d3-scale
@comparison-viz-probe-v1
Feature: Authored continuous and color scales resolve as d3 resolves them
  Chart inference resolves authored scale kinds, ranges, controls, fallbacks and paints. d3-scale, d3-interpolate, d3-color, d3-time and d3-shape compute the same ranges, ticks, fallbacks, gaps and nice domains independently.

  @id-color-scale-contract
  @level-quick
  @mode-differential
  Scenario: Authored scale kinds and controls
    Given the neutral numeric and color range specifications
    When chart inference resolves their ranges
    Then the outputs equal independent D3 scales

  @id-preset-paints
  @level-quick
  @mode-differential
  Scenario: Preset paints retain CSS color and precise alpha
    Given the language-neutral presetPaints vectors
    When chart inference emits each preset paint definition
    Then the resolved RGB and registered alpha equal independent d3-color

  @id-utc-intervals
  @level-quick
  @mode-differential
  Scenario: Authored UTC intervals control ticks
    Given the language-neutral controls vectors
    When each authored calendar interval generates ticks
    Then day, week, month, year and reversed automatic intervals equal d3-time and d3-scale

  @id-scale-unknown-contract
  @level-quick
  @mode-differential
  Scenario: Missing scale inputs honor authored fallbacks
    Given the language-neutral unknown input vectors for every supported scale family
    When null, missing, NaN, invalid strings, booleans and empty strings are mapped
    Then numeric and color fallbacks equal independent D3 scales
    And band and point reject unknown configuration through both owned and AJV admission

  @id-missing-render-contract
  @level-quick
  @mode-differential
  Scenario: Missing coordinates create gaps and nullable paints are omitted
    Given the language-neutral missing rows and nullable paint fallback cases
    When the canonical asynchronous worker resolves the chart
    Then points and line gaps equal independent D3 scales and shapes
    And absent and null fill or stroke are omitted from the admitted output

  @id-nice-scale-contract
  @level-quick
  @mode-differential
  Scenario: Derived nice scales retain authored tick controls
    Given the neutral nice vectors for numeric and color continuous scale kinds
    When the canonical scale is derived through nice twice
    Then domain and range equal independent D3 nice arithmetic
    And explicit tick values, authored counts, formats and unknown fallback survive
