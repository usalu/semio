@capability-repo.blockers.lifecycle
@oracle-jsonschema-repo-blockers
@comparison-ordered-json-v1
Feature: A blocker moves through triage, confirmation and resolution with typed refusals
  The coordinator decides with `blocker.triage` (accepted needs a priority, duplicate needs an
  existing other blocker, a later triage replaces the earlier one), anyone resolves with
  `blocker.resolve`. A resolved blocker accepts no further confirmation, triage or resolution, an
  unknown blocker is not found and empty required members are refused. Every refusal carries a
  stable key.

  @id-lifecycle-outcomes
  @level-fundamental
  @mode-error
  Scenario: Every transition and refusal equals the oracle
    Given the lifecycle script of shared://📥️scenarios.json
    When every step runs through the implementation
    Then every row, every refusal key and every listing equals the oracle
