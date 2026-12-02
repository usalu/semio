Feature: Authored human motion remains mechanically continuous

  Scenario: Beach volleyball ready position
    Given the beach volleyball player holds a ready stance
    When the hips lower 25 mm and rise again
    Then each heel and forefoot moves less than 1 mm

  Scenario Outline: Beach volleyball crossover
    Given the beach volleyball player crosses to the <direction>
    When one leg passes the supporting leg
    Then the support foot stays within 3 mm of the sand
    And the swinging heel and forefoot clear 50 mm in mid-swing
    Examples:
      | direction |
      | left      |
      | right     |

  Scenario Outline: In-place running in sand
    Given the beach volleyball player performs <clip> at <speed> m/s
    When 240 instants of a cycle are reconstructed on the moving court
    Then stance height error is below 5 mm and stance drift is below 12 mm
    And both feet clear the sand by 25 mm during mid-flight
    Examples:
      | clip | speed |
      | jog  | 2.4   |
      | run  | 3.2   |

  Scenario Outline: Recovery after a beach volleyball save
    Given the beach volleyball player performs <clip>
    When the heels, forefeet, knees, sternum and palms are tracked
    Then no tracked landmark penetrates more than 12 mm
    And every declared support stays within 22 mm of the sand
    Examples:
      | clip      |
      | sprawl    |
      | sand-dive |

  Scenario: A child jumps vertically from a crouch
    Given the running child performs the standing jump
    When the segment mass centres are carried by their native bone frames
    Then total mass-centre displacement across ground contact is under 1 mm
    And airborne heights follow the gravitational parabola within 4 mm
    And horizontal takeoff and landing positions differ by less than 5 mm

  Scenario Outline: Weight transfer during a walk
    Given <figure> performs <clip>
    When every contact onset and release is sampled on both sides
    Then the root moves less than 0.5 mm across a 0.2 microsecond interval
    Examples:
      | figure                 | clip        |
      | pregnant-person        | waddle-walk |
      | person-pushing-bicycle | push-walk   |
      | parent-with-stroller   | push-walk   |

  Scenario Outline: Standing stretch
    Given <figure> performs <clip>
    When the right leg lifts and returns
    Then each declared foot support stays within 10 mm of the floor
    And its horizontal displacement stays below 15 mm in each support span
    Examples:
      | figure            | clip            |
      | jogger            | stretch         |
      | person-stretching | stretch-routine |

  Scenario Outline: Indoor volleyball support
    Given the indoor volleyball player performs <clip>
    When the court moves at <forward> metres per second forward and <left> metres per second left
    Then each planted foot anchor travels less than 5 mm during its support span
    And it stays within 4 mm of the floor
    Examples:
      | clip            | forward | left |
      | ready-stance    | 0       | 0    |
      | walk            | 1.4     | 0    |
      | jog             | 3       | 0    |
      | run             | 5.5     | 0    |
      | backpedal       | -2      | 0    |
      | shuffle-left    | 0       | 1.5  |
      | shuffle-right   | 0       | -1.5 |
      | crossover-left  | 0       | 2.6  |
      | crossover-right | 0       | -2.6 |

  Scenario Outline: Stationary work and dance
    Given the <subject> performs <action>
    Then the active heel and forefoot supports stay within 8 mm horizontally and 6 mm vertically
    And the motion preserves <cue>
    Examples:
      | subject | action | cue |
      | worker-carrying-box | squat-lift | box base raised at least 550 mm after lift-off |
      | photographer-with-camera | crouch-and-shoot | body lowers at least 350 mm with camera hand within 180 mm of the nose |
      | construction-worker-with-shovel | dig-cycle | blade remains in the soil until 1.9 s then rises above 800 mm for the toss |
      | dancer | plies-and-rises | hips lower at least 90 mm in plié and heels rise at least 90 mm on relevé |
      | person-hanging-laundry | hang-shirt | hands lift over 850 mm while the basket stays grounded |

  Scenario Outline: Beach jumping approach and landing
    Given the beach player performs <clip> with the original ball or block event
    Then the active heel and forefoot supports move at most 8 mm horizontally and 6 mm vertically
    And the mass centre remains within 5 mm of the gravitational flight arc and 12 mm of its horizontal line
    Examples:
      | clip |
      | approach-spike |
      | tip |
      | cut-shot |
      | roll-shot |
      | pokey |
      | block-jump |
      | swing-block-jump |
      | jump-serve |
      | jump-float-serve |

  Scenario Outline: Standing beach serve, set, pass and signal
    Given the beach player performs <clip>
    Then every declared supporting foot stays within 8 mm of its planting point and 6 mm of the ground
    Examples:
      | clip |
      | float-serve |
      | topspin-serve |
      | sky-ball-serve |
      | underhand-serve |
      | overhand-set |
      | back-set |
      | bump-set |
      | forearm-pass |
      | dig |
      | hand-signal |
      | celebrate |

  Scenario: Beach pancake save
    Given the player lunges from the back foot onto the front foot
    Then the right palm slides at least 35 mm along the sand and the ball centre lies 132–145 mm above it at 0.9 s
    And the stationary supports retain their ground positions

  Scenario Outline: Beach travelling footwork
    Given the simulator advances <clip> at <x> metres per second forward and <z> metres per second left
    Then active supports move at most 5 mm relative to the sand and rise at most 4 mm
    Examples:
      | clip | x | z |
      | walk | 1.4 | 0 |
      | backpedal | -1.5 | 0 |
      | shuffle-left | 0 | 1.25 |
      | shuffle-right | 0 | -1.25 |
      | crossover-left | 0 | 2.4 |
      | crossover-right | 0 | -2.4 |
      | swing-block-close | 0 | 2.4 |
      | side-switch-walk | 0 | 0 |

  Scenario: Beach player switches sides
    Given the beach player walks across the sand using planted root motion
    Then one 1.1 second cycle advances 1.5717 metres

  Scenario: Volleyball breathing preserves a planted hand or foot
    Given either volleyball player inhales during a declared support
    When the shirt and waist expand in any rendition
    Then the planted hand or foot stays at its authored world position
    And the chest and abdomen surfaces move with the tidal volume

  Scenario: An ollie transfers from rolling wheels to the tail and returns to both trucks
    Given a rider crouches on a level board
    When the front wheels lift and the tail strikes the road
    Then the tail stays on the road until release at 0.65 seconds
    And the rider and board travel ballistically for 0.35 seconds
    And both soles follow the grip surface as the front shoe guides the nose
    And both trucks touch down at 1.0 seconds before the knees absorb the landing

  Scenario: The volleyball ground wash follows an approaching player
    Given either volleyball player advances or jumps in Aquarell
    Then the wash follows the horizontal hip travel in plan, front and elevation at all four scales
    And the wash stays at its original floor height

  Scenario: The indoor volleyball player transfers support through attacks, serves, blocks and dives
    Given the indoor action retains its named ball and footing events
    When a planted heel releases onto the forefoot or the player jumps
    Then the active sole and palm follow their declared floor contacts
    And the body follows the ballistic reference during declared flights
    And the hitting hand retains the authored ball-contact position relative to the pelvis
    And the pancake ball strikes the dorsum at 0.9 seconds during the right palm slide

  Scenario: The rolling suitcase carries its winding through a walking loop
    Given its axle moves forward one stride of 1.223971 metres
    When the 38.96 mm tread radius reaches a second walk cycle
    Then the wheel has turned five times relative to the road during the first cycle
    And the shell inclination and every styled tread preserve the same rolling contact

  Scenario: The skateboard accelerates through a grounded push and returns the shoe to the grip
    Given the skateboard advances nine 27 mm wheel turns in two seconds
    When the push cycle plays over three complete laps
    Then the right sole stays on its road contact during the push
    And all four wheel patches remain on the road while the rims roll
    And the front shoe stays on the grip surface throughout the cycle

  Scenario: The suitcase transfers from its feet to the pair of wheels
    Given the three-second tilt starts with the trolley upright
    When the two feet release at 0.8 seconds and the body tips backwards
    Then the wheels roll on the road and the left hand stays on the handle

  Scenario: The pregnant person's back stretch keeps a standing base
    Given the heels and balls of both feet support two full breathing cycles
    Then their horizontal positions remain fixed as the lumbar spine extends

  Scenario: Beach defenders step out of a dive after a genuine body slide
    Given the sprawl and sand dive retain their original forearm ball touches
    When the right knee supports the player until the first recovering foot plants
    Then the other foot steps under the body before the first foot takes its final step
    And each declared foot placement moves less than five millimetres
    And the mass centre follows a free-flight parabola from the sand dive push to landing
