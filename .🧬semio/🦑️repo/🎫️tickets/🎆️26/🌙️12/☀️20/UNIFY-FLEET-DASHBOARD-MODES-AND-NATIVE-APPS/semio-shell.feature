Feature: Semio dashboard shell
  Scenario: Inspect a fleet
    Given a signed-in operator on a desktop browser
    Then the Semio emblem and horizontal tabs share the navbar
    And the live status appears in the footer
    And the operator can switch the entire workspace between light and dark
    And the workspace uses Anta and Share Tech Mono from the Semio palette
  Scenario: Inspect a fleet on a phone
    When the operator selects German on a 390 pixel viewport
    Then the navigation, telemetry and status controls fit the viewport
    And wider tables scroll inside their own panes
  Scenario: Adjust activity pane
    When the operator moves the separator with the left arrow
    Then the activity pane widens
    And the chosen width survives reload
    And double-click restores the standard width
