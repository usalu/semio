Feature: Previews are drawn by a pool of workers, the ones the reader sees first
  Scenario: The pool is sized to the machine with a reserve and a cap
    Given a machine of 1, 2, 4, 8 and 32 logical cores, and one that does not say
    Then the pool has 1, 1, 2, 4, 4 workers and 1 worker

  Scenario: Workers draw side by side
    Given a pool of two workers and three leases that each ask for a drawing
    Then two drawings are in flight and the third waits
    When a worker answers
    Then the third drawing goes to the worker that is free

  Scenario: Visible previews are drawn before the rest
    Given leases whose ranks are far, near and inside
    When the workers are free again
    Then the inside lease is served first, then the near one, then the far one
    And a lease that scrolls into view while it waits is served before one that was ahead of it

  Scenario: Workers start only when they are needed
    Given a pool that may grow to three workers
    When one lease asks for a drawing
    Then one worker is started
    When two more ask while it is busy
    Then a second and a third worker are started

  Scenario: An asset travels to a worker when that worker draws it
    Given an asset drawn by two workers
    Then each worker was sent the asset once
    When the last lease of the asset is released
    Then both workers are told to release it

  Scenario: A worker that fails hands its drawing to another
    Given two workers of which the busy one fails
    Then its drawing is drawn by the other worker and the pool has one worker left

  Scenario: A cancelled request is not drawn
    Given a waiting lease
    When its pending request is cancelled
    Then no worker draws it

  Scenario: The live set ranks previews by nearness
    Given previews that are inside the viewport, within one row and far away
    Then their ranks are 2, 1 and 0
  Scenario: A styled drawing runs through the worker
    When the same lease draws several frames
    Then the style geometry is transferred once
    And releasing the lease releases its style geometry
