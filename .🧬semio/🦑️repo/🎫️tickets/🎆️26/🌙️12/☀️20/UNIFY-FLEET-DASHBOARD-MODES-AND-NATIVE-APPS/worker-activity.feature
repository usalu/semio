Feature: Observe current worker activity
  Scenario: Distinguish available telemetry from worker heartbeat
    Given a worker with a heartbeat and no activity report
    And a second worker with a fresh empty activity report
    And a third worker with an expired activity report
    Then the workers show no telemetry, quiet, and stale telemetry respectively

  Scenario: Merge activity snapshots from the fleet and codebase
    Given the fleet has an older harness report for a worker
    And the codebase has a newer prompt launch report for that worker
    When I inspect the worker
    Then the current activity shows the tool, project, task identifier, process identifier, source, start time, and elapsed time
    And the older activity and private prompt fields are absent

  Scenario: Find a worker by tool or task identifier
    Given a worker with a fresh harness activity
    When I filter by harness and search for its task identifier
    Then the worker appears with its harness status and safe metadata

  Scenario: Partial telemetry stays incomplete
    Given a worker with a fresh partial empty report
    And a second worker with a fresh partial report containing a harness
    And a third worker with an expired partial report
    Then the first two reports show incomplete and the known harness is still visible
    And the expired report shows stale
