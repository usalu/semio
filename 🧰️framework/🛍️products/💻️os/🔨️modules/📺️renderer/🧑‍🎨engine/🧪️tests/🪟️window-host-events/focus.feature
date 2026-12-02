Feature: Pane-owned context menu focus
  Scenario: Opening and leaving a portaled menu
    Given a focused pane and its portaled context menu
    When focus moves into its menu or returns to the pane
    Then the pane is not blurred
    When focus leaves for another pane or outside
    Then the pane receives a blur
