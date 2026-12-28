Feature: Authored locomotion defaults
  Scenario: Moving clips supply natural travel speed
    Given a walking, cycling, car or bus clip with authored travel
    When a route is initialized
    Then its natural speed follows explicit velocity or advance, or mean authored root displacement over the clip duration
    And the selected clip has authored travel when one exists

  Scenario: Explicit clip and uncertain travel
    Given a reader selected a moving clip
    When a route is initialized
    Then the selected clip stays selected
    And a looping root oscillation without accumulated travel is not treated as net locomotion
