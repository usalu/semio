Feature: Copy an archive as a new document
  Scenario: Copy admission and acknowledgement
    Given an archive to copy
    When the copy is admitted and reaches ready
    Then the host sends the copy command, polls and acknowledges the operation
    And the stale root cache is invalidated
  Scenario: Cancel before admission
    Given an archive to copy
    When cancellation is requested before admission
    Then no command is sent
  Scenario: Cancel an admitted copy
    Given a copy operation has been admitted
    When cancellation is requested
    Then the host cancels and polls until cancellation, then acknowledges it
