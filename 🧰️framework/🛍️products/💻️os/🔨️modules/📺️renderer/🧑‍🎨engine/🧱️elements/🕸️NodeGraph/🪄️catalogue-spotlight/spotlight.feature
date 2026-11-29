Feature: Search the node catalogue within a graph pane
  Scenario: Open near the bottom right corner of a split pane
    Given a graph pane narrower than the preferred catalogue width
    When the catalogue opens at the bottom right corner
    Then its search field and suggestions fit within the pane
  Scenario: Expand a long catalogue and resize the graph pane
    Given an open catalogue with more suggestions than fit in the pane
    When the user expands the results and narrows or shortens the pane
    Then the search field stays visible and the results scroll inside the pane
    And keyboard navigation can reach and commit the final suggestion
