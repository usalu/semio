Feature: Readable validation for movement phase boundaries

  Scenario: A phase cannot start where another phase begins
    Given a route with animation phases at 0.25 and 0.50
    When I enter 0.25 for the second boundary
    Then the second boundary is invalid with a message describing the duplicate
    And the stored second boundary remains at 0.50
    When I leave the field
    Then the attempted value and explanatory message are still visible
    When I enter 0.75
    Then the second boundary is valid
    And the stored second boundary becomes 0.75

  Scenario: A phase boundary must be inside the route
    Given a route with an animation phase at 0.50
    When I enter a boundary of 1
    Then the boundary is invalid with an explanation containing the valid range
    When I press Escape
    Then the boundary displays its stored value 0.50
    And the error is cleared
