Feature: Lightweight thermal reference environment
  Scenario: Startup environment settings resolve without catalog validation
    Given the browser environment settings module
    When its production imports are bundled
    Then environment preset resolution is present
    And catalog semantic validation and volume-rule evaluation do not contribute to the output
    And explicit, authored, inline, missing and unknown preset behavior remains unchanged
