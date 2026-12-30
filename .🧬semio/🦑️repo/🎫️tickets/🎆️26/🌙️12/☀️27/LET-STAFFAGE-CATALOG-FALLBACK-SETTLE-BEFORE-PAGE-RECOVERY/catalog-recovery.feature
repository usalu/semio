Feature: Catalog fallback and stale-module recovery share one navigation decision

  Scenario: The exact asset recovers through the manifest
    Given a direct asset module failed and its manifest fallback is still loading
    When the fallback supplies the requested asset
    Then the reader sees the asset without replacing the document or losing their place

  Scenario: The exact asset is still unavailable
    Given a direct module failed and its manifest fallback has finished without supplying the asset
    When the catalog reports the failed fallback
    Then the browser makes one guarded recovery navigation and preserves the query and fragment

  Scenario: A different required consumer shares the failure
    Given one consumer has a pending catalog fallback for the same module failure
    When a different consumer reports the failure as required
    Then the catalog fallback does not suppress recovery for that consumer

  Scenario: The reader leaves before fallback completes
    Given an import failed and the current consumer is waiting for fallback
    When the consumer cancels
    Then the cancelled work does not replace the new page
    And it does not prevent recovery for a separate required consumer
