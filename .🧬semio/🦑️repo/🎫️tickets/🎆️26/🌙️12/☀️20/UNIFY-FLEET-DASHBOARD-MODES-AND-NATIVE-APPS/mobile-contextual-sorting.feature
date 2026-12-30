Feature: Organize native dashboard lists
  Scenario: Sort machines and filter from a row
    Given the fleet has reporting and discovered machines
    When I sort the machines by memory
    Then machines with measurements precede machines with unknown memory
    When I select a filter action from a machine's row menu
    Then the list shows the matching machines and keeps the selected order

  Scenario: Navigate a filtered event list
    Given events for two machines share a type
    When I filter by type from an event row and sort chronologically
    Then the oldest matching event appears first
    And the event's menu can open its machine

  Scenario: Keep account contact information in the live view
    Given the live response includes optional contact information for a signed-in account
    When I open that account on the live dashboard
    Then the contact information appears on the account row
    When I open the same account in historical mode or it is signed out
    Then the contact information is absent
