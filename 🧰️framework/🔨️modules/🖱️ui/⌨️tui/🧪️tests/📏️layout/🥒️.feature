@capability-tui-visible-layout
@oracle-tui-layout-stretchable
@comparison-ordered-json-v1
Feature: Visible Children Own Layout Space
  A row or a column gives its space to its visible children only: a hidden child and everything below it has an empty
  rectangle and leaves no gap behind. The shared fixture `shared://📏️layout/🔣️.json` lists the extent, the gap, the
  children and the sets of hidden children.

  THE REFERENCE is Taffy, the flexbox engine of the Rust ecosystem, reached through its Python binding `stretchable`.
  The oracle lays out the same container with `Display.NONE` on every hidden child and reads the rectangles back, so the
  rectangles of the Rust scene are judged against an independent flexbox solver.

  @id-hidden-children-reserve-nothing
  @level-fundamental
  @mode-differential
  Scenario: Hidden children reserve neither size nor gaps
    Given a row or column with fixed and weighted children, including hidden children
    When the scene is laid out and one child is hidden or shown again
    Then hidden subtrees have empty rectangles
    And visible children own all available space without gaps for hidden siblings
    And the independent Taffy display-none layout yields the same rectangles
