Feature: Explore live codebase observations from the native dashboards
  Scenario: Find a project and inspect its worker observations
    Given the authenticated Codebase API reports a project and a matching worker
    When I search by its worker identifier and select the project
    Then I see the project root, available targets, and the worker's observation
    And an unknown editing state appears as unreported

  Scenario: Inspect build evidence without turning structural data into timing data
    Given the authenticated Codebase API reports build timings, cache metrics, and an untimed structural path
    When I open Builds and select the structural path
    Then it is labeled as untimed and lists its dependency tasks without durations
    When I open one of the timing records
    Then nested or parallel phases are distinguished from the reported elapsed and other time
    When I open the fleet cache report
    Then I can inspect the observation time, reported size, and queue measures

  Scenario: Distinguish shared manifests from local receipts
    Given Builds contains an artifact receipt and a shared manifest
    When I filter the Builds list to artifacts and open each observation
    Then the receipt is labeled local receipt with its worker
    And the shared manifest shows its publisher and reported units

  Scenario: Browse work records
    Given the API reports a ticket, goal, and blocker
    When I sort or filter a work list and open a match
    Then I can see the available identifier, status, and applicable dates or files

  Scenario: Find an affected build unit
    Given the Build health view has a unit with blocked and broken workers
    When I search by a worker or build family and open the matching unit
    Then the observation time and separate blocked and broken worker lists are visible

  Scenario: Follow a dependency and inspect a build estimate
    Given the dependency report contains a running package with historical timings and a dependent
    When I filter the graph to running packages and open that package
    Then I see the estimated rebuild duration separately from the reported finish time
    And I can follow dependency and dependent links even when their statuses differ from the list filter
    And a referenced package absent from the report offers no detail link
