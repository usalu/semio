@capability-host-capacity-stale-sample
@comparison-ordered-json-v1
Feature: Admission Fails Safe When The Host Sample Is Starved

  @id-failed-refresh-holds-admission
  @level-quick
  @mode-conformance
  Scenario: Failed Refresh Holds Admission
    Given the cached sample is beyond the freshness window or future dated
    When the required refresh fails
    Then admission holds and the last measured timestamp is preserved

  @id-missing-pressure-evidence-prevents-override
  @level-quick
  @mode-conformance
  Scenario: Missing Pressure Evidence Prevents Override
    Given two waiting requests that both fit a healthy host
    When the refresh fails and both requests have waited long enough for an override
    Then both requests wait for trustworthy pressure evidence
