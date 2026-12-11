@capability-staffage-paper-dimensions
@oracle-pymupdf-staffage-svg
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: Paper dimensions of staffage
  A 1.80 m figure measures 3.6, 9, 18 and 36 mm at 1:500, 1:200, 1:100 and 1:50.

  THE REFERENCE is MuPDF through PyMuPDF: the subject writes the SVG and hands it over as its raw output, the oracle reads the figure path and the root of the file with its own parsing and
  rasterises the figure element at ten pixels per millimetre, counting the pixels that are at least half covered.

  @id-figure-height
  @level-quick
  @mode-differential
  Scenario Outline: figure height in the written SVG
    Given a 1.80 m figure drawn at 1:<denominator> without annotations
    When the scene is written as SVG
    Then the figure path spans <millimetres> mm in user units
    And the SVG width in millimetres equals the scene width, its view box is the scene size and the scene height is the figure plus two margins of 5 mm
    And MuPDF renders the figure element <millimetres> mm times 10 pixels per mm within 1 pixel (pixels at least half covered)

    Examples:
      | id   | denominator | millimetres |
      | d500 | 500         | 3.6         |
      | d200 | 200         | 9           |
      | d100 | 100         | 18          |
      | d50  | 50          | 36          |

  @id-model-origin
  @level-quick
  @mode-differential
  Scenario: The model origin maps (x, y) to paper
    Given a 1.80 m figure drawn at 1:100 without annotations
    When the scene is written as SVG
    Then the model origin stands 5 mm from the left and 23 mm from the top and one metre is 10 millimetres
