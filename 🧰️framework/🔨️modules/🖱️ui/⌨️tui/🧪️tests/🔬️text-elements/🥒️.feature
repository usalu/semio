@capability-tui-text-elements
@oracle-tui-text-elements-d3-hierarchy
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: Text And List Elements Of The Terminal Target
  Lists, trees, tables, logs, inputs, selects, scrollables, progress bars and toggles share one interaction
  vocabulary: a press selects and a double press or Enter activates, Page Up, Page Down, Home and End work
  everywhere, the wheel scrolls without moving the selection, and the caret is the terminal's own cursor.

  THE REFERENCE is the JavaScript ecosystem: `Intl.Segmenter` (ECMA-402, UAX #29) cuts the grapheme clusters
  the caret crosses, `d3-hierarchy` 3.1.2 stratifies a filtered tree and yields the ancestors of every match,
  while `string-width` 7.2.0 measures the cells of every painted row and caret column. The oracle reads the
  texts, items and painted rows the Rust subject produced from the raw bytes of the subject run and answers
  on its own. The signal sequences of the keys and the pointer, and the cells of the painted rows, are
  specification vectors of `shared://🔬️text-elements/🔣️.json` that the oracle role answers.

  @id-press-selects-double-press-activates
  @level-fundamental
  @mode-conformance
  Scenario: A press selects and a double press activates
    Given a list, a wizard, a table and a tree under the pointer
    When a row is pressed once and then twice
    Then the first press only reports the selection and the second reports the activation of the same item

  @id-list-keys-wheel-hover-and-scroll-bar
  @level-fundamental
  @mode-conformance
  Scenario: A list follows keys, the wheel and the hover and draws its scroll bar
    Given a list taller than its view
    When Down, Up, Page Down, Page Up, End, Home, the wheel and the pointer move
    Then the view scrolls by the overshoot only, a page is the painted height, the wheel scrolls three rows a step without moving the selection and an overflowing list draws a scroll bar thumb

  @id-list-toggle-empty-and-status
  @level-fundamental
  @mode-conformance
  Scenario: A list marks, rests when empty and shows the status of its rows
    Given a list with a status glyph on each row and an empty list
    When Space is pressed, keys arrive at the empty list and time advances
    Then space toggles the mark, the empty list stays silent and shows its text, the glyphs carry the role colours and only a running row asks for a repaint

  @id-wizard-signals-carry-option-identities
  @level-fundamental
  @mode-conformance
  Scenario: Signals name items, not screen positions
    Given a wizard whose filter hides the first options
    When the selection moves and an option is activated
    Then the signals carry the index of the option in the unfiltered list

  @id-held-backspace-stays
  @level-fundamental
  @mode-conformance
  Scenario: A held Backspace cannot leave the wizard
    Given a wizard with an empty filter
    When Backspace arrives
    Then nothing happens and only Alt with Backspace or Escape on an empty filter navigates back

  @id-wizard-paste-and-refresh
  @level-fundamental
  @mode-conformance
  Scenario: A wizard filters on paste, keeps its selection on refresh and places the cursor on the filter
    Given a wizard of forty options and a wizard with a breadcrumb
    When a text is pasted and the options are replaced
    Then the paste filters, the selected label keeps its selection under the new index and the terminal cursor sits on the filter row

  @id-wizard-filters-fifty-thousand
  @level-quick
  @mode-differential
  Scenario: A wizard filters fifty thousand options keystroke by keystroke
    Given fifty thousand options
    When a three token query is typed and repainted one character at a time
    Then the options that contain every token stay as a plain lowercase scan finds them and no keystroke takes longer than its budget

  @id-table-survives-stale-selection
  @level-fundamental
  @mode-conformance
  Scenario: A table with a stale selection does not panic
    Given a table whose selected row index is past the last row or hidden under a collapsed parent
    When any navigation key is pressed
    Then the table continues from the first visible row and an empty table stays silent

  @id-table-rule-reaches-scroll-track
  @level-fundamental
  @mode-conformance
  Scenario: A table rule reaches the scroll track when the rows overflow
    Given a table whose rows overflow
    When it is painted
    Then the header rule spans the whole width

  @id-divider-joins-walls
  @level-fundamental
  @mode-conformance
  Scenario: A divider meeting a wall joins it with tee junctions
    Given a divider between two walls
    When it is painted
    Then its ends are tee junctions and the walls elsewhere stay vertical

  @id-log-scrolls-by-wheel-and-keys
  @level-fundamental
  @mode-conformance
  Scenario: A log scrolls with the wheel and every navigation key
    Given a log of forty lines
    When the wheel turns and Home, Page Down, End and Page Up are pressed
    Then the view moves by whole pages and the first Page Up from the tail moves a whole page

  @id-caret-crosses-whole-clusters
  @level-fundamental
  @mode-differential
  Scenario: The caret moves over whole grapheme clusters
    Given inputs holding an emoji with a variation selector, a letter with a combining accent, a family, flags, Hangul jamo and an umlaut
    When Left, Right, Backspace and Delete are pressed
    Then each key crosses one whole cluster as Intl.Segmenter cuts it, the cursor never sits inside a character and nothing panics

  @id-caret-repairs-inside-a-character
  @level-fundamental
  @mode-conformance
  Scenario: A caret inside a character is repaired
    Given an input whose caret sits inside a multi byte character
    When a character is typed and Delete is pressed
    Then the caret is repaired to the boundary before it and Delete removes the whole character behind the caret

  @id-input-ignores-control-and-edits-words
  @level-fundamental
  @mode-conformance
  Scenario: An input ignores control characters and edits words and lines
    Given an empty input and an input of three words
    When control and alt characters, Ctrl with W, Left, K and U and a paste arrive
    Then control characters do not type, the shortcuts edit words and lines and a paste becomes one line

  @id-input-scrolls-and-click-places-caret
  @level-fundamental
  @mode-conformance
  Scenario: An input scrolls to keep the caret visible and a click places it
    Given an input longer than its view and an input with a wide character
    When it is painted, the caret is asked for and a cell is pressed
    Then the view ends at the caret, the terminal cursor shows the position and the press places the caret

  @id-select-cycles-by-key-wheel-and-click
  @level-fundamental
  @mode-conformance
  Scenario: A select cycles by key, wheel and click and jumps with Home and End
    Given a select of three options
    When End, Home, Page Down, a press and the wheel arrive
    Then the selection moves by the option index and stays at the ends

  @id-tree-expands-and-walks
  @level-fundamental
  @mode-conformance
  Scenario: A tree expands, collapses and walks parents and children
    Given a tree of folders and commands
    When Right, Left, Down, Enter, End and Home are pressed
    Then Right opens or enters a folder, Left goes to the parent or collapses and Enter on a leaf activates its item

  @id-tree-filter-keeps-ancestors
  @level-fundamental
  @mode-differential
  Scenario: A tree filter keeps the ancestors of every match
    Given a tree of folders and commands
    When a query names a command, a folder or nothing
    Then every item whose path matches shows under all of its ancestors as d3-hierarchy derives them and the selection lands on the first match

  @id-tree-clearing-filter-keeps-selection
  @level-fundamental
  @mode-conformance
  Scenario: Clearing a tree filter keeps the found item revealed and selected
    Given a tree filtered to one command
    When the command is activated and Escape clears the filter
    Then the command is activated by its item index and stays revealed and selected

  @id-tree-pointer-toggles-selects-activates
  @level-fundamental
  @mode-conformance
  Scenario: A tree pointer toggles on the marker, selects on the label and activates on a double press
    Given a tree under the pointer
    When the marker, a label and a row are pressed and the right button is pressed
    Then the marker toggles, the label selects, a double press activates and the context menu names the item

  @id-tree-filters-fifty-thousand
  @level-quick
  @mode-differential
  Scenario: A tree filters fifty thousand nodes quickly
    Given fifty thousand nodes in five hundred folders
    When a two token query is typed and repainted one character at a time
    Then the matches and their folders stay as d3-hierarchy derives them and no keystroke takes longer than its budget

  @id-scrollable-scrolls-both-axes
  @level-fundamental
  @mode-conformance
  Scenario: A scrollable scrolls both axes by key, wheel and scroll bar
    Given fifty long lines
    When Page Down, End, Home, the wheel, Right and the bottom of the scroll bar are used
    Then the view moves by pages and rows and columns and the scroll bar press jumps to the end

  @id-scrollable-keeps-wide-clusters-whole
  @level-fundamental
  @mode-conformance
  Scenario: A scrollable keeps wide clusters whole at the left edge
    Given lines with wide characters
    When the left offset lands inside a wide character or before it
    Then a wide character cut by the offset shows one blank and the next whole cluster starts the line

  @id-progress-animates-only-when-unknown
  @level-fundamental
  @mode-conformance
  Scenario: Progress animates only while its work is unknown
    Given an indeterminate and a determinate progress bar
    When time advances
    Then the indeterminate marker moves frame by frame and the determinate bar never asks for a repaint

  @id-toggle-flips-and-reports-hover
  @level-fundamental
  @mode-conformance
  Scenario: A toggle flips by key and click and reports hover
    Given a toggle under the pointer
    When Space, Enter, Right and a press arrive and the pointer hovers
    Then the toggle flips, ignores presses outside, repaints on hover and paints its marker and label

  @id-width-mode-carets
  @level-fundamental
  @mode-differential
  Scenario: The caret column and the click follow the active width mode
    Given a path whose emoji carries a variation selector painted in the cluster and in the scalar mode
    When the caret column is asked for and the last cell is pressed
    Then the columns equal the cells string-width measures per cluster or per scalar and the press lands before the last letter

  @id-width-mode-elision
  @level-fundamental
  @mode-differential
  Scenario: Lists, trees and wizards elide repo paths to the cells the active mode paints
    Given repo paths with emoji folders painted in fourteen cells
    When a list, a tree and a wizard are painted in each mode
    Then no painted row is wider than fourteen cells as string-width measures it and no wide glyph crosses the right edge
