@capability-example
@no-oracle-example
@comparison-ordered-json-v1
Feature: Scenario selection
  @id-annual-energy
  @level-long
  @mode-differential
  Scenario Outline: Case <case>
    Given case <case>
    Examples:
      | id  | case |
      | 600 | 600  |
      | 610 | 610  |
