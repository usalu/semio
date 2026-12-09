@capability-dashboard-supervisor
@comparison-ordered-json-v1
@oracle-dashboard-node-child-process
Feature: The supervisor owns the processes of a workspace
  Tasks run under the daemon, not under a view. They end with an exit code, stop in escalating steps,
  take their input without losing it, and start in the environment of the view that asked.

  THE REFERENCE is Node: the same child program (shared://🌀️control-plane/child.mjs) is run by Node's own
  child_process module, so the exit codes, the output, the signal deaths and the environment of the program come
  from the operating system and not from the daemon, and the selected time limit is read with Node's own number
  parsing. The subject is a daemon served from the Rust daemon crate that runs the same program as a task.

  @id-task-exit-and-replay
  @level-fundamental
  @mode-differential
  Scenario: A task runs to its exit code and later views and a restarted daemon replay its output
    Given a task that prints and exits with code 7 shared://🌀️control-plane/child.mjs
    When a second view attaches, and after a restart of the daemon a third view attaches
    Then each of them receives the output and the exit code
    And the replay of the second view starts, completes and ends in order
    And the log files answer without a daemon

  @id-restart-same-log
  @level-fundamental
  @mode-differential
  Scenario: A restart runs the task again into the same log
    Given an ended task shared://🌀️control-plane/child.mjs
    When the developer restarts it
    Then a new process runs the same command
    And the output of both runs is in one log

  @id-title-and-screen
  @level-fundamental
  @mode-differential
  Scenario: A child title and a full-screen program reach every view
    Given a task that sets a title and a task that takes the alternate screen shared://🌀️control-plane/child.mjs
    When a view attaches after both printed
    Then it reads the title and the screen of the program

  @id-environment-of-the-asking-view
  @level-fundamental
  @mode-differential
  Scenario: A task starts in the environment of the view that asked for it
    Given two views with different environments attached to one daemon shared://🌀️control-plane/child.mjs
    When the second view starts a task
    Then the task sees the second view's variables and xterm-256color as its terminal
    And it sees none of the daemon's own variables

  @id-stop-escalates
  @level-fundamental
  @mode-differential
  @platform-darwin-arm64
  @platform-darwin-x64
  @platform-linux-x64
  @platform-linux-arm64
  Scenario: Stopping escalates and killing reports the signal death
    Given a task that ends on interrupt, a task that ignores interrupts and a task to kill shared://🌀️control-plane/child.mjs
    When the developer stops the first, kills the third and then stops the second
    Then an interrupted task reports 130 and a killed task 137
    And the task that ignores interrupts ends by termination after the interrupt grace

  @id-input-in-full
  @level-fundamental
  @mode-differential
  Scenario: Terminal input is queued and delivered in full
    Given a task that counts the lines it reads shared://🌀️control-plane/child.mjs
    When a view pastes five hundred lines at once
    Then the task read every line and ends
    And input for an ended task is answered with the error not_running

  @id-selected-deadline
  @level-fundamental
  @mode-differential
  Scenario: Every Launched Process Owns One Selected Deadline
    Given an external process with a finite selected process time limit shared://🌀️control-plane/⏱️deadline.json and the control-plane vectors shared://🌀️control-plane/🔣️.json
    When output, readiness probes and reconnects continue
    Then its original monotonic deadline does not renew
    And expiry stops its owned process tree through supervised escalation
    And its terminal state and retained log truthfully report time limit exhaustion
    And absent or zero selections remain unbounded
    And invalid selections are refused before spawning
    And an explicit restart receives a fresh selected deadline

  @id-signaled-receipt
  @level-fundamental
  @mode-differential
  @platform-darwin-arm64
  @platform-darwin-x64
  @platform-linux-x64
  @platform-linux-arm64
  Scenario: A signaled task retains its exit receipt and a restart replaces its running identity
    Given a process with the numeric exit value also used by Windows for a pending process shared://🌀️control-plane/exit-status.json and shared://🌀️control-plane/child.mjs
    When the process handle has signaled termination
    Then reattaching shows its final output and the operating system's exit code
    When the developer restarts the task
    Then a stop for the old process instance is refused and a stop for the current instance still works
