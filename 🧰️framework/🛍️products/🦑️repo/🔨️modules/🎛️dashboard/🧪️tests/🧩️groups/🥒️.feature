@capability-dashboard-groups
@oracle-dashboard-node-process-groups
@comparison-ordered-json-v1
Feature: The daemon starts a launch as a group
  A launch is the processes of one command or compound in order, preceded by the services it requires.
  The daemon owns the order: it starts or reuses the required services, waits for their readiness, then
  starts each process after the previous one is ready when that one declares readiness. Processes that
  wait for an earlier one are visible as pending sessions. A compound that stops together ends with its
  first member.

  THE REFERENCE is an independent orchestrator written in TypeScript on Node's child_process and net modules: it
  starts the very same Node child programs of shared://🌀️control-plane/child.mjs, decides readiness by connecting
  to the declared port instead of reading the printed address, and applies the rules of this feature on its own.
  The subject is a daemon served from the dashboard daemon crate on a thread of the host and the control surface
  of the dashboard that launches groups on it. Both project the same facts: the order in which processes started,
  who waited, who ended and who never got a process.

  @id-services-first
  @level-fundamental
  @mode-differential
  Scenario: Start the services a command requires first
    Given a command that requires a service which declares a port shared://🌀️control-plane/child.mjs
    When the developer starts the command
    Then the service starts first
    And the command stays pending until the service printed its address
    And the command then starts

  @id-reuse-running-service
  @level-fundamental
  @mode-differential
  Scenario: Reuse a running service
    Given a service that already runs under the same command identifier shared://🌀️control-plane/child.mjs
    When another command that requires it starts
    Then no second process of the service starts
    And the command starts once the running service is ready

  @id-members-in-order
  @level-fundamental
  @mode-differential
  Scenario: Start the members of a compound in order
    Given a compound of a server that declares a port and a client that does not shared://🌀️control-plane/child.mjs
    When the developer starts the compound
    Then the client is pending while the server starts
    And the client starts after the server printed its address
    And both sessions carry the compound's group identifier

  @id-stop-together
  @level-fundamental
  @mode-differential
  Scenario: Stop the members of a compound together
    Given a running compound that stops together shared://🌀️control-plane/child.mjs
    When one member ends or is stopped
    Then the other members receive the stop request and end
    And pending members that never started end without a process

  @id-member-fails-to-become-ready
  @level-fundamental
  @mode-differential
  Scenario: Fail the launch when a member cannot become ready
    Given a compound whose first member ends before it printed its address shared://🌀️control-plane/child.mjs
    When the developer starts the compound
    Then the pending members fail with the reason in their output
    And the requesting view receives an error naming the member

  @id-cancel-starting-launch
  @level-fundamental
  @mode-differential
  Scenario: Cancel a launch that is still starting
    Given a launch that waits for a service shared://🌀️control-plane/child.mjs
    When the developer cancels it
    Then the pending members end without ever starting a process
