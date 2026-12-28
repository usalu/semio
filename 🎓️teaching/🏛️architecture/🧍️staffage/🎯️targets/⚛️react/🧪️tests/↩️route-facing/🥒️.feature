Feature: Explicit backwards-facing route travel
  Scenario: A reverse wheel clip advances toward the next waypoint
    Given a four metre route and a compatible clip with minus four metres of authored forward-axis travel
    And the route facing is backward
    When the clip has played halfway
    Then route progress is positive and the actor is two metres along the route
    And the actor faces opposite the local route tangent
    And the wheel rotation matches two metres of backward travel
    And clip time advances forward

  Scenario: A stationary action holds the incoming facing
    Given forward travel followed by an action and a backwards-facing travel phase at one anchor
    When the action plays
    Then the anchor and incoming facing remain fixed
    And the next phase faces backward when it begins

  Scenario: Unsupported motion is identified
    Given a backwards-facing phase with a forward-only or unknown-motion clip
    When automatic route timing is requested
    Then the inspector identifies that the selected motion cannot be speed matched
    And any fallback keeps route progress positive without claiming a matched gait

  Scenario: Sharing and 3D exports preserve route direction
    Given a backwards-facing placement and a backwards-facing phase
    When the playground is shared or exported
    Then their direction and path anchors survive the round trip
    And the independently decoded scene position and orientation match the shared route sample

  Scenario: In-place reverse locomotion follows a curved route
    Given a loop with a negative signed forward velocity and no lateral velocity
    And a route bends toward the left
    When backward travel crosses the bend
    Then the position follows the ordered path
    And the body faces opposite its local tangent
    And the clip rate is positive and proportional to the requested travel speed

  Scenario: Pause and resume preserve backwards-facing progress
    Given an actor travels backward along an automatic route
    When its action is paused and then resumed
    Then the held route position and facing do not jump
    And subsequent signed wheel and body motion remain synchronized

  Scenario: Internal reversal is not interpreted as one monotone journey
    Given a clip whose signed forward-axis position changes direction within the clip
    When it is selected for a backwards-facing route phase
    Then the inspector identifies the unsupported travel profile
    And fallback does not claim matching with the authored motion
