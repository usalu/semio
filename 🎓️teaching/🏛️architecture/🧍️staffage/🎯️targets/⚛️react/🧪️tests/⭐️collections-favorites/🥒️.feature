Feature: Favorites and collections stay on this device
  Scenario: Favorites survive a reload
    Given a reader who starred the cyclist and the park bench and unstarred the bench
    When the archive is opened again on the same storage
    Then only the cyclist is a favorite

  Scenario: Saved collections are events
    Given a saved collection "Street" with assets a and b
    When asset c is added, asset a is removed and later the collection is deleted
    Then the stored collections reflect each step and end empty

  Scenario: A curated collection is placed side by side
    Given a curated collection of a 1 m wide and a 2 m wide asset and an empty playground
    When all are placed
    Then their centres are 0.6 m plus half of each width apart and the ground grows when they do not fit

  Scenario: The ground grows to the extents of the placed assets
    Given eight single-family houses 22 m to 49.6 m wide and up to 34 m deep and a playground of 24 m by 12 m
    When all are placed and the ground is fitted to a given end and given depths
    Then the ground is at least 264 m long and 34 m deep, is not shrunk when it already holds the assets and is capped at 1000 m

  Scenario: Browse a focused collection in a short pane
    Given a collection with more cards than fit in the pane
    When a reader scrolls its keyboard-accessible results
    Then the collection title and actions remain above the cards

  Scenario: Collection cards only request their members
    Given a catalog of 390 assets and two collections sharing one member
    When the reader opens collections
    Then each distinct member is requested once and no unrelated asset is requested
    And a cancelled load can be retried
