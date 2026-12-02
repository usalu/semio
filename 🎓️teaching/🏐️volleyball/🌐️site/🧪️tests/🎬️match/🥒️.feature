Feature: The match of a session follows the rules of rotation and scoring
  The reader's decisions after each rally are the log of the match. The match is the rally module's: `StartMatch` from the setup, `PlayRally` for every decision. A numpy oracle in 🐍️.py computes score, rotation and server independently.

  Scenario Outline: A side-out rotates the 5-1 one zone clockwise
    Given the 5-1 in rotation <from> and our team receives
    When we win the rally
    Then we score, we serve and the rotation is <to>

    Examples:
      | from | to |
      | S1   | S6 |
      | S2   | S1 |
      | S3   | S2 |
      | S4   | S3 |
      | S5   | S4 |
      | S6   | S5 |

  Scenario Outline: The rules decide which side can win an outcome
    Given our team <role> the serve
    When the first attack ends as <outcome>
    Then only <winner> can win the rally

    Examples:
      | role     | outcome     | winner       |
      | receives | kill        | us           |
      | receives | blocked     | them         |
      | receives | ace         | them         |
      | receives | serve-error | us           |
      | serves   | kill        | them         |
      | serves   | ace         | us           |
      | serves   | dug         | either side  |

  Scenario: Undo is a replay that reuses what it holds
    Given a match of five decisions
    When the last decision is undone
    Then the states are those of the first four decisions and no rally was played again

  Scenario: A replay reports progress and can be cancelled
    Given a shared link with several decisions
    When it is replayed
    Then progress goes from zero to one
    And cancelling stops it with the signal's reason

  Scenario: The match ends with the last set
    Given a one-set match
    When we win twenty-five rallies in a row
    Then the match is won by us and no further decision is accepted

  Scenario: Every start of the catalog is legal
    Given any setup of the catalog and any role
    When the match starts
    Then the formation breaks neither the overlap rule nor the court boundary
    And the role's explanation exists in English and German

  Scenario: A decision continues the rally without skipping its decisive action
    Given a preview with no outcome or a dug ball
    When the preview reaches the serve and the reader chooses a winner
    Then before and at the serve the preview and selected rally have the same ball and player positions, facing, clips and pose phases
    And the selected rally continues from that same frame
    And the decisive attack, landing and any side-out rotation follow

  Scenario: A determined point is already shown in the preview
    Given a preview with a fixed winning outcome
    When the ball lands and the reader confirms its winner
    Then the result continues at the landing and shows the point and any rotation
