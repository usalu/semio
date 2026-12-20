Feature: Dashboard terminal
  Scenario: Incoming telemetry leaves a partly typed command intact
    Given a color-capable pseudo-terminal and a slow dashboard endpoint
    When I type the first part of the German language command
    And the dashboard endpoint completes in the background
    And I type the rest of the language command and submit it
    Then the terminal displays German status and statistics

  Scenario: Refresh cancellation and retry
    Given the dashboard endpoint is answering slowly
    When I press Ctrl+C
    Then the terminal reports refresh cancellation before the endpoint responds
    When I enter retry
    Then the terminal refreshes after the previous bounded request finishes
    And I can quit while a request is pending
