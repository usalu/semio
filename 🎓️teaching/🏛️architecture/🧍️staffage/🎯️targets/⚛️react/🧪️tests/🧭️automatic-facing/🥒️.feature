Feature: Automatic facing from signed travel
  Scenario: Backpedal receives a backward default
    Given an automatic-facing route using an authored clip with negative forward velocity and no lateral velocity
    When the route is sampled
    Then the actor faces opposite the local path tangent
    And route progress and clip playback rate remain positive

  Scenario Outline: Explicit facing wins over inference
    Given a clip with <motion> signed forward travel
    And the reader explicitly selects <facing> facing
    When the route is sampled
    Then the actor uses <facing> facing
    And an opposite motion is identified rather than presented as speed matched
    Examples:
      | motion   | facing   |
      | negative | forward  |
      | positive | backward |

  Scenario: Mixed phases resolve independently with a stationary action
    Given an automatic-facing route changes from positive to negative signed travel at an anchor
    And a stationary action occurs at that anchor
    When the action plays
    Then it retains the incoming forward facing
    And the next travel phase faces backward

  Scenario: Unknown and lateral profiles are not guessed
    Given an automatic-facing route with unknown, conflicting, lateral or internally reversing motion
    When the route is sampled
    Then the reader sees that direction and speed matching are not established
    And the fallback keeps route progress positive

  Scenario: Facing settings survive sharing and scene export
    Given automatic and explicitly overridden travel phases
    When the playground is shared or exported
    Then the settings survive a round trip
    And independently decoded scene position and orientation match the route samples
