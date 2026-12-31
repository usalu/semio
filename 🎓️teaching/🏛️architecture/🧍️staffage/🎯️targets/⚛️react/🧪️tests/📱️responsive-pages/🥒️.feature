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

  Scenario: The playback row wraps instead of overlapping
    Given a plant page
    Then the rate, the repeat choice and the frame rate keep the width of their words

  Scenario: The side panel of a plant page reaches the bottom of its row
    Given a plant page on a desktop
    Then the controls stretch to the bottom of the row and scroll inside it

  Scenario: A category tile shows the whole name where it fits
    Given a category tile
    Then its name may take the whole tile up to the menu button
