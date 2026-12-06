@capability-norm-nested-edit
@no-oracle-norm-editor-binding-laws
@comparison-ordered-json-v1
Feature: Nested Norm Input Mutations
  The closed, renderer-neutral corpus of nested edits (one unambiguous expected mutation or refusal per case, selectors preserved, typed admission of the original carrier without UI rounding) is validated against its schema by an independent strict Ajv. The native resolution of each case is asserted by the Rust unit tests that read the same corpus.

  @id-child-input-uses-the-nearest-value-boundary
  @level-quick
  @mode-conformance
  Scenario: A child input uses the nearest typed semantic value boundary
    Given a norm document and an existing typed parent replacement rule
    When a user changes an existing nested scalar through its value path
    Then every case has exactly one expected mutation or refusal
    And the corpus schema refuses an ambiguous, unknown or unexpected case

  @id-several-child-inputs-change-in-one-interaction
  @level-quick
  @mode-conformance
  Scenario: Typed admission keeps the original carrier
    Given two distinct fields inside the same typed replacement boundary
    When one interaction submits both field writes
    Then the original numeric carrier is admitted without UI rounding
    And the corpus schema refuses a contradictory admission
