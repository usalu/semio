@capability-norm-demo-referential-integrity
@no-oracle-norm-editor-binding-laws
@comparison-ordered-json-v1
Feature: Demo mutations reference rows that exist
  Every committed applied `✅apply` mutation vector of the fifteen norm families points only at ids its own before document holds (or rows the mutation inserts), and applying it changes the document. The law is asserted against the committed vectors; no third-party library knows these documents (see the recorded no-oracle decision `norm-editor-binding-laws`).

  @id-applied-vector-references-existing-rows
  @level-quick
  @mode-conformance
  Scenario: A committed applied mutation vector
    Given a mutation vector of a norm family
    When the ids its mutation references are looked up in the vector's before document
    Then every referenced id resolves to a row of that document or to a row the mutation inserts
    And the after document differs from the before document
