Feature: Cached scene validation preserves every law
  Scenario: Invalid fragment retries remain rejected
    Given an invalid sealed entity or global fragment
    When the same projection is retried with the same cache key
    Then both attempts report the same seal violation and a corrected fragment is accepted
  Scenario: Finish changes are checked after assembly
    Given a valid previously projected scene
    When finish changes an entity without resealing or introduces invalid geometry
    Then the resulting scene reports the same violations as independent full validation
  Scenario: Unchanged local entities retain global checks
    Given a valid previously projected scene
    When finish introduces a duplicate entity or removes a referenced layer
    Then the scene reports the relevant global violation
  Scenario: A cached fragment keeps its content violations
    Given a sealed entity that breaks a content law
    When the same projection is retried with the same cache key
    Then both attempts report the violation
