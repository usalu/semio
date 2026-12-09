@capability-graph-native-prerequisites
@oracle-networkx-native-prerequisites
@comparison-ordered-json-v1
Feature: Prepare Owned Graph Sources Before Compilation
  A native build is preceded by the graph generators of every graph owner it consumes. The subject is the preparation
  inference of the build graph; networkx restates the same relation as ancestors in a directed graph of generators and
  builds, and as topological generations.

  @id-component-with-a-transitive-graph-owner
  @level-quick
  @mode-differential
  Scenario: Compile a component with a transitive graph owner
    Given the declared owners shared://🧩️native-prerequisites/🔣️.json and a component whose Cargo dependency owns a graph manifest
    When the developer starts the component
    Then the task graph schedules the owner graph generator first

  @id-each-graph-owner-compiles-independently
  @level-quick
  @mode-differential
  Scenario: Compile each graph owner independently
    Given the declared graph owners shared://🧩️native-prerequisites/🔣️.json and their output catalogs
    When a native build is selected for an owner
    Then its graph generator is a prerequisite of that build
