Feature: Rotation, overlap legality and formations of the 5-1 and the beach pair
  A language-agnostic specification; the seeded vectors and the shapely oracle live in 🧫️fixtures/🔄️rotation/🔣️.json.
  Frame: metres, origin at the court centre on the floor, x toward the opponent (net at x = 0), y up, z to the right of a player on our side facing the net.

  Scenario Outline: Side-out rotation <from>
    Given the 5-1 rotation named by the setter zone <from>
    When our team wins the rally on the opponent's serve
    Then every player moves one zone clockwise (2 to 1, 1 to 6, 6 to 5, 5 to 4, 4 to 3, 3 to 2)
    And the new rotation is <to>

    Examples:
      | from | to |
      | S1   | S6 |
      | S6   | S5 |
      | S5   | S4 |
      | S4   | S3 |
      | S3   | S2 |
      | S2   | S1 |

  Scenario: Six side-outs return to the start
    Given the rotation S1
    When six side-outs happen
    Then the rotation is S1 again and every player has stood in every zone once

  Scenario: The libero never plays in the front row
    Given any rotation and any phase
    When the libero replaces the middle blocker
    Then the libero stands in zone 1, 5 or 6 only
    And the middle blocker in the front row is never replaced
    And the middle blocker in zone 1 serves without the libero

  Scenario Outline: Overlap of the receiving team at the service hit in <rotation>
    Given the serve-receive formation of <rotation> in the catalog
    When the positions are checked with a margin of 0.1 m under FIVB 2025-2028 rule 7.4
    Then no front-row player is as far from the net as the back-row player of the same lane
    And each row stands in the order 4, 3, 2 and 5, 6, 1 from left to right
    And everybody stands inside the half court

    Examples:
      | rotation |
      | S1       |
      | S2       |
      | S3       |
      | S4       |
      | S5       |
      | S6       |

  Scenario Outline: The serving team is free in <rotation>
    Given the serving formation of <rotation> in the catalog
    When the positions are checked at the service hit
    Then only the court boundary applies: everybody except the server stands inside the half court and the server stands behind the end line
    And the rotational order may be broken because the players wait in base defence and the back-row setter is already releasing toward the target

    Examples:
      | rotation |
      | S1       |
      | S2       |
      | S3       |
      | S4       |
      | S5       |
      | S6       |

  Scenario: Seeded random position sets equal the shapely oracle
    Given 600 seeded position sets for receiving and serving teams, half uniform in and around the half court and half jittered around catalog formations
    When the owned module and the shapely half-plane oracle list the violations of each set (rotational order and boundary for the receiving team, boundary only for the serving team)
    Then both lists are equal for every set

  Scenario: Where do I start and where do I go next
    Given the rotation S1 and the role setter in the serve-receive phase
    When the player view is asked
    Then the start is the setter position in zone 1 behind OH1
    And the path leads over the transition to the setter target between zones 2 and 3, 0.5 to 1 m off the net
    And the explanation is available in English and German

  Scenario: The beach pair switches sides
    Given a beach match
    When the points played in total reach a multiple of 7 in sets 1 and 2, or of 5 in set 3
    Then the teams switch sides
