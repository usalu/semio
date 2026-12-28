Feature: Direct detail before the catalog manifest
  Scenario: Open an authored asset without the full manifest
    Given a catalog asset with an authoritative entry and category
    When its direct detail is opened
    Then the validated detail row has the exact catalog entry and asset
    And the full manifest was not requested
    And the warmed asset can be reused by its detail and style controls

  Scenario: Reconcile with the full catalog
    Given an authored direct detail is ready
    When the catalog manifest is later opened
    Then the same asset and authoritative row remain available

  Scenario: An absent direct document needs the full manifest
    Given a direct asset document does not exist
    When its detail is opened
    Then the manifest determines whether it is planned or unknown

  Scenario: Custom catalogs retain their manifest contract
    Given a custom catalog without a direct lookup
    When an asset detail is opened
    Then the catalog manifest and custom source supply its row

  Scenario: A directly opened model can be looked into
    Given an asset opened for its model whose volumes are not loaded yet
    When a reader lists what a volume holds
    Then nothing fails
    And only reading an unloaded body is refused

  Scenario: A tile waits for the volumes
    Given an asset opened for its model whose volumes are not loaded yet
    When an overview shows its tile
    Then the volumes are loaded before the tile is drawn
