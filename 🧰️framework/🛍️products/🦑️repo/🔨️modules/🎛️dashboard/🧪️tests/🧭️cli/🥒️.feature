@capability-dashboard-cli
@comparison-ordered-json-v1
@oracle-dashboard-node-cli
Feature: The command line takes arguments, starts launches and addresses every task by one stable handle
  `semio commands`, `run`, `tasks`, `logs`, `stop`, `restart`, `kill` and `open` read their arguments the same way,
  hand a resolved launch to the workspace daemon and print and accept the session id of a task as its one handle.

  THE REFERENCE is Node: `util.parseArgs` tokenizes the arguments independently of the Rust parser and
  `util.stripVTControlCharacters` strips the control sequences of a log; the vectors are shared://🧭️cli/🔣️.json
  and the journeys run the real binary against an isolated daemon (`SEMIO_DASHBOARD_INSTANCE`) of a temporary workspace.

  @id-flags-bare-words-and-the-tail-after-the-double-dash-are-told-apart
  @level-fundamental
  @mode-differential
  Scenario: Flags, bare words and the tail after the double dash are told apart
    Given an argument list with valued flags, bare switches, words and a tail after `--`
    When a verb reads it
    Then valued flags take the next word or the text after `=`, switches take none and the tail is kept verbatim
    And a malformed flag is refused with its name

  @id-a-request-carries-parameters-extra-environment-and-arguments
  @level-fundamental
  @mode-differential
  Scenario: A request carries parameters, extra environment and arguments
    Given `--param`, `--env` and words after `--`
    When the verb builds the registry request
    Then each is in its place and a bare flag id switches the flag on
    And a bare choice or text id is refused with the way to write it

  @id-a-launch-becomes-the-group-message-the-daemon-starts
  @level-fundamental
  @mode-conformance
  Scenario: A launch becomes the group message the daemon starts
    Given a resolved launch with required services and several processes
    When the command line prepares the start
    Then the daemon gets the services first, then the processes, in one group with the launch's stop policy

  @id-a-running-task-is-the-launch-asked-for-when-command-words-and-parameters-agree
  @level-quick
  @mode-conformance
  Scenario: A running task is the launch asked for when command words and parameters agree
    Given a task that runs with the same command id, words and chosen parameters
    When the same launch is asked for again
    Then the running task is reused whatever the daemon normalised in its directory and environment

  @id-control-sequences-are-dropped-from-the-text-of-a-log
  @level-fundamental
  @mode-differential
  Scenario: Control sequences are dropped from the text of a log
    Given output that is not a terminal
    When a task's output is printed
    Then control sequences are removed, also across chunk borders, and the text stays unchanged

  @id-the-handle-printed-by-run-is-the-handle-of-tasks-logs-open-and-stop
  @level-long
  @mode-conformance
  Scenario: The handle printed by run is the handle of tasks, logs, open and stop
    Given a long-running command that declares a ready address
    When a developer runs it with `--detach --wait-ready`
    Then the first line carries the session id and the ready address is the last line alone
    And `tasks`, `logs`, `open` and `stop` find the same session by that id

  @id-a-command-id-or-a-group-id-names-the-live-session
  @level-long
  @mode-conformance
  Scenario: A command id or a group id names the live session
    Given the task is running
    When the developer gives its command id or the group part of its id to `logs`, `open` or `stop`
    Then the verb works on the live session
    And a command without a live session is refused by `stop` with the latest session named

  @id-a-position-in-a-listing-is-no-handle
  @level-long
  @mode-conformance
  Scenario: A position in a listing is no handle
    Given several tasks have run
    When the developer gives a bare number to `logs`
    Then the verb answers that no task matches and does not address another task

  @id-running-the-same-command-again-reuses-the-live-task
  @level-long
  @mode-conformance
  Scenario: Running the same command again reuses the live task
    Given the task is running
    When the developer runs the same command and parameters again
    Then the same handle is printed and no second process starts

  @id-a-finished-task-is-run-attached-and-stays-addressable-by-command
  @level-long
  @mode-conformance
  Scenario: A finished task is run attached to its exit code and stays addressable by command
    Given a command that prints a line and ends
    When a developer runs it without `--detach`
    Then the exit code is the command's and its output is printed
    And `logs` finds the output by the command id and `open` refuses it for lacking a ready address
    And `restart` starts the ended task again by its command id
