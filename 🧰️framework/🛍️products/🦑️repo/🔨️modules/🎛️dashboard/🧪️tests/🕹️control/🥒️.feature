@capability-dashboard-control
@comparison-ordered-json-v1
@oracle-dashboard-node-child-process
Feature: Tasks are controlled without a terminal
  `semio run`, `tasks` and `logs` use the same sessions as the dashboard view: they start a launch and
  wait for it, list and act on tasks, and read the log files with or without a daemon.

  THE REFERENCE is Node: its own child_process and http modules start the same child programs
  (shared://🌀️control-plane/child.mjs) and serve the ports whose addresses a launch must report, so which
  address a launch returns, in which order its members become ready and which exit code a member ends with
  come from the programs and not from the daemon. The subject is a daemon served from the Rust daemon crate and
  the control functions of that crate.

  @id-launch-ready-address
  @level-fundamental
  @mode-differential
  Scenario: A launch starts services first and returns its ready address
    Given a compound with a required service, a server that declares a port and a client shared://🌀️control-plane/child.mjs
    When the launch runs and waits until it is ready
    Then the sessions start in order and the launch returns the ready address of the server
    And a stop of the server ends the group together
    And a service that already runs is reused by another launch

  @id-member-ends-before-ready
  @level-fundamental
  @mode-differential
  Scenario: A member that ends before it is ready fails the run
    Given a compound whose first member ends before it printed its address shared://🌀️control-plane/child.mjs
    When the launch runs and waits until it is ready
    Then it fails naming that member
    And the members after it fail too

  @id-cancelled-run
  @level-fundamental
  @mode-differential
  Scenario: A cancelled run starts nothing more
    Given a launch that waits for a service shared://🌀️control-plane/child.mjs
    When the run is cancelled
    Then the run ends as cancelled and the members that still wait never start

  @id-logs-without-daemon
  @level-fundamental
  @mode-differential
  Scenario: The log files are read without a daemon
    Given an ended task and no running daemon shared://🌀️control-plane/child.mjs
    When the developer asks for its logs
    Then the log files are written out
