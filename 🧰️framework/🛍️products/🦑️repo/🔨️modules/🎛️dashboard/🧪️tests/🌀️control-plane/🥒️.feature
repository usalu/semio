@capability-dashboard-control-plane
@comparison-ordered-json-v1
@oracle-dashboard-node-child-process
Feature: One workspace dashboard controls developer processes
  The daemon owns local-only sessions and persists lifecycle events. Attached views consume
  session projections and bounded output replay. The scenarios below run the same child programs the
  reference runs and compare what the daemon reports with what the operating system did.

  THE REFERENCE is Node: its child_process module runs the shared child program (shared://🌀️control-plane/child.mjs)
  in a working directory and an environment of its own choosing and kills a whole process group, and plain
  JavaScript object semantics fold the environment of a task from the shared boundary table. The subject is a
  daemon served from the Rust daemon crate.

  @id-start-with-cwd-and-environment
  @level-fundamental
  @mode-differential
  Scenario: Start a task with its working directory and environment
    Given a workspace daemon and a command that reports where it runs and what it was marked with shared://🌀️control-plane/child.mjs
    When a developer starts the command
    Then one process starts with the command environment and workspace directory
    And its output matches execution through the Node reference runtime

  @id-detach-and-reconnect
  @level-fundamental
  @mode-differential
  Scenario: Detach and reconnect without losing processes
    Given a running session with output shared://🌀️control-plane/child.mjs
    When every dashboard view disconnects and a new view attaches
    Then the running session is restored with bounded output replay
    And connecting a second view does not start a second daemon or duplicate the command

  @id-no-orphans-after-shutdown
  @level-fundamental
  @mode-differential
  @platform-darwin-arm64
  @platform-darwin-x64
  @platform-linux-x64
  @platform-linux-arm64
  Scenario: Shutdown leaves no orphan process and releases the port
    Given a server that starts a helper process of its own shared://🌀️control-plane/child.mjs
    When the workspace shuts down
    Then neither the server nor its helper survives
    And the port of the server is free again

  @id-task-environment-boundary
  @level-fundamental
  @mode-differential
  Scenario: Each task owns its process authority instead of inheriting the view's
    Given the environment of a view, the variables a command declares and the boundary table shared://🌀️control-plane/🔣️.json
    When the daemon folds the environment of the task
    Then the view's process authority is discarded, the declared variables win and the terminal is provided
