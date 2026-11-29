Feature: Reach every column and row in a constrained table
  Scenario: A table is wider and taller than its pane
    When the reader scrolls the table horizontally and vertically
    Then all columns and rows can be reached inside the pane

  Scenario: Choose a table density
    When the reader switches from compact to normal to comfortable density
    Then the minimum row height increases at each step
