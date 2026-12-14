@capability-staffage-dimension-leader
@oracle-jsdom-staffage-svg
@comparison-ordered-json-v1
Feature: Overall dimension of small objects
  The value of the overall dimension never sits on its extension lines or ticks: when the span between the extension lines is shorter than the value is tall (3 mm), the value moves above the
  upper extension line on a leader, right of the ticks.

  THE REFERENCE is jsdom reading the written SVG: the text box (font size over the baseline) against the paper y of both extension lines and both ticks. The subject states the same facts from the drawing scene it depicted.

  @id-tealight
  @level-quick
  @mode-differential
  Scenario: a tealight at 1:50
    Given the tealight drawn in elevation at 1:50 with dimensions
    When the SVG is read back
    Then the extension lines are less than 3 mm apart
    And a leader lifts the label "0.04 m" above the upper extension line, right of the ticks

  @id-radiator-valve
  @level-quick
  @mode-differential
  Scenario: the thermostatic radiator valve at 1:50
    Given the same drawing of the thermostatic radiator valve
    When the SVG is read back
    Then the extension lines are less than 3 mm apart and a leader carries the label
    And the label stands clear of both extension lines and both ticks

  @id-standing-adult
  @level-quick
  @mode-differential
  Scenario: an adult at 1:50
    Given the standing adult drawn in elevation at 1:50
    When the SVG is read back
    Then the label stays between the extension lines and there is no leader
