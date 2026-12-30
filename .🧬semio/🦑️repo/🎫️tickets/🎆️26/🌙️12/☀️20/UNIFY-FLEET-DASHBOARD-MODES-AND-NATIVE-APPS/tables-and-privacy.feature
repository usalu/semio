Feature: Live inspection
  Scenario: Ordering is stable and typed
    Given a table containing observations and unavailable readings
    When I activate a column twice
    Then its order reverses with missing values last
    And the order survives a live update
  Scenario: Actions follow the selection
    Given a live machine table
    When I select multiple machines and open the selection menu
    Then I can compare their histories and isolate their topology
    And the menu never offers a destructive group action
  Scenario: Private account data
    Given an authenticated live owner session
    When a provider supplies identity or quota information
    Then those fields are confined to the live session
    And archive records and viewer responses contain no private account fields
