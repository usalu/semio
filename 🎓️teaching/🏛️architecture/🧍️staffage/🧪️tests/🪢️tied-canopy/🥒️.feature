@capability-staffage-structure-canopy
@oracle-anastruct-staffage-structure
@comparison-staffage-structure-v1
Feature: Tied canopy structural solution
  A 2 m canopy has a pin at the wall and a roller restraining along a rod from the tip to a wall point 1 m above, a self-weight load of 800 N/m and a 500 N point load at midspan. THE REFERENCE is anastruct: a beam of two elements and a truss element for the rod, hinged at both wall points.

  @id-rod-tension
  @level-quick
  @mode-differential
  Scenario: The rod reaction acts only along the rod
    Given the canopy solved quasi-statically
    When the reaction at the rod support is resolved along and across the rod
    Then the tension equals the anastruct truss axial force and the closed form and nothing acts across the rod

  @id-pin-reaction
  @level-quick
  @mode-differential
  Scenario: The pin reaction equals the anastruct pin reaction
    Given the canopy solved quasi-statically
    When the reaction at the wall pin is read
    Then both components equal the anastruct pin reaction

  @id-equilibrium
  @level-quick
  @mode-differential
  Scenario: The canopy is in equilibrium
    Given the canopy solved quasi-statically
    When the residual of forces and moments is read
    Then it vanishes

  @id-canopy-axial
  @level-quick
  @mode-differential
  Scenario: The canopy carries a constant axial compression
    Given the interior stations of the canopy
    When their axial force is read
    Then it is the horizontal rod component of the anastruct beam and negative everywhere

  @id-support-moments
  @level-quick
  @mode-differential
  Scenario: The bending moment vanishes at both supports
    Given the stations at the pin and at the tip
    When their bending moment is read
    Then it is zero
