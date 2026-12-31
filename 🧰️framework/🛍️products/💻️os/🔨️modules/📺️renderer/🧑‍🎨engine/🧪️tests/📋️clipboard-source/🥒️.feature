Feature: Clipboard source question
  Scenario: Choose a clipboard without consuming either source
    Given the app and system clipboards are available
    When a person chooses a source
    Then the choice is returned as retained or system
  Scenario: Dismiss or replace the question
    When the question is cancelled, aborted or superseded
    Then its choice is null
