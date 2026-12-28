Feature: Touch and keyboard access to fields
  Scenario: Playground and asset fields remain usable on a phone
    Given a phone or coarse pointer
    Then text, search, numeric and range inputs have a 44 pixel high target
    And text inputs and selects use at least 16 pixel text
    And checkbox labels have a 44 pixel high target

  Scenario: Keyboard editing and checkbox labels
    Given a number field and a checkbox
    When the reader tabs to the number field and edits its value
    Then the edited value is reported
    When the reader activates the checkbox label
    Then the checkbox is toggled
