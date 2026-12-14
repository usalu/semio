Feature: The overview shows every page without a hole
  Scenario Outline: The cells fill the grid
    Given every page of the overview
    When the pages are placed in <columns> columns
    Then every page has one cell inside the grid and no two cells overlap
    And the cells together cover every row and column
    And the playground is in the last row and reaches the last column

    Examples:
      | columns |
      | 3       |
      | 2       |

  Scenario Outline: Every row has a height
    Given the overview on a <device> screen
    When the rows share the height
    Then there is exactly one weight for each of the rows of <columns> columns

    Examples:
      | device  | columns |
      | desktop | 3       |
      | tablet  | 2       |
