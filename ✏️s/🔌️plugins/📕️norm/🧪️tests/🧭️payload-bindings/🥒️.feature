@capability-norm-payload-bindings
@no-oracle-norm-editor-binding-laws
@comparison-ordered-json-v1
Feature: Complete Native Inspector Payloads
  Every native editor binding of the fifteen norm families emits the complete key vocabulary of its canonical payload schema; an independent strict Ajv key-set oracle agrees with the model, and the composite-field witnesses are admitted by the independent payload schemas.

  @id-single-input-supplies-declared-operation-arguments
  @level-quick
  @mode-conformance
  Scenario: Selecting a single input supplies its declared operation arguments
    Given the canonical native mutation payload schema
    When a path selects an axis-specific input
    Then the payload includes the declared z axis
    And all other axes remain unchanged

  @id-bolt-row-edit-preserves-the-other-count
  @level-quick
  @mode-conformance
  Scenario: Editing bolt rows preserves the other count
    Given a connection with three bolts per row
    When its row count changes from two to four
    Then native admission receives both required counts
    And the number of bolts per row remains three

  @id-absent-sibling-refuses-the-edit
  @level-long
  @mode-conformance
  Scenario: A required sibling is absent
    When the draft addresses a row without the retained sibling
    Then payload preparation refuses the edit

  @id-all-fifteen-norms-use-complete-arguments
  @level-long
  @mode-conformance
  Scenario: All fifteen norms use complete arguments
    Given the canonical payload schemas
    When all declared edit rules are checked
    Then no required argument is missing
    And unknown and duplicate arguments are refused
