Feature: Choose an ambiguous clipboard source
  A denied publication leaves both the app clipboard and captured system clipboard available.

  Scenario: Paste the chosen source
    Given a retained clipboard and a distinct captured system clipboard
    When the user chooses either clipboard
    Then only the chosen clipboard is pasted

  Scenario: Dismiss or abandon a choice
    Given an ambiguous paste awaiting a choice
    When the user cancels or the original document or window is replaced
    Then neither clipboard is pasted

  Scenario: Keep the original window when focus changes
    Given an ambiguous paste awaiting a choice
    When focus moves to another window and the user chooses a source
    Then the choice is applied to the original window
