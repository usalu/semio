@capability-viz-frame-junctions
@oracle-mathjs
@comparison-floating-point-v1
Feature: Frames share their borders
  Every bordered element of a page is a closed rectangle, and two neighbours share the edge between them.

  @id-junction-top
  @level-quick
  @mode-differential
  Scenario: A frame that directly follows another shares its edge
    Given the junction each case in the shared language-neutral fixture
    When the second frame opens while the first frame's record is pending
    Then the glue the first frame left below itself is cancelled
    And the second frame moves up by exactly one hairline
    And the shared edge is one hairline in the neutral border colour, whatever accent either frame has


  @id-accent-edges
  @level-quick
  @mode-differential
  Scenario: Only vertical edges carry an accent colour
    Given a frame with an accent colour in the shared language-neutral fixture
    When its edges are drawn
    Then its horizontal edges, shared with the sections above and below, are neutral
    And its vertical edges may carry its accent colour

  @id-breakable-window
  @level-quick
  @mode-conformance
  Scenario: A breakable window after a heading opens without an empty paragraph
    Given a heading followed by a numbered window in the shared language-neutral fixture
    When the window is breakable and the heading forbids a break before it
    Then the window still opens on the heading's bottom edge

  @id-list-opening
  @level-quick
  @mode-conformance
  Scenario: A list that directly follows a frame opens as a frame
    Given a heading followed by a list in the shared language-neutral fixture
    When the list opens
    Then its opening line is the heading's bottom edge
    And its first cell is padded below that line like every following cell

  @id-release-record
  @level-quick
  @mode-conformance
  Scenario: A paragraph or authored space keeps frames apart
    Given a closed frame in the shared language-neutral fixture
    When a paragraph begins or vertical space is authored
    Then the record is released and the next frame keeps its ordinary separation

  @id-heading-chips
  @level-quick
  @mode-conformance
  Scenario: Heading chips are in-content
    Given a heading in the shared language-neutral fixture
    When it is rendered
    Then only the top edge of its section frame is drawn across the column
    And its title chip draws its right and bottom edges and its number chip its left and bottom edges
    And no rule runs below the chip row

  @id-clause-cells
  @level-quick
  @mode-conformance
  Scenario: Numbered statements are cells whose number chip belongs to the border
    Given a list of numbered statements
    When it is rendered
    Then every statement opens with a hairline across the column shared with the cell above
    And its number chip sits at the end of that hairline like the number chip of a heading, never inside the text
    And the statement wraps around the chip and the last cell closes with an edge the next frame shares

  @id-text-column
  @level-quick
  @mode-differential
  Scenario: The text column is a closed frame
    Given the page geometry in the shared language-neutral fixture
    When a page with running bars is shipped
    Then the navbar rule is the top edge of the text area, overlapping it by one hairline
    And the footer rule closes the column one body padding below the text area, so prose never touches it
    And a window part that breaks at the page end is drawn across that padding onto the footer rule
    And two side borders run from the navbar rule to the footer rule
    And prose is inset from them by the window body padding while frames span the column

  @id-table-break
  @level-quick
  @mode-conformance
  Scenario: A long table that breaks across pages stays open at the break
    Given a long table in the shared language-neutral fixture
    When it breaks across pages
    Then the rule below its last row on the page is taken back, so the row runs down to the footer rule
    And the table's real last row keeps its closing rule

  @id-edge-samples
  @level-quick
  @mode-differential
  Scenario: A frame that ends a page closes on the footer rule
    Given every edge sample of a window, table or list of the column in the shared language-neutral fixture
    When its bottom edge is shipped within the edge reach above the bottom of the text area
    Then the next pass keeps the edge's glue but draws no hairline, so the footer rule closes the frame
    And this holds whether the page breaks directly below it, later at a heading, or by force, and whatever anchors, writes or colour changes follow it
    And when no break follows, its bottom edge is drawn exactly where it was
    And when it ends higher on a page that is ended by force, it keeps its bottom edge


  @id-arrangement-height
  @level-quick
  @mode-conformance
  Scenario: An arrangement as tall as the text area fills its page
    Given a window arrangement of the text height in the shared language-neutral fixture
    When it is placed
    Then it occupies exactly the text height
    And it is drawn one body padding taller, so its bottom edge and its tile dividers run onto the footer rule

  @id-list-cells
  @level-quick
  @mode-differential
  Scenario: A list is split into one cell per point
    Given a list in the shared language-neutral fixture
    When it is rendered
    Then one hairline opens the list, one separates each pair of neighbouring points and one closes it
    And a page that breaks between two points drops the hairline at the break, so the cell above closes on the footer rule

  @id-list-cell-padding
  @level-quick
  @mode-differential
  Scenario: Every cell of a list pads its point like a paragraph between two frames
    Given a list of the column in the shared language-neutral fixture
    When its cells are set
    Then the first baseline of a point lies one cell padding plus the strut height below the divider above it
    And the divider below a point lies one cell padding plus the strut depth below the point's last baseline
    And a paragraph after the list starts as far below the closing line as a point below a divider
    And the list adds no glue of its own, so no stretch or shrink makes one cell differ from another
    And a point never breaks across a page

  @id-chip-baseline
  @level-quick
  @mode-conformance
  Scenario: Chip labels share one baseline
    Given chips whose labels have and lack descenders
    When they are rendered in one row
    Then every label of a font sits on the same baseline

  @id-window-paragraph-end
  @level-quick
  @mode-conformance
  Scenario: A numbered window ends the paragraph above it first
    Given a paragraph whose last line is full, followed by a numbered window
    When the window steps its counter and writes its register entry
    Then the paragraph has ended, so no empty last line is pushed between the paragraph and the window

  @id-row-tiles
  @level-quick
  @mode-differential
  Scenario: Neighbouring tiles of a row or column share their border
    Given a window arrangement in the shared language-neutral fixture
    When its tiles are placed
    Then consecutive tiles overlap by exactly one hairline
