Feature: Attack support spacing
  Scenario: Indoor players prepare approaches and cover the hitter
    Given the receiving team is in rotation one and the outside hitter attacks
    Then the other players use their transition positions
    And the setter and hitter keep their contact assignments
    And the support positions are at least 0.9 metres apart

  Scenario: Beach partners retain their contact assignments
    Given a beach pair passes, sets and attacks
    Then neither player receives an additional support target

  Scenario: Two blockers form a close block without intersecting
    Given the lead blocker has a fixed ball contact
    Then the other blocker stands at least 1 metre away on the same net line
    And near either antenna the pair stays inside the sidelines when possible
    And the lead ball contact remains fixed
