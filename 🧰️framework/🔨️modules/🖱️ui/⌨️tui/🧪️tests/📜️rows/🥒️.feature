@capability-tui-rows
@oracle-tui-rows-fast-check
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: Row Lists With Incremental Filtering
  The launcher and every list of the terminal target hold tens of thousands of rows. Typing must stay
  fast, selection must keep its identity while the filter changes, and the pointer must select before it
  activates.

  THE REFERENCE is `fast-check` (3.23.2) running its property engine over a plain lowercase token scan:
  a row passes a query when every whitespace separated token occurs in its lowercase label, with the
  lowercase folding of the JavaScript engine (ICU) and not the one of the Rust tables. The oracle reads
  the labels and queries the Rust subject was asked from the raw bytes of the subject run and answers
  every query on its own, counting what a keystroke may examine from the tokens alone. The laws of the
  filter (ascending order, token order, repeated tokens and conjunction) are fast-check properties. The
  viewport, the pointer and the list model are specification vectors of `shared://📜️rows/🔣️.json`
  that the oracle role answers.

  @id-query-selects-rows
  @level-fundamental
  @mode-differential
  Scenario: A query selects rows whose key contains every token
    Given the shared row filter fixture shared://📜️rows/🔣️.json with Unicode and emoji labels
    When each listed query and six hundred pseudo random queries are applied
    Then exactly the rows whose lowercase label contains every token pass in row order
    And the list model shows the same rows as the filter index

  @id-filter-laws
  @level-quick
  @mode-property
  Scenario: The filter obeys the laws of a conjunction
    Given three thousand generated rows
    When pairs of words are asked in both orders, with a repeated word and one by one
    Then the rows ascend, the token order and a repeated token change nothing and two tokens select the rows both select alone

  @id-typing-scans-previous
  @level-quick
  @mode-property
  Scenario: Every keystroke after the first only examines the rows the previous query kept
    Given fifty thousand rows
    When a query is typed one character at a time
    Then no keystroke scans more rows than the previous answer held and the same query again scans nothing

  @id-backspace-uses-history
  @level-quick
  @mode-property
  Scenario: Backspace is answered from the history and stays correct beyond it
    Given fifty thousand rows and a long query typed to its end
    When the query is shortened one character at a time
    Then the last ten queries are answered without scanning and every shorter query still selects the right rows

  @id-keystrokes-stay-fast
  @level-quick
  @mode-property
  Scenario: Typing stays fast at fifty thousand rows
    Given fifty thousand rows
    When twenty characters are typed
    Then twenty keystrokes scan fewer than four passes over the rows and none takes longer than the budget of the build, five milliseconds in a release build

  @id-viewport-follows-selection
  @level-fundamental
  @mode-conformance
  Scenario: The viewport follows the selection
    Given a list taller than its view
    When the selection moves down past the view and back up
    Then the view scrolls by the overshoot only and keeps its offset while the highlight moves up

  @id-page-home-end
  @level-fundamental
  @mode-conformance
  Scenario: Page, Home and End work everywhere
    Given a list with a painted page of ten rows
    When Page Down, Page Up, End and Home are pressed
    Then the selection moves by a page, to the last row and to the first row and an empty list has nowhere to go

  @id-wheel-scrolls-without-selection
  @level-fundamental
  @mode-conformance
  Scenario: The wheel scrolls the view without moving the selection
    Given a list with a painted page of ten rows
    When the wheel turns and then a key moves the selection
    Then the selection stays put and the view stays where it is until a key brings the selection back

  @id-single-press-selects-double-press-activates
  @level-fundamental
  @mode-conformance
  Scenario: A single press selects and a double press activates
    Given a list under the pointer
    When a row is pressed once and then twice
    Then the first press only selects it and the double press activates it
    And the wheel scrolls the view without moving the selection

  @id-hover-follows-pointer
  @level-fundamental
  @mode-conformance
  Scenario: Hover follows the pointer over rows and clears outside
    Given a list of three rows under the pointer
    When the pointer moves over a row, over the same row, below the rows and away
    Then only a change of row asks for a repaint and nothing is hovered outside the rows

  @id-list-model-keeps-identity
  @level-fundamental
  @mode-conformance
  Scenario: The list model keeps option identity while the filter changes
    Given a list model of four options
    When a query narrows the options and is shortened again
    Then positions map to the index of the option in the unfiltered list and the first match is selected

  @id-options-refresh-keeps-label
  @level-fundamental
  @mode-conformance
  Scenario: Replacing the options keeps the selected label and the query
    Given a list model with a selection and a query
    When its options are replaced
    Then the selection follows its label and the query survives

  @id-list-model-filters-fifty-thousand
  @level-quick
  @mode-differential
  Scenario: The list model filters fifty thousand rows with a stable selection
    Given fifty thousand rows
    When the word build is typed
    Then the rows that contain build stay, the first one is selected and five keystrokes scan fewer than two passes

  @id-scroll-bar-thumb
  @level-fundamental
  @mode-conformance
  Scenario: The scroll bar draws only when rows overflow and the thumb tracks the offset
    Given a track of ten cells
    When the rows fit, overflow and are scrolled to the end
    Then nothing is drawn for fitting rows, the thumb is a quarter of the track and sits at the bottom at the end
