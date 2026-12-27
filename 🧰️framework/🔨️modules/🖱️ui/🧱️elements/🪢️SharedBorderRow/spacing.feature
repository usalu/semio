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

  Scenario Outline: Editor option rows have one edge and no gutter
    Given a <tree> with a foldable group and a value
    When its pane fills the available width
    Then each row owns only its bottom edge
    And the label and value share one boundary
    And the control stacks below the label in a narrow pane

    Examples:
      | tree            |
      | control         |
      | window measures |

  Scenario: Overflow stays inside the open editor pane
    Given an open actions, utilities or measures pane
    Then the pane body scrolls without padding between the chrome and its rows
    And scrolling at either end does not move the canvas
