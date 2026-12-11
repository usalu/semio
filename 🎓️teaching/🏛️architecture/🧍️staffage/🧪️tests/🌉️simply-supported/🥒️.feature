@capability-staffage-simply-supported
@oracle-anastruct-staffage-simply-supported
@comparison-ordered-json-v1
Feature: Simply supported beam structural solution
  A language-agnostic specification of the simply supported case: a 4 m steel beam with a pin at x = 0 and a roller restraining vertically at x = 4 m, a self-weight UDL of 1000 N/m and a 5000 N point load at midspan.

  THE REFERENCE is anastruct, a finite-element solver: the python side builds the same two-element system, solves it and states reactions, maximum moment and midspan deflection; the stations of the moment diagram and the closed forms are stated beside them. The owned solver states the same values rounded, after asserting its own tolerances against the fixture (0.5 % of anastruct, 1e-4 of the closed form).

  @id-reactions
  @level-quick
  @mode-differential
  Scenario: The load is split evenly between pin and roller and the beam is in equilibrium
    Given the beam with pin and roller, the self-weight and the midspan load
    When the structure is solved quasi-statically
    Then both reactions equal 4500 N, the pin carries no horizontal force or moment, and force and moment residuals vanish

  @id-maximum-moment
  @level-quick
  @mode-differential
  Scenario: The maximum sagging moment is at midspan
    Given the solved beam
    When the stations of the moment diagram are read
    Then the maximum is q·L²/8 + P·L/4 = 7000 N·m within 0.5 % of anastruct, there are two stations at midspan

  @id-station-moments
  @level-quick
  @mode-differential
  Scenario: The moment matches the closed form at the stations
    Given the stations at 0.5, 1, 2 and 3 m
    When the moments are read
    Then they equal the closed-form moments

  @id-shear-jump
  @level-quick
  @mode-differential
  Scenario: The shear drops by the midspan load
    Given the two stations at midspan
    When the shears are subtracted
    Then the shear drops by 5000 N across the point load

  @id-midspan-deflection
  @level-quick
  @mode-differential
  Scenario: The midspan deflection equals 5qL⁴/384EI + PL³/48EI
    Given the deflection curve of the beam
    When it is read at midspan and at the ends
    Then the midspan deflection is within 0.5 % of anastruct and 1e-4 of the closed form, and the ends do not deflect

  @id-self-weight
  @level-quick
  @mode-differential
  Scenario: The uniform self-weight is discretised into at least 16 sub-forces
    Given the segment weights of the solution
    When they are counted and summed
    Then there are at least 16, they sum to 4000 N and the centre of mass is at 2 m
