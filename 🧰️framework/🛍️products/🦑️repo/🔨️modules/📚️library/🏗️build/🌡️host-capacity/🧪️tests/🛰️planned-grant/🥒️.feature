@capability-host-capacity-planned-grant
@oracle-host-capacity-sqlite-planned-grant
@comparison-ordered-json-v1
Feature: A run holds its execution memory only while it executes
  A run whose plan the host service makes waits for planning and graph derivation under a small quiet grant and
  grows it into its full request only when it executes, so it never starves the graph worker it waits for. A
  verified graph reply that is small enough gets a bounded projection grant, and compiler preparation restores the
  ordinary reservation, while an absent, a large or a disabled dry-run reply keeps ordinary admission. SQLite decides
  the bound, whether a command projects, whether a dependency reader waits and whether it upgrades, from the
  committed hosts and vectors.

  @id-planned-run-waits-small
  @level-quick
  @mode-conformance
  Scenario: A planned run waits small
    Given the hosts and planned runs shared://🛰️planned-grant/🔣️.json
    When a run whose plan is made by the host service waits for planning and graph derivation
    Then it holds a small quiet grant and never the memory it executes with

  @id-planned-run-executes-full
  @level-quick
  @mode-conformance
  Scenario: A planned run executes full
    Given the hosts and planned runs shared://🛰️planned-grant/🔣️.json
    When a planned run whose plan arrived and whom the scheduler lets start admits its execution
    Then its grant grows into the full request, is no longer quiet and tells the plan the granted jobs

  @id-graph-worker-is-not-starved
  @level-quick
  @mode-conformance
  Scenario: The graph worker is not starved by the runs that wait for it
    Given the hosts and planned runs shared://🛰️planned-grant/🔣️.json
    When the host has no room for the full grant of a planned run beside a worker that asks for memory
    Then the worker is admitted at once

  @id-dependency-reader-waits-quiet
  @level-quick
  @mode-differential
  Scenario: A dependency reader waits under the quiet grant and upgrades only when it executes
    Given the hosts and planned runs shared://🛰️planned-grant/🔣️.json
    When a reader of the dependencies waits for a writer, is cancelled, or needs no dependencies
    Then SQLite decides whether it waits and whether it upgrades, and the grant is quiet while it waits and full afterwards

  @id-verified-reply-gets-a-bounded-projection-grant
  @level-quick
  @mode-differential
  Scenario: The verified graph reply gets bounded projection capacity and compiler preparation restores the ordinary reservation
    Given the hosts and planned runs shared://🛰️planned-grant/🔣️.json
    When commands with a verified graph reply of a size, an absent reply, a large reply and a disabled dry-run option are admitted
    Then SQLite derives the projection bound and which commands project, the others keep ordinary admission

  @id-partial-upgrade-cannot-start-cargo-preparation
  @level-quick
  @mode-differential
  Scenario: A partial upgrade cannot start Cargo descriptor preparation
    Given the hosts and planned runs shared://🛰️planned-grant/🔣️.json
    When the host holds less than the full compilation request beside its floor
    Then the preparation is refused with the planner compilation key and the grant stays below the full request

  @id-projection-fits-beside-a-blocked-execution
  @level-quick
  @mode-conformance
  Scenario: A bounded projection fits beside a blocked execution request and releases its reservation
    Given the hosts and planned runs shared://🛰️planned-grant/🔣️.json
    When an execution request waits behind a held blocker and a projection is admitted beside it
    Then the projection holds the bound while it runs and releases it, and the execution is cancelled with its reason
