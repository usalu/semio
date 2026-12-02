Feature: The clip contract of the choreographer is derived from the staffage player assets
  A language-agnostic specification; the derived numbers live in 🗂️catalog/🎞️clips/🧮️derived/🔣️.json, the authored aliases in 🗂️catalog/🎞️clips/🔗️aliases/🔣️.json, the independent re-derivation in 🐍️.py.
  Frame: metres and seconds, forward along the facing, height above the floor, left of the facing, origin at the court point the clip keeps still.

  Scenario: The contract is derived, never typed
    Given the indoor and the beach player asset
    When the contract is derived from the clip events, the ballistic phases and the evaluated anchors
    Then it equals the stored contract and validates against semio.volleyball.clips/v1
    And an independent derivation from the raw asset JSON gives the same events and the same paths

  Scenario Outline: A ball contact is a clip event with an anchor
    Given the <player> player clip <clip>
    When its first event titled "Ball contact" targets a ball anchor
    Then the contact time is the time of that event and the contact point is the evaluated position of that anchor at that time
    And a jump clip has its take-off and landing at the ends of the ballistic phase that holds the contact

    Examples:
      | player | clip           |
      | indoor | approach-spike |
      | beach  | approach-spike |
      | indoor | jump-serve     |
      | beach  | forearm-pass   |

  Scenario: The spike is touched at the real height of the player
    Given the indoor player of 1.92 m and the beach player of 1.90 m
    Then the indoor spike ball centre is about 3.09 m above the floor
    And the beach spike ball centre is more than 0.3 m lower

  Scenario: A clip authored for one side serves the other mirrored
    Given a clip whose contact reaches 0.3 m or more to one side
    When it is played mirrored
    Then forward and height stay, the left reach and the lateral travel change sign

  Scenario: A technique without a clip of the player is played by an authored alias
    Given the beach player has no back set
    Then the back set technique plays the back set clip of the player without a turn

  Scenario: The figure bake and the contract agree on the travel
    Given an in-place bake of a clip
    Then the court path it removed equals the contract travel to 2 mm

  Scenario: A right-handed underhand server steps and swings below the waist
    Given the indoor or beach underhand technique
    When the server steps forward on the left foot with the right foot grounded
    Then the left palm releases the ball before the right hand swings forward from behind the hip
    And the hitting hand meets the ball near hip height with both feet planted

  Scenario: A pancake defender slides one open hand under the falling ball
    Given the indoor or beach pancake technique
    When the ball arrives above the palm-down right hand on the court
    Then its centre is one ball radius above the back of the hand
    And the incoming ball descends and immediately rebounds upward

  Scenario: The indoor pokey meets the bent fingers during the jump
    Given the indoor player approaches and jumps for a pokey
    When the ball meets the middle finger knuckle
    Then the bent fingers present their knuckles to the ball
    And the ball centre lies one indoor ball radius from the knuckle surface

  Scenario: Beach block contact is tangent to the hand surface
    Given the beach block jump at its declared impact time
    Then the ball centre lies 130 millimetres forward of the striking palm anchor within 1 millimetre
    And the ball surface meets the posed hand within half a millimetre
    And the incoming and rebounding ball clear both hands on the adjacent millisecond samples

  Scenario: Swing blockers load and drive both arms
    Given the indoor or beach swing-block demo
    When the travelling blocker completes its final crossover, both hands have swept behind its shoulders
    And during the plant both hands pass at least 0.30 m behind their shoulders
    Then both hands drive forward of the shoulders and rise over 0.60 m by takeoff
    And the hands reach the same ball contact at the same time as the read block

  Scenario: Court placement and standalone gait transport agree
    Given an indoor or beach clip specifies its signed in-place velocity
    When every declared stance is sampled at 100 Hz
    Then the planted foot moves less than five millimetres on the court
    And the standalone world and simulator court positions agree within five millimetres
