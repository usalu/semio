@capability-norm-operation-consistency
@no-oracle-norm-editor-binding-laws
@comparison-ordered-json-v1
Feature: Consistent applied mutation witnesses
  Each committed applied-operation case is validated against its leaf schema by an independent strict Ajv and must agree with its before and after snapshots, its diff and the generated aggregate reader.

  @id-typed-mutation-changes-declared-row
  @level-quick
  @mode-conformance
  Scenario: A typed mutation changes its declared row
    Given a committed applied-operation case
    When the mutation is validated independently against its schema
    Then its target exists in the before and after snapshots
    And its new value differs from the previous value
    And the after snapshot and diff contain the same new value
    And the generated aggregate reader preserves the mutation
