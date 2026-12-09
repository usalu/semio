@capability-tui-drag-preview
@oracle-tui-drag-preview-string-width
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: Exact Window Drag Tab Preview and Handles
  Dragging a window tab shows the very chip the drop would commit, at the very slot it would commit it,
  and every drag can be cancelled without changing the mounted layout.

  THE REFERENCE is `string-width` 7.2.0: it measures the cells of the drag grip glyph and, with the chrome
  cells of the fixture, the width of the proposed tab, where the Rust subject lays the chip out with its own
  tables. The oracle reads the grips, the preview and committed chips and the tab sizes the Rust subject
  produced from the raw bytes of the subject run and compares them on its own. The overflow, cancel,
  repeated canvas id and mount scope laws are specification vectors of
  `shared://🪟️drag-preview/🔣️.json` that the oracle role answers. An independent Taffy layout cannot be
  linked into a test host, because Rust oracle crates are refused, so the tab width is the label width plus
  the committed chrome cells.

  @id-window-drag-grips
  @level-fundamental
  @mode-differential
  Scenario: Drag a window through its visible handle
    Given a window tab with a localized drag label in the unicode and in the ascii glyph set
    When the grip is painted, hovered and pressed beside the close and maximize controls
    Then its leading padding cell shows the grip glyph the fixture names and string-width measures one cell
    And its handle hit target belongs to that tab and close and maximize remain independent controls
    And the pointer press on the grip begins the same window drag as the tab label

  @id-preview-matches-committed-drop
  @level-quick
  @mode-differential
  Scenario: Preview the actual committed destination tab
    Given the fifteen window layouts of shared://🪟️drag-preview/🔣️.json
    When the source window is dragged to the destination and dropped
    Then the preview rectangle is the rectangle of the committed chip and both fill their rectangle cell by cell
    And every preview chip glyph agrees with the actual committed drop
    And no generic rectangle is painted outside the proposed tab and removing an empty source stack is included in proposed geometry
    And a source dragged onto an overflow arrow stays in the occupied top-left corner

  @id-proposed-tab-dimensions
  @level-fundamental
  @mode-differential
  Scenario: The proposed tab has the dimensions of its label and chrome
    Given a source window in a full and in a compact terminal
    When its active chip is laid out
    Then the width is the cells string-width measures for the label plus the chrome cells and the height is one row

  @id-overflow-keeps-active-chip-and-controls
  @level-fundamental
  @mode-conformance
  Scenario: Keep the active tab and its controls when overflow arrows appear
    Given a narrow strip of three tabs whose neighbours lie beyond its edges
    When its chips are laid out in eighteen and in twelve cells
    Then overflow arrows cannot remove the active tab or its drag and close controls
    And counted overflow markers shrink to single glyphs before any marker is hidden
    And a single navigation marker remains when two cannot fit beside the active controls

  @id-cancel-keeps-layout
  @level-fundamental
  @mode-conformance
  Scenario: Cancel a drag without changing the mounted layout
    Given a window drag with a destination tab preview
    When Escape or pointer cancellation occurs
    Then the preview disappears
    And the source and target stacks retain their original order

  @id-held-preview-refreshes
  @level-fundamental
  @mode-conformance
  Scenario: A held destination tab refreshes after a title, status and mount change
    Given a held window drag with a destination tab preview
    When the source is renamed, starts running and is mounted again
    Then the preview takes the new width and still equals the chip the drop commits

  @id-repeated-ids-scope-to-canvas
  @level-fundamental
  @mode-conformance
  Scenario: Scope repeated local window ids to their mounted canvas
    Given two canvases whose source and target window ids are equal
    When a source in the second canvas is dragged onto its target
    Then the proposal uses the second canvas and both concrete chrome node identities
    And the preview agrees with the committed drop in that canvas
    And the first canvas retains its layout
    And dragging a source across canvases with repeated ids produces no window docking mutation

  @id-removed-source-cancels-drag
  @level-fundamental
  @mode-conformance
  Scenario: Remove the captured source during a window drag
    Given a held window drag with stable source node identity
    When the captured source node is removed
    Then pointer capture and the destination tab preview are cancelled

  @id-mount-scope-requires-live-canvas
  @level-fundamental
  @mode-conformance
  Scenario: A window layout query needs both windows in one live canvas
    Given the mount scope rows of shared://🪟️drag-preview/🔣️.json
    When the layout containing two windows is asked for
    Then it exists only when both windows belong to the live shared canvas and then it names both of them
