Feature: Inspect and operate a fleet progressively
  Scenario: Overview on a phone
    When the dashboard receives the live store inventory
    Then the overview shows current machine and outlet coverage
    And CPU, memory, and power charts use actual observation times
    And missing values remain distinct from zeros
    And selecting a chart reading reveals the time and number of contributors
  Scenario: Inspect a machine
    When I choose a worker from the ranked overview, machine index, topology or event timeline
    Then I see the same machine detail with its charts, hardware, inventory and eligible actions
    And a discovered-only or archived machine has no active controls
  Scenario: Inspect history
    When I choose a past observation time
    Then navigation stays in the archive until I return to live data
    And a connection failure keeps the last snapshot readable and disables control
