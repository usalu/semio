Feature: The archive remains recoverable before any application code loads

  Scenario: The replacement document still cannot load its entry
    Given the first failed entry caused one automatic recovery navigation
    When the entry also fails on the replacement document
    Then the reader sees a localized, keyboard-operable retry
    And the page makes no further automatic recovery navigation
    When the reader retries after the entry becomes available
    Then Staffage starts and restores the original path, query and fragment

  Scenario: The browser denies session storage
    Given the browser denies session storage and the entry fails
    Then the reader sees a keyboard-operable retry
    When the reader retries after the entry becomes available
    Then the current document reloads and Staffage starts at the same address
