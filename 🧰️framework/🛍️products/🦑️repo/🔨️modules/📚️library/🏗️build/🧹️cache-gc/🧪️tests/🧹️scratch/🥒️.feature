@capability-scratch-sweep
@oracle-scratch-sweep-deepdiff
@comparison-ordered-json-v1
Feature: Stale Scratch Is Swept By The Cache Collector
  The scratch area is declared once by the cache ledger and collected by the cache collector. Scratch directories are named by the process that owns them. The independent reference writes the same directories with its own tools, decides by the declared unit pattern and ages which of them go, removes them and lets DeepDiff say which entries of the snapshot disappeared.

  @id-dead-owners-old-scratch-goes
  @level-quick
  @mode-differential
  Scenario: A Dead Owner's Old Scratch Goes
    Given scratch directories named by their owner process shared://🧹️scratch/🔣️.json
    When the cache collector collects the declared scratch area
    Then every directory whose process is gone and that is old enough is removed

  @id-live-owners-scratch-stays
  @level-quick
  @mode-differential
  Scenario: A Live Owner's Scratch Stays
    Given a scratch directory whose process is alive shared://🧹️scratch/🔣️.json
    When it is collected, however old it is
    Then it is kept, as is every directory that is young or not named by an owner

  @id-dry-run-removes-nothing
  @level-quick
  @mode-differential
  Scenario: A dry run plans the removal and removes nothing
    Given scratch directories named by their owner process shared://🧹️scratch/🔣️.json
    When the cache collector plans the collection of the scratch area without applying it
    Then the plan names exactly the directories a real collection removes and every directory is still there

  @id-home-and-unit-pattern-are-declared-once
  @level-fundamental
  @mode-conformance
  Scenario: The scratch module and the ledger declare the same home and the same unit pattern
    Given the scratch module creates a directory in a repository root
    When the declared area of the ledger is read
    Then the directory lies in the home the area declares and its name matches the unit pattern of the area
