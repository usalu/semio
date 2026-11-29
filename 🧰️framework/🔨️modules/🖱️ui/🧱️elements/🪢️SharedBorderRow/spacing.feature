Feature: Shared borders between adjacent controls
  Scenario Outline: Neighboring cells meet on both axes
    Given two cells in a <layout> shared-border row
    When a spacing utility is applied to the row
    Then the adjacent edges occupy the same coordinate

    Examples:
      | layout     |
      | horizontal |
      | vertical   |
      | wrapped    |

  Scenario: Use the available width for flexible space
    Given two 40 pixel controls in a 120 pixel row with a flexible spacer between them
    Then the spacer receives all 40 remaining pixels
