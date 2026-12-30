Feature: Fetching authored model volumes by scale
  Scenario: Open a direct 1:100 model
    Given an asset has authored volumes at 1:50, 1:100, 1:200 and 1:500
    When its direct 1:100 model reaches its first ready frame
    Then the 1:100 volume was fetched exactly once
    And the other volumes were not fetched
    And its geometry matches the complete authored asset at 1:100
    And all scale availability remains accurate

  Scenario: Change the selected scale
    Given the 1:100 model is ready
    When the reader selects 1:50 twice
    Then the 1:50 volume is fetched exactly once
    And the selected model, animation and camera are correct

  Scenario: Export a complete model
    Given only 1:100 has been fetched for an asset
    When a model format requires all authored scales
    Then every remaining required scale is fetched once before export
    And the independently decoded output retains every entitled scene and variant

  Scenario: Share and cancel scale reads
    Given two operations request the same asset revision and scale
    When one operation is cancelled
    Then the other operation completes from the shared read
    And no partial model or partial export is published

  Scenario: A volume belongs to a different revision
    Given an asset header identifies one revision
    When a volume reports a different revision
    Then the operation fails and requests stale-chunk recovery
    And no geometry from the other revision is displayed

  Scenario: A failed volume is retried
    Given a scale request fails or its chunk is missing
    When the reader retries after the source recovers
    Then the failed cache entry is discarded and the scale is requested again
    And any previously ready model remains usable until the replacement is ready
