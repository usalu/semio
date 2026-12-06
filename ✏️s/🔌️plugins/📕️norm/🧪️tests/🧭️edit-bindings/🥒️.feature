@capability-norm-edit-bindings
@no-oracle-norm-editor-binding-laws
@comparison-ordered-json-v1
Feature: Typed edit boundary capabilities
  Closed binding lookup vectors stay language-neutral and are checked against their schema by an independent strict Ajv; the native lookup is asserted by the Rust unit tests that read the same corpus.

  @id-structural-actions-retain-their-own-bindings
  @level-quick
  @mode-conformance
  Scenario: Structural actions and typed setters have closed expected shapes
    Then insertion and removal use collection rules and explicit identity-removal paths
    And setter ancestry grants no structural capability
    And the cases are unique by path

  @id-typed-setters-retain-concrete-selectors
  @level-quick
  @mode-conformance
  Scenario: An indexed curve edit preserves the other points
    Then the nearest value boundary wins and exact rules take precedence
    And malformed paths and textual prefix collisions refuse
    And the indexed curve edit of VDI 3805 changes one point and keeps every other
