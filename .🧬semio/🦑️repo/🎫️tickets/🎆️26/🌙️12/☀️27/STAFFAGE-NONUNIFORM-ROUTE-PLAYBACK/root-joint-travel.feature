Feature: Use authored root-joint travel on a curved route

  Scenario: A cyclist brakes using measured root displacement
    Given a cyclist has an authored non-looping braking clip whose root joint translates
    When the route uses that clip with automatic timing
    Then scene travel follows the evaluated root-joint displacement through the braking phase
    And the body is planted on the authored route without adding the local root displacement again
    And manual route timing is still available
