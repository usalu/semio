@capability-dashboard-coverage
@oracle-dashboard-ajv-registry-coverage
@comparison-ordered-json-v1
Feature: The command registry covers the complete workspace
  The dashboard is the only control plane, so every runnable thing of a workspace must be a registry command that
  resolves. The Rust registry lists and resolves the frozen workspace of the registry case; an independent TypeScript
  resolver written from the registry contract reads the published build graph, the manifests, the playground catalog
  and the open tickets itself, and Ajv validates every declaration against the registry schema. Both state the same
  commands, the same references, the same launches and the same ready ports.
  This is the hermetic reduction of what ran against the real monorepo with a built binary: the frozen workspace
  keeps every kind of command, a target configuration and a documented port claim, and nothing here reads the
  developer's repository, an installed dashboard or the network.

  @id-every-source-command-is-listed-and-nothing-else
  @level-fundamental
  @mode-differential
  Scenario: Every target, playground variant, declaration and open ticket command is listed
    Given the frozen workspace shared://🎮️registry/🏗️workspace.json and the coverage vectors shared://🗺️coverage/🔣️.json
    When the registry is listed with every command included
    Then each target, variant, tool, compound, group and ticket command of the sources is listed with its kind and no listed command exists in no source

  @id-the-published-graph-has-no-errors-and-no-fixture-project
  @level-fundamental
  @mode-differential
  Scenario: The published project graph has no errors and no fixture manifest is a project
    Given the frozen workspace shared://🎮️registry/🏗️workspace.json and the coverage vectors shared://🗺️coverage/🔣️.json
    When the errors and the roots of the projects the registry read are inspected
    Then there are no errors, no project lives in a fixtures folder and no project name occurs twice

  @id-the-workspace-check-reports-zero-problems
  @level-fundamental
  @mode-differential
  Scenario: The workspace check reports zero problems
    Given the frozen workspace shared://🎮️registry/🏗️workspace.json and the coverage vectors shared://🗺️coverage/🔣️.json
    When the registry checks every declaration, reference and default resolution
    Then it reports no problem and as many source commands as the listing holds

  @id-every-declaration-is-valid-against-the-registry-schema
  @level-fundamental
  @mode-differential
  Scenario: Every dashboard declaration of every project manifest and ticket document is valid
    Given the frozen workspace shared://🎮️registry/🏗️workspace.json and the coverage vectors shared://🗺️coverage/🔣️.json
    When every dashboard block of every project manifest and every open ticket command document is validated
    Then all of them are valid

  @id-every-reference-names-something-that-exists
  @level-fundamental
  @mode-differential
  Scenario: Every declared reference names something that exists
    Given the frozen workspace shared://🎮️registry/🏗️workspace.json and the coverage vectors shared://🗺️coverage/🔣️.json
    When each requirement, compound member and group target and project is looked up in the sources
    Then no reference dangles

  @id-every-target-configuration-resolves-through-its-colon-id
  @level-quick
  @mode-differential
  Scenario: Every target configuration resolves through its colon id
    Given the frozen workspace shared://🎮️registry/🏗️workspace.json and the coverage vectors shared://🗺️coverage/🔣️.json
    When each configuration of a target is resolved by its project:target:configuration id
    Then it resolves and the launch names the configuration

  @id-every-command-resolves-to-the-launch-the-oracle-states
  @level-quick
  @mode-differential
  Scenario: Every command resolves to the launch the independent resolver states
    Given the frozen workspace shared://🎮️registry/🏗️workspace.json and the coverage vectors shared://🗺️coverage/🔣️.json
    When every command is resolved with the parameters its declaration requires
    Then its command, arguments, environment, working directory, ready address and requirements equal the independent resolver's

  @id-every-ready-port-is-unique-or-documented-as-shared
  @level-quick
  @mode-property
  Scenario: Every ready port is unique among commands that can run together or is documented as shared
    Given the frozen workspace shared://🎮️registry/🏗️workspace.json and the coverage vectors shared://🗺️coverage/🔣️.json
    When the ready ports of every command are grouped by port
    Then every port belongs to one command or to a group documented as sharing it
