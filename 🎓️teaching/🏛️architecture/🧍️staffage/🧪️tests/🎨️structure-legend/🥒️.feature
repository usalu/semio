@capability-staffage-structure-legend
@oracle-d3-staffage-structure-legend
@comparison-ordered-json-v1
Feature: The structural legend is normalised over its range
  Stops are normalised 0…1 over [min, max]; zero grey sits at its normalised position, compression warm and tension cool. A one-sided pressure ramp runs from grey to strong compression.

  THE REFERENCE is d3-scale `scaleLinear` for the normalised position of zero and d3-array `extent` and `max` for the range of the included members; the colour order is the statement of the feature.

  @id-diverging-ramp
  @level-quick
  @mode-differential
  Scenario: A diverging ramp has grey at the normalised zero
    Given axial forces of -300 N and 100 N in one member
    When the axial legend is built with the auto range
    Then the range is -300 to 100, the stops lie in [0, 1] in ascending order, the first is strong compression, the last strong tension and grey sits at 0.75

  @id-fixed-and-pressure
  @level-quick
  @mode-differential
  Scenario: A fixed range and a one-sided pressure ramp
    Given the same result and a contact pressure of 5000 Pa
    When the axial legend is fixed to -100 and 100 and the contact-pressure legend is built
    Then grey sits at 0.5, and the pressure ramp runs from grey to strong compression in Pa

  @id-included-members
  @level-quick
  @mode-differential
  Scenario: The range comes from the included members only
    Given a second member with an axial force of 900 N
    When the auto range is taken with and without a filter for the first member
    Then the maximum is 900 for both members and 100 for the filtered legend

  @id-fixed-pressure
  @level-quick
  @mode-differential
  Scenario: A fixed contact-pressure range has no floor
    Given the fixed range 0 to 0.5
    When the contact-pressure legend is built
    Then the range is 0 to 0.5

  @id-zero-span
  @level-quick
  @mode-differential
  Scenario: A zero span collapses to the grey stop
    Given a result without reactions and members
    When the shear legend is built
    Then it has the single grey stop at 0
