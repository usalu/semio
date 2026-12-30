@capability-staffage-phenology
@oracle-numpy-staffage-phenology
@comparison-ordered-json-v1
Feature: Conceptual house planting follows site weather and the selected day

  @id-house-phenology-shift
  @level-quick
  @mode-differential
  Scenario: Bounded heat accumulation shifts a reference flower window
    Given synthetic normal and altered daily mean temperatures
    When the closest accumulated warmth day is found within the bounded window
    Then the resulting shifts match the independent numpy cumulative sums

  @id-house-phenology-states
  @level-quick
  @mode-differential
  Scenario: Plant states stay bounded and retain species-specific seasonal differences
    Given the eight house planting palettes and their authored flower months
    When each day of the year is evaluated
    Then foliage and flowering use bounded quarter steps, evergreen foliage persists, and the spring bulb rests after flowering
