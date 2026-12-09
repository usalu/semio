@capability-repo-cli-workspace-entrypoint
@no-oracle-repo-cli-owned-workspace-entrypoint
@comparison-ordered-json-v1
Feature: The workspace entrypoint is declared once and every document that names it agrees
  The developer client starts the Rust binary its declared build produces, the workspace script router answers
  `--help` for exactly the invocations of the unmodified root script, and the frozen native entrypoint vectors
  conform to their schema. All three are declarations this repository makes about itself, read from its own
  documents; no third party produces or consumes them.

  @id-developer-client-starts-declared-build
  @level-fundamental
  @mode-conformance
  Scenario: The developer client starts the Rust binary produced by its declared build
    Given the declared developer client shared://🏁️workspace-entrypoint/developer-client.json
    When the client project and the native project are read
    Then the client build depends on the declared build and its dev target runs the declared action in the native build directory
    And the native build intent names the declared binary

  @id-workspace-script-help-identifies-root-invocation
  @level-fundamental
  @mode-conformance
  Scenario: Workspace script help identifies the unmodified root invocation
    Given the workspace script help invocations shared://🚪️entrypoint/workspace-script-help.json and the help vectors shared://🚪️entrypoint/🔣️.json
    When each invocation and each help vector is classified
    Then only the root script followed by words is a workspace invocation, with the separators of the platform
    And the help of a workspace invocation names its usage and equals the frozen German or English page

  @id-entrypoint-vectors-conform-to-schema
  @level-fundamental
  @mode-conformance
  Scenario: The frozen entrypoint vectors conform to their schema
    Given the native entrypoint vectors shared://🚪️entrypoint/🔣️.json
    When they are validated against the entrypoint schema
    Then no violation is reported
