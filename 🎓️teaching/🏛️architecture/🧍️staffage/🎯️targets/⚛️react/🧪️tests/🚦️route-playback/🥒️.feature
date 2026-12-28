Feature: Authored nonuniform route playback
  Scenario: City car begins with an authored stop and acceleration
    Given a route as long as the car clip's authored root travel
    When the route runs automatically at its authored mean speed
    Then the route position follows the clip root displacement at each instant
    And the animation and route hold their endpoints

  Scenario: Manual route timing
    Given automatic timing is disabled
    When the same route is played
    Then position retains its existing linear time mapping

  Scenario: A selected clip phase begins at a distance anchor
    Given a phase at half of the route
    When playback crosses that phase
    Then position is continuous and the selected clip changes at the anchor

  Scenario: A phase has no authored travel
    Given the first half of a route uses a vehicle clip with an authored idle and acceleration
    And the second half uses a clip without an authored travel profile
    When the route plays automatically
    Then the first phase retains its idle and acceleration
    And the second phase starts at the same distance anchor and travels at the selected constant speed
    And the baked position matches both phases

  Scenario: A final movement clip continues after the last waypoint
    Given the last phase parks a car at the route endpoint and then opens the tailgate
    When the car reaches the last waypoint
    Then its position remains at that waypoint
    And the tailgate animation still plays through its authored endpoint

  Scenario: A paused placement
    Given a placement is held at a clip instant
    When the scene clock advances
    Then its route position and animation remain held

  Scenario: Forward travel in front elevation
    Given a vehicle travelling forward with no sideways motion
    When the route plays and the front elevation is exported
    Then both the live and exported vehicle stay at the same horizontal position
