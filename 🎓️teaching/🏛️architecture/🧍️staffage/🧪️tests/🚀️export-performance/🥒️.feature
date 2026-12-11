@capability-staffage-cast
@oracle-scipy-staffage-export-performance
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: Casts export fast without changing a picture
  The cast exporter is the expensive step of every clip render. Its work is cut by exact algorithms only: a linear exact distance transform, a window that visits only the cells that can matter,
  a memo of repeated shapes, one shared history for the frames of a clip, and frames that are placed and written one at a time. The pictures stay the same. The vectors live in
  `🧫️fixtures/🚀️export-performance/🔣️.json`.

  THE REFERENCES are scipy (`ndimage.distance_transform_edt`), shapely (the opening criterion of the measure), python's hashlib, re and ElementTree over the raw frames of the subject, and the analytic widths of simple shapes.

  @id-distance-vectors
  @level-quick
  @mode-differential
  Scenario: The distance transform equals scipy on the explicit and seeded images
    Given the explicit and seeded images of the fixture
    When the squared distance of every cell to the nearest source is computed
    Then it equals scipy's Euclidean distance transform, and an image without a source reports no distance

  @id-distance-brute-force
  @level-quick
  @mode-differential
  Scenario: The distance transform equals brute force on seeded images with a reused scratch
    Given sixty seeded images of many shapes and densities
    When the squared distance is computed with a roomy scratch and with a reused scratch
    Then both equal brute force and scipy

  @id-distance-window
  @level-quick
  @mode-differential
  Scenario: Inside a window the distance is exact wherever it is within the cap
    Given forty seeded masks with a window of read cells, for the sparse and the dense sweep
    When the squared distance is computed inside the window
    Then it is exact wherever the distance is within the cap and larger than the cap elsewhere

  @id-width-lower-bound
  @level-quick
  @mode-differential
  Scenario: A shape that is provably wide enough is not measured to the end
    Given rectangles, an L, a disk, an annulus, a comb and a shape that fills the raster cap with a width they must reach
    When the feature width is asked with that width as lower limit
    Then the answer is the exact width or a bound between the limit and the exact width, and the exact width is still measured afresh afterwards

  @id-width-pinned
  @level-quick
  @mode-differential
  Scenario: The feature width of a shape is unchanged
    Given rectangles, an L, a disk, an annulus, a comb and a shape that fills the raster cap
    When the feature width is measured twice
    Then it equals the pinned value bit for bit, agrees with shapely within 3 percent or 0.05 mm and lies within a tenth of a millimetre of the analytic width

  @id-width-memo
  @level-quick
  @mode-differential
  Scenario: A repeated shape comes from the memo and a shape that differs by one coordinate is measured afresh
    Given the first shape and the same shape with every y stretched by one and a half
    When both are measured
    Then they differ, and the first is still its pinned width

  @id-session-shared-fields
  @level-quick
  @mode-differential
  Scenario: Frames solved with a shared thermal session equal frames solved alone
    Given a looping walk cycle solved at times in any order, repeated and far beyond the history window
    When each frame is solved with one shared session and again alone
    Then every thermal field is identical

  @id-session-timeline-fields
  @level-quick
  @mode-differential
  Scenario: A pose under an environment timeline is identical with a shared session
    Given a radiator under an environment timeline solved at times in any order
    When each frame is solved with one shared session and again alone
    Then every thermal field is identical

  @id-session-fewer-evaluations
  @level-quick
  @mode-differential
  Scenario: The shared session asks the asset for fewer evaluations
    Given twelve frames of the walk cycle
    When they are solved alone and with one shared session
    Then the shared run evaluates the asset in fewer than four fifths of the calls

  @id-frames-pinned
  @level-quick
  @mode-differential
  Scenario: Exported frames are pinned
    Given the clip, thermal clip, transient and pose casts of the cast-export fixture
    When they are exported
    Then every frame equals its pinned SHA-256 (measured values to four significant digits), the pictures share one size in millimetres and no helper file is left behind

  @id-frames-digits
  @level-quick
  @mode-differential
  Scenario: Measured values are rounded to six significant digits
    Given the thermal walker exported
    When the data values of its first frame are read
    Then there are more than five and none has more than six significant digits

  @id-cost-transform
  @level-quick
  @mode-differential
  Scenario: A 2.5 million cell raster is transformed far below the budget
    Given a 1600 by 1560 raster with a block of sources
    When it is transformed
    Then the CPU time stays below the budget of 5 seconds that a return to the quadratic work would exceed

  @id-cost-capped-width
  @level-quick
  @mode-differential
  Scenario: A shape that fills the raster cap is measured within the budget
    Given the shape that fills the raster cap shifted by a tenth of a micrometre
    When its feature width is measured
    Then the CPU time stays below the budget of 30 seconds

  @id-compact-frame-form
  @level-quick
  @mode-differential
  Scenario: The compact frame form draws the same numbers with fewer attributes
    Given the figure drawn at 1:50 without annotations
    When it is written as plain and as compact SVG
    Then the path numbers are the same, the presentation attributes sit on the layer groups and bare paths carry no id
