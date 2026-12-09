@capability-viz-chart-specification
@oracle-ajv
@comparison-ordered-json-v1
Feature: Authored chart specifications are admitted exactly as JSON Schema admits them
  The mutation and inference surface shares one schema-first chart contract. The shared inference validator and the authored-language admission must agree with the JSON Schema evaluated by ajv and with the expected validity of every neutral vector, and admission must never rewrite the persisted input.

  @id-chart-specification-contract
  @level-quick
  @mode-differential
  Scenario: Schema admission matches the independent validator
    Given the neutral chart specification vectors
    When the shared inference validator admits each authored chart
    Then its admission matches JSON Schema and the expected validity
