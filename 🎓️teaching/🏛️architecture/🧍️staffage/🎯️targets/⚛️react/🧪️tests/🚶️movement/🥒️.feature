Feature: Movement along a path
  Scenario: Travel at constant speed along a smooth path
    Given a placement at 0,0 with waypoints 3,0 and 3,4
    When the timeline is halfway through its 14 second window
    Then its position agrees with arc-length sampling of the smooth curve
    And its heading follows the curve tangent
  Scenario: Automatic duration follows the route length
    Given a route with automatic timing and a positive travel speed
    Then its duration is the smooth route length divided by that speed
  Scenario: Waypoints on a ground boundary
    Given all waypoints lie inside the ground bounds
    Then every route sample stays inside the ground bounds
  Scenario: Hold at the ends of the window
    Given a placement at 0,0 with waypoint 3,0
    Then it is at 0,0 before its window and 3,0 after it
