@capability-norm-sparse-patch
@no-oracle-norm-editor-binding-laws
@comparison-ordered-json-v1
Feature: Sparse native row patches
  Native patch vectors are admitted or refused by an independent strict Ajv oracle and by the generated wire reader alike.

  @id-edit-one-typed-field-without-replacing-the-row
  @level-quick
  @mode-conformance
  Scenario: Edit one typed field without replacing the row
    Given a native patch whose fields have explicit defaults
    When a payload contains only its edited field
    Then its schema and wire reader admit it
    And the payload preserves its original fields and values
    And an unrelated enum value is refused
