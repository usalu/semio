Feature: Responsive archive pages
  Scenario Outline: Page controls remain reachable at different sizes
    Given the archive is open at <width> by <height> pixels
    When the reader opens the <page> page
    Then its controls and text fit within their scrollable containers
    And the reader can reach every control by scrolling

    Examples:
      | width | height | page        |
      | 280   | 640    | browse      |
      | 320   | 568    | collections |
      | 568   | 320    | playground  |
      | 768   | 480    | compare     |
      | 1440  | 900    | playground  |

  Scenario: A long collection name fits a narrow screen
    Given a saved collection has a name with no spaces
    When the reader opens collections at 280 by 640 pixels
    Then the full name wraps within its collection cell
