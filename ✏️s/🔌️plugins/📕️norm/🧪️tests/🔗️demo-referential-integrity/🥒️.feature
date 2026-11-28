Feature: Demo mutations reference rows that exist
  Scenario: A committed applied mutation vector
    Given a mutation vector of a norm family
    When the ids its mutation references are looked up in the vector's before document
    Then every referenced id resolves to a row of that document or to a row the mutation inserts
    And the after document differs from the before document
