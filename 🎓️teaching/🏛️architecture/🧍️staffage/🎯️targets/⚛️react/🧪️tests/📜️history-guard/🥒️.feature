Feature: Guard ordinary playground history from concurrent scene edits
  Scenario: Another tab edits after a local change
    Given I add a walking commuter in tab A
    And tab B adds a Labrador Dog to the same playground
    When tab A receives the newer scene
    Then ordinary Undo is unavailable with an explanation
    And the Labrador and walking commuter remain in the playground

  Scenario: Another tab commits during Undo
    Given an ordinary Undo was requested from the scene I last edited
    When another tab commits a different playground before the request
    Then the journal rejects the stale replacement
    And the newer playground remains intact

  Scenario: Changes outside the playground do not block Undo
    Given I make an ordinary playground edit
    And another tab changes a preference
    When I Undo my edit
    Then the earlier playground is restored and the preference remains

  Scenario: Local multi-step history and linked boundary
    Given I accept a linked composition and then make two local edits
    When I undo both edits and the linked acceptance
    And I redo all three steps
    Then each intermediate scene is restored in order
