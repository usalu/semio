@capability-repo-cli-entrypoint-routing
@oracle-repo-cli-entrypoint-sqlite
@comparison-ordered-json-v1
Feature: One native repository entrypoint
  The native `repo` binary selects exactly one route for every argument vector before any command parses its own
  flags: `build` (the owned build script), `mcp` (the stdio protocol), `dashboard` (its authored native run
  target), `script` (a script file run by the provisioned runtime), `workspace` (a command of the workspace script
  router) or `domain` (a native command). The route table is frozen as language-neutral vectors; every route keeps
  the complete argument tail and only the documented rewrites change it (the word `mcp` or `dashboard` is dropped
  behind the process port options, `dashboard` expands to its run target, `journeys` to its os-dev target and
  `test` to `test-file --affected`).

  The subject is `plan_native_entrypoint` of the `repo-cli` crate. The reference restates the route table as SQL:
  SQLite evaluates the port options prefix, the build verbs, the test operand rules and the script options over the
  JSON argument vector with recursive queries, so the rule is read by an engine that shares no code with the crate.

  @id-build-commands-preserve-argument-tail
  @level-fundamental
  @mode-differential
  Scenario: Build commands preserve their complete argument tail
    Given the shared native entrypoint vectors shared://🚪️entrypoint/🔣️.json
    When each native implementation selects a route
    Then build commands enter the owned build script unchanged
    And only explicit mcp selects stdio protocol
    And dashboard expands to its authored native run target
    And domain commands retain their original arguments

  @id-os-mcp-route-keeps-its-arguments
  @level-fundamental
  @mode-differential
  Scenario: The explicit OS MCP route retains its exact arguments
    Given the explicit native dev mcp stdio os vectors shared://🚪️entrypoint/🔣️.json
    When each native implementation selects a route
    Then dev mcp stdio os selects the workspace script router with its exact arguments and opaque tail
    And a neighbouring provider or transport stays on the generic workspace route

  @id-script-route-keeps-every-argument
  @level-fundamental
  @mode-differential
  Scenario: A script runs through the provisioned runtime
    Given an argument vector that names a script file, optionally led by the neutral watch and cwd options shared://🚪️entrypoint/🔣️.json
    When the launcher plans the route
    Then the script route keeps every argument unchanged
    And the neutral options map to the flags of the selected runtime
    And no runtime has to be installed because the launcher provisions the pinned one
