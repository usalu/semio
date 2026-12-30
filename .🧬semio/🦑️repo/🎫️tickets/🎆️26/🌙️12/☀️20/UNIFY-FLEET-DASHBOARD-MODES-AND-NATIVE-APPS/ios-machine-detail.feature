Feature: Progressive mobile machine inspection
  Scenario: Inspect a machine without losing its context
    Given a machine reports telemetry, inventory, servers, and an associated outlet
    When I open the machine
    Then I see its identity, current readings, and status
    And I can change its history metric and range
    When I open Processes and search for a process name or PID
    Then only matching processes appear
    And I can find programs, accounts, and blockers without leaving the machine
    And I can inspect development servers and the associated outlet

  Scenario: Confirm and cancel live controls
    Given the machine is controllable in the live fleet
    When I request to end a process, stop a server, or clear caches
    Then I must confirm before the command is sent
    When I send a prompt or start a development server
    Then the request displays progress with a cancel action
    And successful and failed responses are shown on the machine

  Scenario: Inspect archived and discovered machines
    Given I have opened an archived machine or a machine discovered through an outlet
    Then I can inspect the data that is available
    And command controls are hidden
