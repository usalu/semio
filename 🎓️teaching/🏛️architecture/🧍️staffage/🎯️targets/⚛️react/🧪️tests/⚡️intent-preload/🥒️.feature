Feature: Warm the destinations a reader is likely to open
  Scenario: A reader moves quickly across the catalog
    When the pointer leaves a card before the intent delay expires
    Then the card starts no speculative work

  Scenario: A reader focuses a destination
    When its intent delay expires
    Then its destination starts warming once
    And leaving the destination withdraws the warm request

  Scenario: The reader uses a data-saving connection
    Then its destinations do not request speculative resources

  Scenario: Two warm requests are still transferring
    When the reader points to a new destination
    Then only the latest destination waits for a slot

  Scenario: A speculative chunk download is missing after a release
    Given the chunk fails while preloading
    Then the current document stays open
    But if the reader opens the same destination during that request
    Then Staffage recovers the missing chunk through a fresh document

  Scenario: The browser kept a failed viewer request in memory
    Given the asset viewer module failed and the new document opened through recovery
    When the asset viewer loads again
    Then it uses a fresh module URL while keeping the same asset address
