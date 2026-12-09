@capability-tui-pointer-routing
@oracle-tui-pointer-routing-cli-truncate
@comparison-ordered-json-v1
Feature: Route terminal pointer events to the right control
  The terminal engine owns hover, capture, click counting, the focus tree, splitters and tab drags. The committed table
  declares a two-stack dashboard scene, its painted chrome rows, the geometry of every chip and control, and the signals each
  pointer sequence must produce.

  THE REFERENCE is a small independent model of the routing rules that re-derives every chrome case from the declared geometry
  alone, together with `string-width` and `cli-truncate`, which measure the painted rows and elide the labels on their own. The
  Rust subject replays every case in the terminal engine and paints the scene. The table answers what no library knows (the
  focus, the hovered node and the widget signals of each sequence), and the oracle refuses to answer when the declared geometry
  and the golden frame rows disagree.

  @id-chrome-controls-carry-their-tab-index
  @level-fundamental
  @mode-differential
  Scenario: Every chrome control names the tab it acts on and only the left button fires
    Given the two-stack scene of shared://🖱️pointer-routing/🔣️.json painted at 80 by 40 cells
    When the left button presses the close glyph of the second, inactive chip
    Then the window reports a close for tab 1 and focus does not move
    And a right or middle press on the same glyph reports nothing
    And a right press on a chip asks for that tab's context menu at the pointer cell
    And the maximize control names the tab whose glyph was pressed

  @id-press-focuses-the-containing-focusable
  @level-fundamental
  @mode-differential
  Scenario: A press focuses the containing focusable and tells the app which window took focus
    Given the two-stack scene of shared://🖱️pointer-routing/🔣️.json painted at 80 by 40 cells
    When the left button presses a chip or an uncovered cell of the chip row of a window
    Then keyboard focus moves to the first widget inside that window
    And the window reports that it took focus once
    And a press on a widget row focuses the widget and selects the row, and a double press activates it

  @id-wheel-and-capture
  @level-fundamental
  @mode-conformance
  Scenario: The wheel goes to the widget under the pointer and capture overrides it
    Given the focus rests on the wizard of the first window of shared://🖱️pointer-routing/🔣️.json
    When the wheel turns over the tabs widget of the second window
    Then only the tabs widget changes and focus stays on the wizard
    And the wheel over window chrome reaches no widget
    And a captured node receives the wheel wherever the pointer is

  @id-click-counting
  @level-quick
  @mode-conformance
  Scenario: Presses on one cell within half a second count as a double click
    Given the tabs widget of the second window of shared://🖱️pointer-routing/🔣️.json
    When the same tab is pressed twice within 500 milliseconds
    Then the second press activates the tab
    And two presses a second apart are two single clicks

  @id-hover-and-gutter
  @level-quick
  @mode-conformance
  Scenario: Hover follows the pointer across widgets, chrome and the gutter between stacks
    Given the two-stack scene of shared://🖱️pointer-routing/🔣️.json painted at 80 by 40 cells
    When the pointer moves over a widget, a window chip and the gutter
    Then the hovered node is the widget, the window and the splitter axis in turn

  @id-drags
  @level-fundamental
  @mode-differential
  Scenario: Dragging a window chip previews and commits a corner-local insertion
    Given the two-stack scene of shared://🖱️pointer-routing/🔣️.json painted at 80 by 40 cells
    When the second chip is pressed and dragged to column 23
    Then it previews source w3 into target w1 at top-left insertion index 1
    When it crosses the later chip midpoint to column 35 and is released
    Then it previews insertion index 2 during the drag and again on release
    And it commits WindowDocked with source w3, target w1, top-left corner and index 2
    And dragging back to column 18 commits corner index 1 without changing tab order
    And dragging the gutter reports incremental splitter deltas for the axis path
    And releasing or dragging without a press is harmless

  @id-painted-geometry-is-hit-geometry
  @level-fundamental
  @mode-differential
  Scenario: The hit-tested geometry is the painted geometry
    Given the golden chrome rows and the declared chips and controls of shared://🖱️pointer-routing/🔣️.json
    Then every declared wall, grip, close glyph and maximize glyph is at its declared column
    And mounted grips replace leading padding without shifting label or control columns
    And the Rust painter reproduces the golden rows cell for cell
    And string-width agrees every row is exactly as wide as the terminal
    And the chips of one window do not overlap and stay inside its walls

  @id-elision-matches-cli-truncate
  @level-quick
  @mode-differential
  Scenario: Labels that do not fit end in an ellipsis exactly where cli-truncate puts it
    Given the elision vectors of shared://🖱️pointer-routing/🔣️.json, including double-width text
    When Rust elides each label to its budget
    Then the result equals the declared output and cli-truncate's result
