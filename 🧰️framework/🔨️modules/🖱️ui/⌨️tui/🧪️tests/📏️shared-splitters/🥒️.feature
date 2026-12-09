@capability-tui-shared-splitters
@oracle-tui-shared-splitters-numpy
@comparison-ordered-json-v1
Feature: Adjacent tiled windows share their splitter cell
  Equally weighted stacks of an axis overlap by one cell, the splitter, which draws one connected junction with the
  navbar and the footer, takes a pointer drag and a keyboard step. The shared fixture
  `shared://📏️shared-splitters/🔣️.json` lists the axes, the extents and the starts and sizes of the stacks, and
  `shared://📏️shared-splitters/🧵️vectors/🔣️.json` the drag positions, the junction glyph names and the keyboard steps.

  THE REFERENCE is numpy. `numpy.array_split` divides the extent plus the shared cells into the near-equal parts a weighted axis
  hands out and `numpy.cumsum` and `numpy.diff` place the stacks and turn pointer positions into incremental drag deltas, so the
  geometry the Rust solver and the mounted scene give is judged against an independent split. Python's `unicodedata` names
  the box drawing glyph of each junction.

  @id-shared-edge-geometry
  @level-fundamental
  @mode-differential
  Scenario: Weighted stacks share one edge while covering the available axis
    Given an axis and its available extent
    When equally weighted stacks are resolved
    Then adjacent stacks overlap by one cell
    And the first and last edges remain inside the available extent

  @id-drag-routing
  @level-fundamental
  @mode-differential
  Scenario: The shared cell routes a pointer drag to the splitter
    Given two stacks that share their splitter cell
    When the pointer presses the shared cell and drags along the axis in the steps of the drag vector
    Then each drag reports the incremental distance of the splitter and the layout applies the total

  @id-contour-junctions
  @level-fundamental
  @mode-differential
  Scenario: Shared contours form connected junctions with hover taking priority over focus
    Given two tiled stacks between the navbar and the footer
    When the splitter is focused and then hovered
    Then the shared contours form the box drawing junctions the vectors name
    And the focused splitter draws in the active color and the hovered one in the emphasized color

  @id-boundary-rows
  @level-quick
  @mode-conformance
  Scenario: The navbar and footer share their boundary rows with the tiled area
    Given two tiled stacks between the navbar and the footer
    When the scene is laid out
    Then the navbar's last row is the first row of the tiled area and the footer's first row is its last row
    And the splitter cell is the last column of the first stack and the first column of the second

  @id-keyboard-splitter
  @level-quick
  @mode-conformance
  Scenario: A focused splitter is accessible without a pointer
    Given a focused splitter
    When an arrow key moves it along its axis
    Then a one-cell splitter delta is emitted
