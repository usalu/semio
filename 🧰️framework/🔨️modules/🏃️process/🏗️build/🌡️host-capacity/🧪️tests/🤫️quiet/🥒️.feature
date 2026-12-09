@capability-host-capacity-quiet-forecast
@no-oracle-host-capacity-own-admission-law
@comparison-ordered-json-v1
Feature: A Quiet Forecast Holds Until Work Really Runs

  @id-a-nested-invocation-runs-under-the-quiet-grant-it-inherits
  @level-quick
  @mode-conformance
  Scenario: A Nested Invocation Runs Under The Quiet Grant It Inherits
    Given a run that holds a quiet grant beside a full machine
    When a nested invocation of the run inherits the grant
    Then its body starts at once with the jobs, cores and plan of the full request and the grant stays quiet
    And the grant grows only when an executor of the run says that work has to run

  @id-work-no-executor-announced-grows-the-quiet-grant-without-pausing-the-run
  @level-quick
  @mode-conformance
  Scenario: Work No Executor Announced Grows The Quiet Grant Without Pausing The Run
    Given a quiet grant whose process tree comes to hold more than its quiet reservation
    When the holder sees it at a heartbeat
    Then the grant asks to grow into the full request in the fair queue while the run goes on
    And it says so in English or German, and the run is learned as one that executed work
    And a run that ends while the growth still waits leaves no waiter behind

  @id-a-quiet-run-that-stays-within-its-reservation-stays-quiet
  @level-quick
  @mode-conformance
  Scenario: A Quiet Run That Stays Within Its Reservation Stays Quiet
    Given a quiet grant whose process tree never holds more than its quiet reservation
    When the run ends
    Then the grant never grew and the run is learned as quiet with the full jobs
