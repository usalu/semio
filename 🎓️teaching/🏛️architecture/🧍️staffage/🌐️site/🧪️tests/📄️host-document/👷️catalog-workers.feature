Feature: Bound catalog validation concurrency during a static build
  Scenario: The build receives a valid worker count
    Given the build worker setting is an integer from one through four
    Then the build uses the requested worker count

  Scenario: The worker count is missing or out of bounds
    Given the setting is absent, invalid or outside one through four
    Then the build uses one worker
