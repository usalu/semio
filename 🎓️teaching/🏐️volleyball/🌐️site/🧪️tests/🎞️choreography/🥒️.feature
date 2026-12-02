Feature: The rally on the stage is a valid, deterministic choreography
  The rally module plans and choreographs the next rally; the site cuts it at the decision boundary and resumes the chosen result through the decisive action, point, side-out and walk to the next start.

  Scenario Outline: Every setup of the catalog has a preview
    Given the <discipline> setup in rotation <rotation> and our team <phase>
    When the preview is built
    Then the preview satisfies the invariants of the schema and ends at the serve contact
    And both teams are on the court, the reader's role among them, and the serve is captioned
    When a winner is chosen
    Then the valid result continues through reception, set, attack, landing and point

    Examples:
      | discipline | rotation | phase    |
      | indoor     | 1        | receives |
      | indoor     | 4        | serves   |
      | beach      | 2        | receives |

  Scenario Outline: The draft scripts the preview
    Given the outcome <outcome> and the reception <quality>
    When the preview is built
    Then the plan lands the ball on the floor
    And the timeline is valid

    Examples:
      | outcome     | quality |
      | kill        | perfect |
      | blocked     | poor    |
      | ace         | good    |

  Scenario: The result shows the consequences
    Given a decided rally won by us while receiving
    When its result is built
    Then after the landing the point, the side-out and the rotation are captioned
    And the reader's path to the next start is drawn

  Scenario: The overlap guides belong to the receiving indoor team
    Given our team receives the serve indoors
    Then seven guides show the front-back and left-right order
    And no guide is shown when we serve or on the beach

  Scenario: Labels are keys the bundles know
    Given a preview
    When its markers, arrows, guides and captions are listed
    Then every label key exists in the English and German bundles

  Scenario: A technique demo leaves the contact with the catalog's speed
    Given any technique of the catalog in a discipline it belongs to
    When its demo is built
    Then the ball leaves the contact point with the mid speed of the catalog range

  Scenario: Directed attacks clear the net and land inside the intended lane
    Given a line or cross-court spike in either discipline
    When the ball first strikes the floor across the net
    Then the line spike stays on the hitter's sideline and the cross-court spike lands on the opposite half

  Scenario: The middle quick and high outside set finish within hitting reach
    When the setter releases the ball
    Then the quick reaches the middle above the tape within half a second
    And the high outside reaches a five to six metre apex before descending to hitting height inside the antenna

  Scenario Outline: Two front-row blockers close at the pin
    Given the indoor <technique> demo
    When the middle closes with <footwork> towards the outside blocker
    Then both face the opponent, jump together and retain at least one metre of lateral clearance
    And the incoming attack meets the outside block above the tape and rebounds into the opponent's court

    Examples:
      | technique          | footwork       |
      | block-double-read  | shuffle-left   |
      | block-double-swing | swing-block-close |

  Scenario Outline: A single blocker moves to cover the hitter
    Given the <discipline> <technique> demonstration
    When its only blocker moves laterally with <footwork>
    Then the blocker plants square to the net and meets the incoming attack above the tape
    And the rebound travels back to the attacking side

    Examples:
      | discipline | technique          | footwork       |
      | indoor     | block-single-read  | shuffle-left   |
      | beach      | block-single-read  | shuffle-left   |
      | indoor     | block-single-swing | swing-block-close |
      | beach      | block-single-swing | swing-block-close |

  Scenario: Both flights of a block clear the tape
    Given a single or double block on sand or on the indoor court
    When the ball crosses the net on its way to the blocker and returns across it
    Then the entire ball clears the men's tape on both flights
    And it lands inside the attacking court

  Scenario: The indoor read and swing block share the ball centre at their common contact pose
    Given the indoor single or double read block and its swing counterpart
    When the ball reaches the blocking hand at the apex
    Then the forward distance from the touching player to the ball centre agrees within 0.1 millimetres
    And the ball surface is tangent to the hand triangles within 0.5 millimetres and clears them on adjacent millisecond samples
