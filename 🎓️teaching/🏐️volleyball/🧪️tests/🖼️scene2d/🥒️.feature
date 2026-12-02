Feature: Top-down tactics board
  A language-agnostic specification; the golden files are in 🧫️fixtures/🖼️scene2d/🔣️.json and 🐍️.py re-derives their geometry with numpy.

  Scenario: Golden boards
    Given the indoor rally snapshots at 0.4 s and 1.2 s and the beach snapshot at 0.4 s
    When the snapshot is drawn
    Then the SVG equals the golden file byte for byte

  Scenario: Geometry
    Then every player disc is at screen x = court z and screen y = minus court x
    And the ball, every guide and every arrow follow the same mapping
    And our side is at the bottom and the player's right is the picture's right

  Scenario: Accessibility
    Then the root is an image with a title and a description
    And every player, marker, arrow, guide, the net and the ball has a title and an aria label from the passed-in texts
    And teams differ by shape (home discs, away rounded squares) and the selected player has a double ring
    And all ids are unique and can be prefixed so several boards share a page

  Scenario: Disciplines
    Then an indoor board shows six numbered zones and two attack lines
    And a beach board shows neither
