Feature: Event-sourced rally, scoring, rotation and choreography
  A language-agnostic specification; the seeded vectors and the numpy/shapely oracle live in 🧫️fixtures/🎬️rally/🔣️.json and 🧫️fixtures/🎬️rally-choreo/🔣️.json.
  Frame: metres, origin at the court centre on the floor, x toward the opponent (net at x = 0, our side x < 0), y up, z to the right of a player on our side facing the net.

  Scenario: A command is decided against the log and answers events
    Given the state projected from the event log
    When PlayRally is decided with the choices serve technique, reception quality, set choice, attack outcome and winner
    Then the events are RallyStarted, ContactMade, BallCrossedNet and BallLanded in time order, then PointAwarded and its consequences
    And every event has the envelope version 1, a gap-free seq and an id
    And deciding the same command twice gives the same events

  Scenario: Undo replays the log without the last rally
    Given a log of three rallies
    When the last rally is undone
    Then the state equals the state after two rallies and the stored log is shorter

  Scenario Outline: Rally point scoring
    Given a <discipline> match of best of <bestOf>
    When a team reaches <points> points with a lead of two
    Then it wins the set and the next set starts with the other team serving first

    Examples:
      | discipline | bestOf | points |
      | indoor     | 5      | 25     |
      | indoor     | 5      | 15 in the 5th set |
      | beach      | 3      | 21     |
      | beach      | 3      | 15 in the 3rd set |

  Scenario: A side-out rotates the winner by one zone
    Given the receiving team wins the rally
    Then SideOut and Rotated follow the point and the winner serves from zone 1 of the new rotation
    And the serving team that wins the rally does not rotate

  Scenario: Sides switch
    Given a beach match
    Then the sides switch after every 7 points in sets 1 and 2 and every 5 points in the deciding set
    And an indoor match switches in the deciding set when the first team reaches 8 points
    And every match switches after every set

  Scenario Outline: Contacts are on the contact anchor
    Given the choreography of a rally with outcome <outcome>
    Then at every contact the ball is within 15 cm of the contact anchor of the player within one frame
    And the player's clip time is the contact time of the clip

    Examples:
      | outcome    |
      | kill       |
      | blocked    |
      | dug        |
      | error      |
      | ace        |
      | serve-error|

  Scenario: Players move like players
    Given any choreographed rally
    Then no player moves faster than 6 m/s or accelerates harder than 14 m/s squared
    And nobody arrives late at a goal
    And no player stands on the other half until the ball has landed

  Scenario: Start formations are legal
    Given the first and the last frame of a timeline
    Then the receiving team stands in rotational order and both teams stand inside their half
    And the last frame is the start formation of the next rally after the rotation

  Scenario: The net is cleared
    Given every crossing of the net plane by the ball
    Then the bottom of the ball is at least 15 cm above the tape

  Scenario: Determinism and cancellation
    Given the same state, plan and seed
    Then the timeline is identical
    And an aborted signal stops the choreographer with its reason

  Scenario: Players pass without occupying each other's floor space
    Given a rally followed by its rotation or change of ends
    When players cross between consecutive player keys
    Then their centres stay more than 0.52 metres apart

  Scenario: Opponents lower their arms and recover from the net after the point
    Given a setter and opposing middle blocker beside the net at an indoor kill
    When they prepare for the following serve on their respective sides
    Then their roots keep the 1.32 metre clearance measured for their arm poses

  Scenario: Players pass outside the padded poles when changing ends
    Given a beach side change and the shared net with poles 5.5 metres from centre
    When the four athletes follow their tracks around the net
    Then every interpolated segment clears both pole centres by more than one metre
    And every net-plane crossing is more than 6.5 metres from the court centre

  Scenario: A setter recovering from a quick set clears the opposing block
    Given a setter moving along the net and an opposing middle blocker performing a block jump
    When their hands would intersect during the setter's recovery
    Then the setter yields on their own side while the block and the attack retain their contact anchors

  Scenario: A beach hitter accelerates smoothly through the setter’s contact
    Given a women’s beach match with both sides in rotation one and the home side serving a sky ball
    When a good pass leads to a quick set and the away hitter scores with a cut shot
    Then in the 100 ms before and after the set the hitter’s horizontal acceleration stays within 14 m/s squared at every timeline key

  Scenario: A beach blocker can turn after landing without striking an opponent across the net
    Given a rotation-one beach rally with a dig and counterattack on either net height and either serving side
    When the blocker lands and turns out of the jump into ready stance
    Then the opposing front players remain more than 1.44 metres apart throughout the recovery blend

  Scenario Outline: Crossing teammates leave room for their actual body poses
    Given the indoor rally <rally> and teammates <teammates>
    When their floor tracks are sampled across <interval in seconds>
    Then even between keys their centres remain farther apart than <minimum in metres> metres
    And contact clips and start formations retain their planned positions

    Examples:
      | rally                  | teammates     | interval in seconds | minimum in metres |
      | indoor-shuffle-passing | home OPP, MB1 | 5.20 to 5.69        | 1.34              |
      | indoor-shuffle-walk    | home OPP, OH2 | 4.10 to 4.17        | 1.34              |
      | indoor-setter-spike    | home S, MB1   | 6.50 to 6.57        | 1.46              |
