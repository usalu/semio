Feature: Add a catalog asset to the playground from its actions
  Scenario: Add an already loaded asset without leaving the catalog
    Given a catalog asset is loaded and its actions menu is open
    When the reader chooses Add to playground
    Then the same placement events as the asset detail are applied once
    And the catalog address and focus are preserved
    And success is announced

  Scenario: A pending house loads only itself
    Given a house row is pending and its source supports individual asset loading
    When the reader chooses Add to playground
    Then loading progress and Cancel are available
    And only the selected house is requested
    When that asset is ready
    Then it is placed once using the latest playground state

  Scenario: Cancellation and failure do not add an asset
    Given a pending asset is being loaded for placement
    When the reader cancels or the request fails
    Then no placement is added and the result is announced
    And the catalog remains usable and a later attempt can succeed

  Scenario: Touch and keyboard share the same actions
    Given a catalog action trigger on a coarse pointer device
    Then its hit area is at least 44 by 44 CSS pixels without covering the title link
    And keyboard, touch and secondary click can open the same menu
