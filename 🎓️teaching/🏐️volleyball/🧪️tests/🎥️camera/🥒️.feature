Feature: Camera rigs of the volleyball scene
  A language-agnostic specification; the numpy and scipy oracle is in 🐍️.py and writes 🧫️fixtures/🎥️camera/🔣️.json.

  Scenario: Matrices equal independent implementations
    Given 24 seeded eye, target and up triples and 24 seeded projections
    When the look-at, perspective and orthographic matrices are built
    Then each equals numpy and gl-matrix to 1e-12

  Scenario: The spring equals the differential equation
    Given 12 seeded springs with rates from 2 to 25 per second
    When they are advanced to 0.05, 0.1, 0.25, 0.5, 1 and 2 seconds
    Then position and velocity equal scipy DOP853 to 1e-8
    And advancing in halves equals advancing in one step

  Scenario Outline: A rig frames what it promises
    Given a rally snapshot with player h6 selected
    When the camera is in <rig> and has settled
    Then <promise>

    Examples:
      | rig          | promise                                                              |
      | first-person | the eyes are 1.75 m above the player and look at the ball            |
      | third-person | the camera is 4.5 m behind and 2.6 m above the player                |
      | top          | the whole court is visible, our side at the bottom, right is right  |
      | side         | the whole court is visible, our side left, the net 2.43 m high       |
      | end-line     | the camera is behind our baseline and sees the net                   |
      | broadcast    | the camera is on the sideline above the court and follows the ball   |
      | orbit        | the eye lies on the orbit sphere around the target                   |

  Scenario: Head-turn limits
    Given a player facing the net
    When the ball is behind them
    Then the head turns no more than 80 degrees sideways, 55 up and 60 down

  Scenario: Transitions
    When the rig changes
    Then the camera flies without a jump and converges within 1e-3 of the new goal
    And with reduced motion it jumps at once
