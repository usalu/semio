Feature: Asset return focus
  Scenario: Returning to a catalog
    Given an asset is opened from a catalog
    When the reader returns with browser Back or Up
    Then the asset link receives keyboard focus if it is in the active results
    And the catalog scroll position is preserved when the link is visible

  Scenario: Returning when the asset is absent
    Given an asset is opened
    When the reader returns to a catalog that does not contain it
    Then the main region receives keyboard focus

  Scenario: Opening an asset
    Given a catalog is open
    When the reader opens an asset
    Then the main region receives keyboard focus
