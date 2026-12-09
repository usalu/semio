@capability-script-process-renewable-cleanup-funding
@no-oracle-script-process-own-law
@comparison-ordered-json-v1
Feature: A renewable idle window is never frozen into a physical cleanup body cutoff
  A physical cleanup body of a renewable caller is funded from the nonrenewable maximum. The funding arithmetic is a
  policy of this repository, so no third-party library adjudicates it and the case is a recorded no-oracle case.

  @id-publication-waits-longer-than-the-idle-window
  @level-quick
  @mode-conformance
  Scenario: A publication waits longer than the idle window for a reader of its destination
    Given the committed funding shared://⏳️renewable-cleanup-funding/🔣️.json of a renewable control whose idle window is shorter than its nonrenewable maximum
    When an accepted physical cleanup body is funded beneath it
    Then the body cutoff is the maximum minus the cleanup reserve, never the idle window
    And a declared wait longer than the idle window leaves the body control alive
