Feature: Ordered stationary actions on a route
  Scenario: A wait holds the actor without changing adjacent travel
    Given a 10 metre route with constant travel at 2 metres per second
    And a 3 second stationary action at half the route
    When the route is sampled at 2.5, 4 and just before 5.5 seconds
    Then its distance is 5 metres at each sample
    And the action clip plays at 0, 1.5 and nearly 3 seconds
    And the route reaches 10 metres at 8 seconds

  Scenario: Consecutive actions retain order at a shared anchor
    Given two stationary actions of 2 and 3 seconds at the same route anchor
    When the first ends
    Then the second starts at that same position and facing
    And following travel starts only after both actions end

  Scenario: An authored action duration does not depend on travel speed
    Given a 6 second authored action at a route anchor
    When the travel speed changes
    Then the stationary action remains 6 seconds long
    And its position and heading remain fixed during the action

  Scenario: Pause and share a stationary action
    Given a route is paused midway through an action
    When it is saved and reloaded or shared
    Then its route position, heading, action and clip time are preserved
    And resuming finishes the remaining action before the next travel

  Scenario: Outputs use the same stationary sample
    Given a route action with visible articulated movement
    When preview, drawing and scene exports sample the same time within the action
    Then all use the same actor anchor and action pose
