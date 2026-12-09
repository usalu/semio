@capability-quiz-react-shared-borders
@no-oracle-course-react-ui-structure
@comparison-ordered-json-v1
Feature: Wherever a bordered thing lies against its parent's edge or a sibling, one owner draws one hairline
  The course renderer draws no border twice. A flush card has no body padding and its content is a vertical
  shared-border group of cells; a row list is a group (flush) or a frame (framed) of cells that carry no outline of
  their own; a segmented choice is a frame whose buttons are cells, or a flush row; a row button, a problem note of
  a flush card, the select of a classification row and the units of a numeric guess are cells without a border
  utility; a plain body button is a framed box, a link and a details summary borderless boxes, and no control gives
  itself a focus ring, outline, underline or border in a class. The stylesheet draws no border on a row of a shared
  list, no dashed guess, no state line outside the compositor and no hand-rolled divider on a cell, and every divider
  of a histogram is the one baseline of its plot. The compositor resolves every divider and every hover, focus and
  selection stroke of a cell as a closed outline; `lightningcss`, the CSS engine Tailwind runs on, reads the
  stylesheet.

  No third party can state this: the rules are this renderer's own policy over its own markup, so the case is held
  to the committed expectations of the design text (the `no-oracle` decision course-react-ui-structure) and the
  subject adapter fails on any scenario whose observed facts differ from them. Every component of
  `@semio-tech/course-react` is rendered to static markup by `react-dom/server` and read back through jsdom's DOM,
  the stylesheet is parsed by lightningcss and the sources of the quiz page, the results and the run are read as text.

  @id-flush-and-plain-cards
  @level-fundamental
  @mode-conformance
  Scenario: A flush card is a group of cells and an ordinary card one padded cell
    Given a flush card of a section and a row list, and an ordinary card of one paragraph
    When the cards are rendered
    Then the content of the flush card is a vertical group of two cells with no padding of its own
    And the body of the ordinary card is one padded cell of the card's group

  @id-row-lists
  @level-fundamental
  @mode-conformance
  Scenario: A list of rows is one group whose rows have no border of their own
    Given a flush row list and a framed row list of two cells each
    When the lists are rendered
    Then the flush list is a group and a cell without a border class and its rows have none
    And the framed list is a vertical frame on all four edges and no group

  @id-segments
  @level-fundamental
  @mode-conformance
  Scenario: A segmented choice is a frame of cells or a flush row of cells
    Given a choice of two options rendered framed and flush
    When the choices are rendered
    Then the framed choice is a frame of two cells without a border class
    And the flush choice is a group and a cell of two cells that wraps and has no outline

  @id-numeric-guess
  @level-fundamental
  @mode-conformance
  Scenario: A task asks for a number and unit
    Given a task with a numeric guess and selectable units
    When the guess is rendered inside a group
    Then the guess is a cell of its task row
    And the number and the unit share one separator, both being cells of their parent

  @id-row-button-and-note
  @level-fundamental
  @mode-conformance
  Scenario: A row button and a cell note have no outline of their own
    Given a row button and a problem note drawn as a cell
    When they are rendered
    Then both are cells without a border class and the button fills its row

  @id-controls-as-boxes
  @level-fundamental
  @mode-conformance
  Scenario: Controls outside a row are boxes of the compositor
    Given a plain body button, a tile button in a tile group, a link and a problem note with a detail
    When they are rendered
    Then the plain button is a frame, the tile a cell, the link and the summary borderless frames
    And no button or link gives itself a focus ring, outline, underline or border in a class

  @id-classification-cells
  @level-fundamental
  @mode-conformance
  Scenario: The classification is shared cells
    Given a classification task of two places and two categories
    When the task is rendered
    Then the pool and the categories are the two cells of one group and every item row has its select as a trailing cell
    And the categories are one column of group cells without a frame, a gap or an inset box

  @id-stylesheet-state-lines
  @level-fundamental
  @mode-conformance
  Scenario: The stylesheet declares no state line and no border on a row
    Given the stylesheet of the course renderer
    When lightningcss reads it
    Then a trailing control of a row has no border of its own and no focus, hover or selection stroke is declared outside the compositor
    And no row of the matching slots or the steps has a border and no cell carries a hand-rolled divider

  @id-stylesheet-hairlines
  @level-fundamental
  @mode-conformance
  Scenario: Histograms and tables use the hairline and one baseline
    Given the stylesheet of the course renderer
    When lightningcss reads it
    Then no notice, text field or narrow guess has a frame and no table divider is heavier than the hairline
    And all score bins share one continuous baseline and the controls' dividers are left to their groups

  @id-fallback-and-page-sources
  @level-fundamental
  @mode-conformance
  Scenario: The load fallback and the quiz actions draw their dividers through cells
    Given the load fallback, the quiz page, the results and the run
    When the fallback is rendered and the sources are read
    Then the two fallback buttons join in one outline with one divider and no gap
    And the footer actions of a quiz are cells, the result cards abut and the clock announcer stays in the progress cell
