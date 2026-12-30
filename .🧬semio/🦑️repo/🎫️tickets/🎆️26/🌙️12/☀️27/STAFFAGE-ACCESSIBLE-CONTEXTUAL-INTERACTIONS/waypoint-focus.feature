Feature: Keep focus while editing waypoints on a floor plan

  Scenario: Remove a waypoint using the context menu
    Given a selected placement with two waypoints on the Plan stage
    When I open the first waypoint menu and activate Remove waypoint
    Then focus is on the one remaining waypoint
    And that waypoint is selected

  Scenario: Remove the final waypoint from the keyboard
    Given a selected placement with one focused Plan waypoint
    When I press Delete
    Then there are no waypoints
    And focus is on the selected placement

  Scenario: Lose pointer capture while moving a waypoint
    Given a selected placement and a visible waypoint drag preview
    When the waypoint loses pointer capture before release
    Then the preview is discharged
    And the stored waypoint and share address stay unchanged
