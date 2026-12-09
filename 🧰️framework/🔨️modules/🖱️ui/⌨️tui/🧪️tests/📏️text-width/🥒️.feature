@capability-tui-text-width
@oracle-tui-text-width-wcwidth
@comparison-ordered-json-v1
Feature: Terminal Text Width Model
  The cell grid must measure and cut text the way a Unicode terminal draws it, including the emoji
  path segments of this repository such as 🧰️framework and 🖥️platform.

  THE REFERENCE is the Python `wcwidth` library (0.7.0, Unicode 17): its `wcwidth()` for the width of one
  scalar, `iter_graphemes()` for the extended grapheme clusters of UAX #29 and `width()` for the cells of a
  string. It knows nothing of this repository's cell model. The Rust subject is the text module of
  `semio-ui-tui-core` and its cell buffer. Strings and counts come from
  `shared://📏️text-width/🔣️.json`, the Windows console probes from `shared://📏️text-width/🪟️console/🔣️.json`
  and the specification vectors of the cut, elision, window and cell pairing laws from
  `shared://📏️text-width/🧵️vectors/🔣️.json`. Where no library knows a law (a cell buffer's lead and
  continuation pairing, the tail-keeping middle ellipsis) the oracle role answers with the committed
  specification vector and the subject must reproduce it.

  @id-cluster-widths
  @level-fundamental
  @mode-differential
  Scenario: A list of strings segments and measures the same as the third party reference
    Given the shared width fixture shared://📏️text-width/🔣️.json of strings with their grapheme clusters and cell widths
    When the cluster model segments and measures every string
    Then the clusters and cell widths equal the clusters of wcwidth.iter_graphemes and the widths of wcwidth.width

  @id-scalar-widths
  @level-long
  @mode-differential
  Scenario: Every scalar has the width the reference gives it alone
    Given every Unicode scalar value
    When the model measures it alone
    Then the ranges of zero-cell and two-cell scalars equal those of wcwidth.wcwidth

  @id-scalar-contexts
  @level-long
  @mode-differential
  Scenario: Every scalar segments like the reference in context
    Given the scalars of the first planes, a sample of the supplementary planes and the tag block
    When each is placed between plain and special neighbours and segmented
    Then the segmentation of every context equals the segmentation of wcwidth.iter_graphemes

  @id-short-sequences
  @level-quick
  @mode-differential
  Scenario: Short sequences of emoji, marks and jamo measure like the reference
    Given every sequence of three atoms of emoji, joiners, selectors, marks, jamo and Indic letters
    When the model segments and measures it
    Then its clusters equal those of wcwidth.iter_graphemes and its width equals wcwidth.width, except a skin tone modifier that starts a joiner sequence

  @id-variation-selectors
  @level-fundamental
  @mode-differential
  Scenario: Emoji presentation changes the width of the base character
    Given a text-default pictograph such as the desktop computer
    When the variation selector 16 follows it
    Then the cluster is two cells wide and a variation selector 15 on a wide emoji makes it one cell wide, as wcwidth.width measures them

  @id-width-modes
  @level-fundamental
  @mode-differential
  Scenario: The scalar width mode counts like the sum of the scalars
    Given the shared width fixture and the Windows console probes shared://📏️text-width/🪟️console/🔣️.json
    When the scalar mode measures every string
    Then each equals the sum of the wcwidth of its scalars and the cluster mode keeps the fixture width

  @id-width-mode-vectors
  @level-fundamental
  @mode-conformance
  Scenario: The two modes disagree exactly on text-default pictographs with a variation selector
    Given the mode vectors shared://📏️text-width/🧵️vectors/🔣️.json
    When the platform, toolbox and repository path strings are measured in both modes
    Then the cluster and scalar widths equal the vectors

  @id-wide-cluster-cells
  @level-fundamental
  @mode-conformance
  Scenario: Wide clusters occupy a lead cell and continuation cells and no orphan half remains
    Given the cell vectors shared://📏️text-width/🧵️vectors/🔣️.json
    When strings with wide clusters and a ZWJ sequence are written and a narrow glyph overwrites half of a wide cluster
    Then the row text, the cell widths and the consumed cells equal the vectors

  @id-cut-and-elide
  @level-fundamental
  @mode-conformance
  Scenario: Ellipsis keeps the discriminating end of a name and a cut never splits a cluster
    Given the truncation and elision vectors shared://📏️text-width/🧵️vectors/🔣️.json
    When a name longer than its budget is cut or elided at its end, its start or its middle with a tail
    Then the result fits the budget, never splits a cluster and equals the vector

  @id-end-and-start-ellipsis
  @level-quick
  @mode-differential
  Scenario: Ending and starting ellipses keep the widest whole-cluster prefix or suffix
    Given every string of the shared width fixture and the budgets zero to twelve
    When the string is elided at its end or its start
    Then the result fits the budget and equals the prefix or suffix of whole wcwidth clusters that leaves room for the ellipsis

  @id-view-windows
  @level-fundamental
  @mode-conformance
  Scenario: A text window scrolls text under a view without splitting wide clusters
    Given the window vectors shared://📏️text-width/🧵️vectors/🔣️.json
    When text is scrolled under a view of a few cells
    Then the visible text and the leading blank cells equal the vectors

  @id-cursor-boundaries
  @level-quick
  @mode-differential
  Scenario: Cursor boundaries cost one line and equal the independent segmenter
    Given texts of many lines with emoji joiners, combining marks, carriage returns and flags
    When the boundary at, before and after every byte offset is looked up
    Then each equals the boundary of wcwidth.iter_graphemes

  @id-cursor-steps
  @level-fundamental
  @mode-differential
  Scenario: The caret steps over whole clusters
    Given a text of a letter, an emoji with a variation selector, a letter with a combining accent and a letter
    When the next and the previous boundary are looked up from every cluster boundary
    Then each equals the neighbouring boundary of wcwidth.iter_graphemes

  @id-boundary-cost
  @level-long
  @mode-property
  Scenario: A lookup in a megabyte of lines stays within the time of one line
    Given a megabyte of lines
    When two hundred boundaries are looked up near its end
    Then they take under half a second

  @id-diff-runs
  @level-fundamental
  @mode-conformance
  Scenario: A changed trailing scalar and a resized buffer are repainted by the right runs
    Given the diff vectors shared://📏️text-width/🧵️vectors/🔣️.json
    When two cell buffers are diffed
    Then the runs equal the vectors

  @id-pairing-property
  @level-quick
  @mode-property
  Scenario: Random writes never leave an orphaned half of a wide cluster
    Given four thousand seeded random writes, puts and fills over a narrow row
    When every step is followed by a pairing check
    Then no lead cell misses its continuation and no continuation lacks its lead
