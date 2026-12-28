Feature: Context actions
  Scenario: Open near a narrow viewport edge
    Given a contextual action target near the bottom right corner
    When its action menu opens
    Then the menu remains inside the viewport and focuses its first action
  Scenario: Navigate and dismiss
    Given an open context menu
    When the user presses arrow keys, Home, or End
    Then focus moves between actions
    And Escape restores focus while an outside pointer dismisses the menu
