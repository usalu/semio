@capability-dashboard-registry @oracle-dashboard-ajv-registry @comparison-ordered-json-v1
Feature: The command registry is the only source of what the dashboard and the command line can start
  Runnable things are declared once, next to their owner (`metadata.semio.dashboard` of a project manifest, the
  `🎮️commands.json` of an open ticket, the generated playground catalog) or discovered from Nx. The registry offers
  each as one command with an identity, a verb, its parameters and the launch it resolves to. The interactive
  launcher and `semio commands`, `semio run` read the same registry. Everything resolves as plain argument lists;
  no launch file exists. Scenarios here run on the frozen workspace `shared://🎮️registry/🏗️workspace.json`; an
  independent resolver written from fleet-plan §2.2 and Ajv (the registry schema) produce the same results as the
  `semio` binary.

  @id-the-registry-lists-exactly-the-commands-its-sources-declare @level-quick @mode-conformance
  Scenario: The registry lists exactly the commands its sources declare
    Given the fixture workspace with manifests, a published Nx graph, a playground catalog and tickets (`shared://🎮️registry/🎯️launches.json`)
    When a developer lists the registry with `semio commands --json --all`
    Then the ids equal those an independent walk of the sources derives
    And every entry validates against `RegistryEntry` of the registry schema
    And no root workspace script is a command and the commands of a closed ticket are unlisted

  @id-a-selection-resolves-to-the-launch-the-declarations-state @level-quick @mode-conformance
  Scenario: A selection resolves to the launch the declarations state
    Given a target, a tool, a group, a compound, a ticket tool and a playground with chosen parameters (`shared://🎮️registry/🎯️launches.json`)
    When a developer resolves each with `semio run <id> --param k=v --dry-run`
    Then the launch equals the one an independent resolver derives, requirements included
    And the launch validates against `Launch` of the registry schema

  @id-global-axes-reach-tools-by-verb-and-nx-flags-stay-with-nx @level-quick @mode-conformance
  Scenario: Global axes reach tools by verb and Nx flags stay with Nx
    Given a tool whose verb a global axis names and an axis that only changes Nx flags (`shared://🎮️registry/🎯️launches.json`)
    When the developer lists the tool's parameters
    Then the axis with environment effects is offered and the Nx-only axis is not
    And the Nx flags of an offered axis are ignored on the tool

  @id-requirements-and-compound-members-pin-parameters-and-environment @level-quick @mode-conformance
  Scenario: Requirements and compound members pin parameters and environment
    Given a requirement and a compound member in object form with parameters and environment (`shared://🎮️registry/🎯️launches.json`)
    When the developer resolves the command
    Then the required command starts with the pinned parameters and the member environment

  @id-playground-facts-come-from-the-catalog-row-of-the-plugin @level-quick @mode-conformance
  Scenario: Playground facts come from the catalog row of the plugin
    Given a catalog row that declares a hub, data directories, local-only and a viewer path (`shared://🎮️registry/🎯️launches.json`)
    When the developer chooses a user slot, the hub, local-only and the viewer role
    Then the shell receives its slot's data directory, the hub address and the local-only switch
    And the viewer role opens the declared path

  @id-free-extra-environment-and-arguments-reach-the-launch @level-quick @mode-conformance
  Scenario: Free extra environment and arguments reach the launch
    Given a launch started with `--env KEY=value` and words after `--` (`shared://🎮️registry/🎯️launches.json`)
    When the registry resolves it
    Then every process of the launch carries the environment and the words follow `--`
    And a runner variable the dashboard owns is refused

  @id-a-selection-the-declarations-do-not-allow-is-refused-before-anything-starts @level-quick @mode-conformance
  Scenario: A selection the declarations do not allow is refused before anything starts
    Given a missing required parameter, an unknown value, an unknown parameter and an unknown command (`shared://🎮️registry/🎯️launches.json`)
    When the developer asks for the launch
    Then the registry names the problem, prints nothing on stdout and exits with status 2

  @id-declarations-that-break-the-schema-are-reported-with-their-file @level-quick @mode-conformance
  Scenario: Declarations that break the schema are reported with their file
    Given a project manifest with a group that still uses the single `target` key (`shared://🎮️registry/🎯️launches.json`)
    When the developer proves the workspace with `semio commands --check`
    Then the problem names the manifest and the unknown field and the status is not zero

  @id-two-services-never-claim-one-port-and-the-graph-is-whole @level-quick @mode-conformance
  Scenario: Two services never claim one port and the graph is whole
    Given commands of different owners that declare the same ready port, a playground renderer without its Nx target and a published graph that records plugin errors (`shared://🎮️registry/🎯️launches.json`)
    When the developer proves the workspace with `semio commands --check`
    Then each is a problem naming the port, the renderer target or the plugin error
    And targets and tools of one project that share a port are alternatives and are not reported

  @id-semio-has-only-the-dashboard-verbs @level-quick @mode-conformance
  Scenario: Semio has only the dashboard verbs
    Given a verb the dashboard does not answer, such as a route of the root script (`shared://🎮️registry/🎯️launches.json`)
    When the developer runs it with `semio`
    Then nothing is forwarded to another script, the usage is printed and the status is 2
    And `semio --help` prints the usage with every flag and the status is 0

  @id-a-process-time-limit-reaches-every-authored-command-verb @level-quick @mode-conformance
  Scenario: A Process Time Limit Reaches Every Authored Command Verb
    Given a global environment axis with appliesTo all true (`shared://🎮️registry/🎯️axes.json`)
    When build, setup and a future command verb are offered
    Then the axis is offered for every authored verb
    And playgrounds receive it only when playground true is explicit
    And tools ignore axes whose only effects are build flags
    And all false or all combined with verbs is refused

  @id-project-aliases-follow-manifest-ownership @level-quick @mode-conformance
  Scenario: Project aliases follow manifest ownership
    # The independent SQLite model of the oracle role judges the committed vector alone: the inventory crate has no public seam for the fold, so the Rust side asserts the same vector in its own unit test `graph_aliases_follow_manifest_ownership`.
    Given the project graph and manifests of `shared://🎮️registry/project-aliases.json`
    When the registry folds the manifests into the projects it knows
    Then every project is named by its manifest and keeps its directory
    And a second project that takes a name already used is a conflict and never replaces the first

  @id-an-unchanged-catalogue-keeps-its-projection-across-discovery @level-quick @mode-conformance
  Scenario: An unchanged catalogue keeps its projection across discovery
    # The independent SQLite model of the oracle role judges the committed vector alone: the discovery job has no public seam, so the Rust side asserts the same vector in its own unit test `unchanged_catalogue_keeps_the_projection_across_discovery`.
    Given the catalogue publications of `shared://🎮️registry/catalogue-publication.json`
    When discovery publishes its phases
    Then an unchanged catalogue is projected once and shared by every phase
    And a changed or added manifest publishes one more generation
