Feature: Prepared plugin manifest publication
  Scenario: Publish and retire a prepared plugin
    Given a prepared plugin has not been published
    When it is published twice
    Then its manifest is registered once
    When disposal starts and finishes twice
    Then its registration is released once and cannot be published again

  Scenario: Registration fails
    Given registration raises a fault
    When publication is attempted again
    Then registration can be retried

  Scenario: Dispose before publication
    When disposal starts before publication
    Then the manifest is never registered and cannot be published
