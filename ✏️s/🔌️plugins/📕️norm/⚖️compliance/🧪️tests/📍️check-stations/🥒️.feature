@capability-norm-check-stations
@no-oracle-norm-repository-source-laws
@comparison-ordered-json-v1
Feature: Check stations carry utilisation along members and over plates
  The committed check report fixture `🧫️fixtures/🔬️check-report/🔣️.json` holds checks sampled at stations along members and over plates. The Python adapter `🐍️.py` reads it as text and is independent of the Rust kernel.

  @id-check-stations-govern-utilisation
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: The utilisation of a check with stations is the largest station utilisation and the stations stay inside the schema bounds
    Given the committed check report fixture with stations
    When every check that carries stations is read
    Then its utilisation equals the largest station utilisation, and a failing check reports at least 1.0
    And every station position has one to three coordinates, a single coordinate lies in 0 to 1 and no station utilisation is negative
