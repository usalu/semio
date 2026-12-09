@capability-repo-launcher-route-contract
@no-oracle-repo-launcher-route-planning
@comparison-ordered-json-v1
Feature: One process route for every implementation
  The launcher plans every argument vector into one process route: build, workspace, script, mcp or
  domain. The vectors are shared with the native entrypoint, so the Go launcher and every other
  implementation read the same rows, and the script options map to the flags of the selected runtime.

  @id-route-agrees-with-the-shared-vectors
  @level-fundamental
  @mode-conformance
  Scenario: Build, workspace, script, mcp and domain routes agree with the shared native entrypoint vectors
    Given the shared native entrypoint vectors and the build verbs of the operations catalogue
    When the launcher plans each argument vector
    Then the kind and the arguments of every route equal the vector
    And the verbs and the dashboard arguments of the vectors equal the catalogue

  @id-planning-leaves-arguments-alone
  @level-fundamental
  @mode-property
  Scenario: Planning never changes the arguments of the caller
    Given an argument vector of the caller
    When the plan is changed after planning
    Then the vector of the caller is unchanged

  @id-script-options-map-to-runtime-flags
  @level-quick
  @mode-conformance
  Scenario: Script options map to the flags of the runtime and the script is split from its arguments
    Given the script argument and launch vectors of the launcher
    When the launcher splits script arguments and builds the launch vector of the runtime
    Then every split and every launch vector equals the stated one
