Feature: Route animation phases
  Scenario: Travel speed and clip changes follow path distance
    Given a six metre route at two metres per second
    And a second clip starts halfway along the route
    Then the route takes three seconds
    And the second clip begins after one and a half seconds
    And turning off automatic timing restores the authored duration
    And the route settings survive storage and sharing

  Scenario: Author distinct clip boundaries on the timeline
    Given a moving actor with a clip phase halfway along its path
    When another clip phase is added
    Then its boundary occupies an available gap instead of hiding the first phase
    When the second boundary is moved with a timeline keyboard slider
    Then a boundary already occupied by another phase cannot replace it
    And the planar and 3D views use the same reordered clip sequence
