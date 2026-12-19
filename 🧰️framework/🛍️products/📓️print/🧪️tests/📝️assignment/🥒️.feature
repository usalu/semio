@capability-parametrization-assignment
@oracle-ajv
@comparison-ordered-json-v1
Feature: Reusable assignment document
  Assignment sheets explicitly select a supported language and theme.
  Course authors provide domain content independently of the document class.

  @id-metadata-schema
  @level-quick
  @mode-differential
  Scenario: Assignment metadata follows the language-neutral schema
    Given every assignment declaration from the shared fixtures, English, German, without language, with an unsupported language, with an empty title, without an implicit theme, with unknown or typed metadata and with inherited property names
    When the owned validator and JSON Schema oracle evaluate each declaration
    Then both produce the declared validity

  @id-invalid-declaration-refused
  @level-quick
  @mode-error
  Scenario: Declarations are checked before emitting TeX
    Given every invalid assignment declaration of the shared fixtures
    When an assignment preamble is requested
    Then inference fails before emitting TeX

  @id-plain-metadata-escaping
  @level-quick
  @mode-differential
  Scenario: Plain metadata is safe in LaTeX
    Given the shared plain-text escaping fixture
    When an assignment preamble is inferred
    Then all special LaTeX characters are represented literally

  @id-parameter-worksheets
  @level-quick
  @mode-conformance
  Scenario: Parameter worksheets remain writable
    Given the assignment class parameter table
    Then five writable parameter columns follow the shape column
    And column names and values are blank
    And the number of authored shape rows is unrestricted

  @id-icon-contrast
  @level-quick
  @mode-differential
  Scenario: Canonical black icons remain legible in both document themes
    Given the shared image contrast fixture
    Then light documents preserve the original transparent icon appearance
    And dark documents use the existing light canvas token as an image backing
    And the padded image fits inside the worksheet row height

  @id-pdf-metadata
  @level-quick
  @mode-differential
  Scenario: PDF metadata follows the authored assignment
    Given an assignment with explicit language English or German, title and author
    When the document begins after its metadata is declared
    Then the PDF title and author match the authored values
    And its catalog language is en-US or de-DE respectively

  @id-matrix-geometry
  @level-quick
  @mode-differential
  Scenario: Matrices center bounded artwork above one-line writing rows
    Given the shared matrix fixture with eight type columns and eight parameter rows
    Then the table has nine columns and nine rows
    And every header cell centers its content inside a fixed 16 millimetre frame
    And the image preserves its proportions inside the frame with 2 millimetre padding
    And every writing row is exactly 6 millimetres tall independently of the header
    And two matrix bodies occupy 128 millimetres before borders and surrounding prose

  @id-native-table-frame
  @level-quick
  @mode-differential
  Scenario: Worked example uses the native table frame
    Given the worked example parameter matrix in either supported language
    Then its left name chip is absent while its automatic right number uses the connected outline
    And blank titles do not disable table chrome or its counter
    And its chips lie inside the header row above the 16 millimetre frame, so every column divider reaches the top edge and each header cell is a closed rectangle
    And every table rule is one frame hairline wide
    And its type icons and parameter values remain in the matrix cells

  @id-assignment-cover
  @level-quick
  @mode-differential
  Scenario: An assignment cover arranges its metadata in titled windows
    Given an assignment with course, number, title, cover image, facts, partners, logo and faculty
    When the author places the cover with makeassignmentcover
    Then one page shows course and number, the title, the cover image, a row of facts, the partner addresses and the institution logo beside the faculty
    And every built-in window title is localized in English and German
    And every text row hugs its content, every text cell starts one body padding below its chip and the cells of a row share their baselines
    And the organisation part of every partner address takes the height of the tallest one, so the people blocks align
    And the cover image takes the remaining height
    And paragraph spacing set for the cover does not leak into the following pages
