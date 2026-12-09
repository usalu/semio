Feature: Reading a resource of an artifact that does not exist
  A missing artifact is a verdict, not an outage: it is NOT_FOUND and never a retryable PLUGIN_UNAVAILABLE.

  Scenario Outline: Every read of a missing artifact is NOT_FOUND
    Given a fresh folder workspace with no artifacts
    When the agent reads the resource "<uri>"
    Then the gateway answers "<code>"

    Examples: the fixture rows of 🧫️fixtures/missing-artifact-resources.json
      | uri | code |
      | semio://artifact/does-not-exist         | NOT_FOUND |
      | semio://artifact/does-not-exist/schema  | NOT_FOUND |
      | semio://artifact/does-not-exist/history | NOT_FOUND |
