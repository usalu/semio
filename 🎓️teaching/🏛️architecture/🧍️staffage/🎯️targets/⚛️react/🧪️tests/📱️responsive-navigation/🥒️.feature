Feature: Responsive navigation and viewer
  Scenario Outline: Navigation and viewer remain usable across viewports
    Given the archive is displayed at <width> by <height> pixels
    When the visitor opens an asset detail
    Then the primary navigation is reachable
    And the viewer and its controls fit within the page width
    And all viewer controls can be reached by scrolling

    Examples:
      | width | height |
      | 280   | 609    |
      | 691   | 609    |
      | 1024  | 500    |
      | 1920  | 1080   |
