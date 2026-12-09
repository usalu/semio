@capability-schema-layout
@oracle-schema-layout-python-json-deepdiff
@comparison-ordered-json-v1
Feature: A schema document has one canonical layout
  The JSON Schema document is embedded verbatim in the crates of its module and counts against the 262144 bytes and 4000 lines of the repo source boundary. The command that generates the twins writes it and its strict check compares against it. The independent reference is the Python json library, which writes both layouts, and DeepDiff, which decides that the values did not change.

  @id-short-document-is-indented
  @level-fundamental
  @mode-differential
  Scenario: A short document is indented
    Given the layout vectors shared://🗜️schema-layout/🔣️.json
    When the canonical layout of each vector whose indented text has at most 1500 lines is rendered
    Then the text is the two-space indented JSON of the document and equals the committed expectation

  @id-long-document-is-compact
  @level-fundamental
  @mode-differential
  Scenario: A long document is compact
    Given a generated schema document with 1500 numeric properties whose indented text has more than 1500 lines
    When the canonical layout is rendered
    Then every top-level key and every definition takes one line and the values are unchanged

  @id-compact-original-stays-compact
  @level-fundamental
  @mode-differential
  Scenario: A document whose original is already compact stays compact
    Given the layout vectors shared://🗜️schema-layout/🔣️.json
    When the canonical layout of each vector with a compact original is rendered
    Then the text takes one line per top-level key and definition and equals the committed expectation

  @id-document-at-the-limit-stays-indented
  @level-quick
  @mode-differential
  Scenario: A document exactly at the limit stays indented
    Given a generated schema document whose indented text has exactly the limit of lines
    When the canonical layout is rendered
    Then the text is the indented JSON of the document

  @id-rendering-is-idempotent
  @level-quick
  @mode-property
  Scenario: Rendering is idempotent
    Given the canonical text of any schema document
    When the canonical layout of its parsed value is rendered again with that text as the original
    Then the text is identical

  @id-limit-is-the-limit-of-the-model
  @level-fundamental
  @mode-conformance
  Scenario: The limit of the vectors is the limit of the model
    Given the layout vectors shared://🗜️schema-layout/🔣️.json
    When the line limit of the vectors is read
    Then it equals the number of indented lines a document may take in the model
