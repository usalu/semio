Feature: Coarse-scale animal representations
  Scenario: Coarse animals retain valid scale-specific representations
    Given the hedgehog, domestic cat, herring gull and mallard duck assets
    When their authored representations and volumes are validated
    Then they satisfy the shared asset schema and catalog rules
    And the cat's structural section areas and moments agree with their elliptical shaft dimensions
