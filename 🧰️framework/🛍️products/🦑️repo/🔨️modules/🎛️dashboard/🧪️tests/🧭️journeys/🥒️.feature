@capability-dashboard-journeys
@comparison-ordered-json-v1
@no-oracle-dashboard-journeys
Feature: The dashboard is the only control plane for developer processes
  Real binary, real workspace daemon, fixture workspace under the journeys fixtures. A journey is a person's session
  with the real `semio` binary: the non-interactive verbs run from the TypeScript adapter, the interactive view runs
  inside a real pseudo-terminal from the Rust adapter, where portable-pty is the driver and vt100 the screen model.
  Every scenario id is the kebab-case title of the scenario, and its handler is the session itself.

  No library reproduces what this dashboard must show for these sessions, so the scenarios are conformance: the
  subject throws when what a person would read on the screen, in the task list or in the daemon deviates from the
  committed vectors of the journeys fixtures, and independent judges (the vt100 screen model, Ajv, SQLite, Node)
  read the same facts inside the handlers. The load scenarios and the real monorepo smoke are exhaustive.

  @id-actual-rust-journey-fixture-source-resolves-the-shared-authored-script
  @level-fundamental
  @mode-conformance
  Scenario: Actual Rust journey fixture source resolves the shared authored script
    Given the actual journey crate manifest and shared source contract
    Then its Rust imports and compile-time fixture include resolve the authored files
    And its immutable fixture script agrees with the independent filesystem oracle

  @id-actual-rust-journey-binary-selection-requires-the-owner-supplied-executable
  @level-fundamental
  @mode-conformance
  Scenario: Actual Rust journey binary selection requires the owner-supplied executable
    Given the shared executable selection contract
    Then an absent or empty owner-supplied executable is refused
    And an explicit owner-supplied executable path is retained without reading an installation record

  @id-a-selected-overview-task-can-be-stopped-in-both-languages
  @level-long
  @mode-conformance
  Scenario: A selected overview task can be stopped in both languages
    Given the isolated ordinary task and localized dashboard labels from the shared journey fixture
    When the developer searches for and starts the task and types into its output pane
    Then the independent terminal model shows the real process output
    When the developer switches to the overview, selects the running task and presses the Stop shortcut
    Then the overview and the workspace daemon both report the selected task as exited

  @id-a-selected-overview-task-can-be-stopped-during-disconnection
  @level-long
  @mode-conformance
  @platform-darwin-arm64
  @platform-darwin-x64
  @platform-linux-x64
  @platform-linux-arm64
  Scenario: A selected overview task can be stopped during disconnection
    Given the isolated ordinary task is running under the actual workspace daemon
    When the transport disconnects and the developer presses the Stop shortcut
    Then the independent terminal model shows the localized pending request and the process is still alive
    When the transport reconnects and the daemon replays the same running process
    Then the overview and the daemon both report that process has exited

  @id-a-launch-stranded-before-the-daemon-reaches-the-same-task-after-reconnect
  @level-long
  @mode-conformance
  @platform-darwin-arm64
  @platform-darwin-x64
  @platform-linux-x64
  @platform-linux-arm64
  Scenario: A launch stranded before the daemon reaches the same task after reconnect
    Given the launcher is connected to its workspace daemon through the private transport relay
    When the developer starts the localized task and the relay drops its first launch frame
    Then the process has no output while the connection is unavailable
    When the transport reconnects and the daemon replays its state
    Then the independent terminal model shows output from the task with the original session identifier
    When the developer withdraws a different unresolved launch before reconnecting
    Then the overview reports the withdrawal and the daemon has not run that task
    When the relay delivers the launch but disconnects before the dashboard receives its acknowledgement
    And the developer presses the localized Stop shortcut before reconnecting
    Then the overview and daemon report that exact launch ended without another Stop or a duplicate start

  @id-the-fleet-shows-live-detail-and-store-loss-in-both-languages
  @level-long
  @mode-conformance
  Scenario: The fleet shows live detail and store loss in both languages
    Given an isolated store publishing readiness for one origin
    When the developer opens the fleet from the keyboard, selects the origin and opens its detail
    Then the terminal shows the localized fleet overview and the selected origin's localized detail
    When the developer returns to the fleet overview and the store becomes unreadable
    Then the terminal reports the unavailable source and the keyboard can still return to the task overview
    When the store becomes readable again and the developer returns to the fleet
    Then the live origin is visible again

  @id-a-failed-check-restarts-from-its-selected-tasks-row
  @level-long
  @mode-conformance
  Scenario: A failed check restarts from its selected Tasks row
    Given the developer binds restart to a different chord
    When the developer launches a check that exits nonzero and selects its ended row in Tasks
    Then the footer shows the effective restart chord in the current language
    When the developer presses the visible restart chord
    Then the original session records the same exit and retains both attempts' output

  @id-a-second-dashboard-stops-only-the-selected-task-group
  @level-long
  @mode-conformance
  Scenario: A second dashboard stops only the selected task group
    Given the developer launches an independent-stop compound and a separate task
    When another dashboard attaches and selects a running member
    Then the footer shows its configured group stop chord and live member count in the current language
    When the developer presses the visible group stop chord
    Then both views see every original member end while the separate task keeps running
    And restarting one ended member runs it independently of the ended group

  @id-a-custom-filter-selects-the-right-task-and-fleet-origin-in-both-languages
  @level-long
  @mode-conformance
  Scenario: A custom filter selects the right task and fleet origin in both languages
    Given a live task, another running task, a ready worker and a missing worker
    When the developer filters tasks by localized status and name and stops the selected task
    Then the other task remains running
    When the developer filters origins, opens the matching worker, and returns to Fleet
    Then the filter and selected worker survive the detail round trip

  @id-a-draft-starts-and-is-discarded-after-visible-confirmation
  @level-long
  @mode-conformance
  Scenario: A draft starts and is discarded after visible confirmation
    Given an isolated workspace without the requested draft
    When a developer fills the required draft title in its launcher form
    Then no draft exists before the visible mutation confirmation
    When confirmation is cancelled and the developer returns to confirm the same form
    Then the actual supervised task creates the exact draft directory and shows its result
    When the required discard identifier is submitted and confirmed
    Then the actual supervised task removes only that draft and shows its result

  @id-a-closed-ticket-reopens-with-the-required-durable-human-prompt
  @level-long
  @mode-conformance
  Scenario: A closed ticket reopens with the required durable human prompt
    Given an isolated closed ticket with its prior interaction history
    When the developer tries its visible reopen form with an empty prompt
    Then no task starts and the closed document stays byte-for-byte unchanged
    When the exact human prompt is entered and the mutation is confirmed
    Then the supervised task shows the reopened ticket and exits successfully
    And independent JSON parsing proves open status, retained history and the exact new prompt
    And the important document is restored as an empty file

  @id-two-dashboard-users-can-create-a-first-ticket-without-overwriting-each-other
  @level-long
  @mode-conformance
  Scenario: Two dashboard users can create a first ticket without overwriting each other
    Given an empty ticket collection and two dashboard sessions sharing its repository
    When both users fill and confirm the same title with their own request and client
    Then one supervised operation opens exactly one durable ticket
    And the other operation reports that the title is already in use
    And the ticket contains precisely the winning request and client
    And the second dashboard can find the new ticket without a manual refresh

  @id-a-new-ticket-backed-task-appears-in-a-running-dashboard
  @level-long
  @mode-conformance
  Scenario: A new ticket-backed task appears in a running dashboard
    Given a dashboard loaded before the first ticket arrives in a pre-existing date folder
    When an open ticket and its command declaration arrive and the launcher is opened
    Then the declared task appears without manual refresh
    And the daemon runs its command and reports its output under the exact ticket command id
    When the developer stops the task and the ticket closes while the next launch form is open
    Then the dashboard refuses the stale launch and removes its choice
    And the exited task remains in the session history

  @id-the-terminal-driver-reports-physical-emoji-widths
  @level-long
  @mode-conformance
  @platform-win32-x64
  @platform-win32-arm64
  Scenario: The terminal driver reports physical emoji widths
    Given portable scalar and cluster width samples in an isolated Windows pseudo-terminal
    When the immutable fixture writes each sample and queries its actual console cursor through the system API
    Then the third-party VT100 model independently records the same emitted terminal bytes and cursor
    And both physical and model cursor facts are retained without substituting a terminal query reply

  @id-a-workspace-terminal-streams-shell-input-and-exits-inside-the-dashboard
  @level-long
  @mode-conformance
  Scenario: A workspace terminal streams shell input and exits inside the dashboard
    Given an isolated workspace and the immutable production developer terminal operation
    When its visible parameter form selects the platform shell and workspace directory
    And the developer submits echo SEMIO_TERMINAL_PROBE and exit through the task view
    Then the independent terminal shows the probe and the task ends with exit code 0
    And its raw process log retains exactly SEMIO_TERMINAL_PROBE before a newline or terminal cursor movement
    And an independent durable JSON receipt confirms the untouched parameters and isolated root

  @id-tabs-occupy-every-corner-and-own-fullscreen-and-close-controls
  @level-long
  @mode-conformance
  Scenario: Tabs occupy every corner and own fullscreen and close controls
    Given the dashboard with a task overview and an inactive command tab
    When a tab is dragged to all four corners
    Then the independent terminal model shows every corner slot preview and committed tab position
    And each three-row preview chip keeps its controls and matches the committed chip and seam exactly
    When its own fullscreen and restore controls are clicked
    Then its body receives focus without creating another window
    And changing tabs within fullscreen changes the visible body while retaining fullscreen
    When its close control is clicked
    Then only that tab disappears and the overview remains

  @id-launcher-text-editing-follows-the-visible-hardware-cursor
  @level-long
  @mode-conformance
  Scenario: Launcher text editing follows the visible hardware cursor
    Given a required text parameter containing wide text and a combining cluster
    When the developer moves its visible cursor, edits and pastes text
    Then the independent terminal model shows the cursor at the edited position
    And the started task receives the edited value

  @id-a-detached-server-prints-its-address-once-it-is-ready
  @level-long
  @mode-conformance
  Scenario: A detached server prints its address once it is ready
    Given a fixture server command that declares a ready port
    When a developer runs it detached and waits for readiness
    Then the command prints the ready address and exits 0
    And an HTTP request to that address answers 200
    And the task list shows it running with that address
    And its log contains the line the server printed
    When the developer stops the task
    Then the task is exited and the port refuses connections

  @id-a-compound-starts-its-members-in-order-and-stops-them-together
  @level-long
  @mode-conformance
  Scenario: A compound starts its members in order and stops them together
    Given a compound of two ready servers that stops together
    When a developer runs it detached and waits for readiness
    Then both addresses are printed and both servers answer 200
    And both tasks share one group
    When the developer stops one member with the group switch
    Then both tasks are exited and both ports refuse connections

  @id-a-command-that-requires-a-service-starts-it-first-and-waits-for-it
  @level-long
  @mode-conformance
  Scenario: A command that requires a service starts it first and waits for it
    Given a probe command that requires a ready server
    When a developer runs the probe attached
    Then the required server is running and ready before the probe starts
    And the probe output shows the server answer and the probe exits 0

  @id-restarting-a-task-keeps-its-environment-and-starts-a-new-process
  @level-long
  @mode-conformance
  Scenario: Restarting a task keeps its environment and starts a new process
    Given a long-running ticker started with an extra environment value
    When the developer restarts the task
    Then a new process id replaces the old one
    And the new output carries the same environment value

  @id-an-attached-run-exits-with-the-exit-code-of-its-task
  @level-long
  @mode-conformance
  Scenario: An attached run exits with the exit code of its task
    Given a fixture command that exits with a chosen code
    When a developer runs it attached with a code parameter
    Then the verb exits with that code
    And the task list records the code and the exited status

  @id-a-detached-task-survives-its-client-and-its-log-replays-from-the-start
  @level-long
  @mode-conformance
  Scenario: A detached task survives its client and its log replays from the start
    Given a ticker started detached
    When the client that started it has ended and another client reads the log
    Then the log replays the first line and keeps growing

  @id-every-verb-refuses-what-it-cannot-do-with-a-precise-message-and-exit-2
  @level-long
  @mode-conformance
  Scenario: Every verb refuses what it cannot do with a precise message and exit 2
    Given an unknown command id, a missing required parameter and an unknown task
    When a developer runs, stops and reads logs for them
    Then each verb exits 2 and names the problem on standard error

  @id-two-workspaces-never-share-a-daemon
  @level-long
  @mode-conformance
  Scenario: Two workspaces never share a daemon
    Given two fixture workspaces
    When a task runs in the first
    Then the second lists no task and the first lists exactly that task

  @id-a-resolved-launch-is-stable-and-independent-of-the-daemon
  @level-long
  @mode-conformance
  Scenario: A resolved launch is stable and independent of the daemon
    Given the fixture workspace and no running daemon
    When a developer runs a command with dry run twice
    Then both outputs are identical JSON and no daemon was started

  @id-a-task-is-started-from-the-launcher-receives-typed-words-and-shows-its-exit
  @level-long
  @mode-conformance
  Scenario: A task is started from the launcher, receives typed words and shows its exit
    Given the dashboard open in a pseudo-terminal on the fixture workspace
    When the developer opens the launcher with Ctrl+B n, types a search and presses Enter
    Then the task output is visible in a window titled after the task
    When the developer types words and presses Enter
    Then the task echoes them on the screen
    When the developer interrupts the task with Ctrl+B c
    Then the screen shows that the task ended

  @id-a-finished-task-shows-its-exit-code
  @level-long
  @mode-conformance
  Scenario: A finished task shows its exit code
    Given the dashboard open in a pseudo-terminal on the fixture workspace
    When the developer starts the fixture command that exits with code 3
    Then the screen shows the exit code 3 for that task

  @id-resizing-the-terminal-reflows-the-view-and-informs-the-task
  @level-long
  @mode-conformance
  Scenario: Resizing the terminal reflows the view and informs the task
    Given a running task that prints its terminal size
    When the pseudo-terminal is resized
    Then the screen is repainted for the new size
    And the task prints the new size

  @id-detaching-leaves-the-task-running-and-attaching-restores-its-output
  @level-long
  @mode-conformance
  Scenario: Detaching leaves the task running and attaching restores its output
    Given a running ticker in the dashboard
    When the developer detaches with Ctrl+B d and opens a new view
    Then the task is still running with the same process id
    And the new view replays the earlier output of the task

  @id-a-reattached-view-replays-a-gapless-run-of-the-task-output
  @level-long
  @mode-conformance
  Scenario: A reattached view replays a gapless run of the task output
    Given a ticker that has printed for twelve seconds before any view exists
    When a new view attaches, restores the task views and selects the task window
    Then the screen shows consecutive tick numbers without a gap

  @id-two-views-of-one-workspace-show-the-same-tasks
  @level-long
  @mode-conformance
  Scenario: Two views of one workspace show the same tasks
    Given a task started in the first view
    When a second view attaches to the same workspace
    Then the second view lists the same task

  @id-the-incremental-screen-equals-a-full-repaint
  @level-long
  @mode-conformance
  Scenario: The incremental screen equals a full repaint
    Given a running task in the dashboard
    When the screen is read and the terminal is resized there and back to force a full repaint
    Then both screens are equal outside the connection status

  @id-a-task-started-from-the-dashboard-is-listed-by-the-command-line
  @level-long
  @mode-conformance
  Scenario: A task started from the dashboard is listed by the command line
    Given a task started from the launcher
    When a developer lists the tasks with the command line
    Then the task appears with its command id and a running status

  @id-the-terminal-driver-preserves-committed-unicode-text
  @level-long
  @mode-conformance
  Scenario: The terminal driver preserves committed Unicode text
    Given the shared native console commit corpus
    When an independent raw terminal driver echoes each committed text
    Then its VT100 screen contains exactly the corpus text

  @id-a-configured-command-starts-with-one-click
  @level-long
  @mode-conformance
  Scenario: A configured command starts with one click
    Given a configured text parameter and keyboard focus in a text editor
    When the developer clicks the visible start action once
    Then the task starts once and receives the configured text

  @id-rendered-form-text-remains-inside-its-window
  @level-long
  @mode-conformance
  Scenario: Rendered form text remains inside its window
    Given a configuration form whose preview contains workspace paths with emoji
    When the form is painted and edited
    Then every body row stays between the window borders on the independent screen

  @id-a-control-space-prefix-arms-the-next-key
  @level-long
  @mode-conformance
  Scenario: A control-space prefix arms the next key
    Given a dashboard configured with the control-space prefix
    When the terminal sends the NUL byte for control-space
    Then the footer reports that the next key is armed
    And the following new-task key opens the launcher

  @id-hover-and-selection-are-visible-and-select-the-clicked-command
  @level-long
  @mode-conformance
  Scenario: Hover and selection are visible and select the clicked command
    Given a launcher displaying several fixture commands
    When the pointer moves over an unselected command and clicks it
    Then the independent terminal cell attributes show hover and selected states
    And activating the selection starts that command once

  @id-the-launcher-uses-all-available-window-space
  @level-long
  @mode-conformance
  Scenario: The launcher uses all available window space
    Given a 34-row terminal displaying thirteen fixture commands
    When the parameter form is hidden and the command tree is visible
    Then all thirteen command leaves fit in the available window body
    And no invisible form reserves an empty half of the window

  @id-a-listening-server-waits-for-a-successful-http-response
  @level-long
  @mode-conformance
  Scenario: A listening server waits for a successful HTTP response
    Given a real server listening on its declared port and returning HTTP 503
    When the dashboard reads its announced local address
    Then the task has no ready address while the service warms up
    When the same declared HTTP endpoint answers successfully
    Then the dashboard announces that address and the independent HTTP client receives HTTP 200

  @id-a-pending-http-probe-remains-responsive-and-is-cancelled-with-its-task
  @level-long
  @mode-conformance
  Scenario: A pending HTTP probe remains responsive and is cancelled with its task
    Given a listening server whose HTTP handler waits longer than the readiness probe budget
    When the dashboard checks readiness
    Then another control client lists tasks within the interaction budget
    When the developer stops the task
    Then the task exits and releases its port
    And a completed or cancelled probe cannot publish a ready address for that ended task

  @id-tabs-dock-with-a-preview-and-escape-cancels-the-drag
  @level-long
  @mode-conformance
  Scenario: Tabs dock with a preview and Escape cancels the drag
    Given the real dashboard with an overview and a launcher tab
    When a tab is held over the right edge of its group
    Then the independent VT100 screen shows the exact proposed destination tab and its controls
    When Escape cancels the gesture
    Then both tabs remain in their original group
    When the same gesture is released at the right edge
    Then two independently tiled windows appear
    And the committed destination chip and seam match the proposed glyphs at the same coordinates
    And a held divider follows repeated pointer movements across rendered frames
    And the incremental frame agrees with a full repaint

  @id-a-live-server-moves-between-split-axes-and-tabs-without-restarting
  @level-long
  @mode-conformance
  Scenario: A live server moves between split axes and tabs without restarting
    Given a running server with a terminal window
    When its tab is dragged beside and above the task overview and back into its tabs
    Then the independent terminal screen shows each preview and committed arrangement
    And the daemon retains exactly one task with the same session and process identity
    And the original server output remains in its logs

  @id-a-localized-form-submits-choices-flags-quoted-arguments-and-environment
  @level-long
  @mode-conformance
  Scenario: A localized form submits choices flags quoted arguments and environment
    Given a real dashboard in English or German and a required text choice and flag form
    When the developer types Unicode text chooses beta enables the flag and adds quoted arguments and environment
    Then the independent terminal shows localized required parameters and the start action
    And exactly one process receives the portable fixture output

  @id-settings-changes-persist-when-the-view-is-reopened
  @level-long
  @mode-conformance
  Scenario: Settings changes persist when the view is reopened
    Given an isolated dashboard with local preference events
    When the developer changes language and appearance in the visible settings pane
    Then the independent terminal shows German light preferences and the durable journal records both events
    When the developer detaches and opens another view without preference overrides
    Then the visible settings remain German and light

  @id-a-ready-server-opens-its-address-restarts-and-stops-from-the-view
  @level-long
  @mode-conformance
  Scenario: A ready server opens its address restarts and stops from the view
    Given a running ready server in the real dashboard
    When the developer activates its ready address
    Then an independent recording opener receives exactly its declared health address
    When another view opens with customized address and cancellation keys and starts a slow opener
    Then cancelling from the visible view ends only that opener and the server remains ready
    When the developer restarts the task through the visible view control
    Then the same task has a new process and its declared endpoint answers HTTP 200
    When the developer stops it through the visible view control
    Then the screen shows its end and its port refuses connections

  @id-a-read-only-repository-action-runs-from-the-launcher
  @level-long
  @mode-conformance
  Scenario: A read only repository action runs from the launcher
    Given one goal document in an isolated repository
    When the developer selects the repository goal list action and submits its visible form
    Then the independent terminal shows the exact goal line and successful exit
    And the goal document bytes are unchanged

  @id-native-files-browse-edit-unicode-save-reopen-conflict-and-discard-without-an-external-editor
  @level-long
  @mode-conformance
  Scenario: Native files browse edit Unicode save reopen conflict and discard without an external editor
    Given a real file in a nested isolated workspace directory
    When the developer browses it with the native Files action and filters the directory and file names
    And edits combining text and an emoji using the visible multiline hardware cursor
    And saves with the configurable native document action
    Then an independent filesystem read contains the exact Unicode document
    When a foreign writer replaces the file and the developer attempts another save
    Then the native view shows a conflict and preserves both the foreign file and local buffer
    And closing the dirty document retains it until explicit discard
    When the developer discards and reopens the file
    Then the native editor shows the foreign writer's document

  @id-german-native-files-use-customized-controls-and-retain-unsaved-changes-on-close
  @level-long
  @mode-conformance
  Scenario: German native files use customized controls and retain unsaved changes on close
    Given a German dashboard with customized file and save keys
    When the developer browses and edits a real UTF8 file
    Then the native view shows German file status and follows the configured save key
    And closing unsaved changes requests explicit localized discard

  @id-an-unresolved-language-has-no-preselection-and-cancels-without-a-preference-event
  @level-long
  @mode-conformance
  Scenario: An unresolved language has no preselection and cancels without a preference event
    Given no supported system or explicit language and no stored choice
    Then English and Deutsch appear without an active selection
    And Enter publishes no event before a choice is selected
    When the developer selects Deutsch and cancels before confirmation
    Then the view exits and no preference journal exists

  @id-an-explicit-language-choice-reopens-from-its-durable-event
  @level-long
  @mode-conformance
  Scenario: An explicit language choice reopens from its durable event
    Given no supported system or explicit language and no stored choice
    When the developer explicitly selects and confirms Deutsch
    Then the real dashboard displays German controls and commits one language event
    And reopening with the same unresolved environment uses that event without prompting again

  @id-a-task-speaks-the-language-the-command-line-speaks
  @level-long
  @mode-conformance
  Scenario: A task speaks the language the command line speaks
    Given a workspace task that prints the language it was told
    When the developer runs it with the German and then the English language
    Then the task printed German and then English, whatever the operating system language is

  @id-a-task-speaks-the-language-the-dashboard-speaks
  @level-long
  @mode-conformance
  Scenario: A task speaks the language the dashboard speaks
    Given a German dashboard and an English dashboard of one workspace
    When each dashboard starts the same finite task from its launcher
    Then the task started from the German dashboard printed German and the other printed English

  @id-a-cancelled-task-replays-its-exact-terminal-receipt-after-reattaching
  @level-long
  @mode-conformance
  Scenario: A cancelled task replays its exact terminal receipt after reattaching
    Given a workspace task that emits a distinctive final line when interrupted
    When the developer launches it from the keyboard, sends input and stops it
    Then the live view shows that task's terminal receipt and exact exit code
    And a fresh view and the task log replay the same receipt without launching the task again
    And stopping and restarting the daemon preserves the same task and receipt

  @id-maximum-native-document-stays-responsive
  @level-long
  @mode-conformance
  Scenario: Maximum native document stays responsive
    Given a 1 MiB Unicode document inside a dedicated directory of 4096 entries
    When I browse and load it within the authored 5000 millisecond budgets
    Then end navigation and Unicode editing repaint within 1000 milliseconds each
    And both viewport directions stay responsive
    And closing the dirty document retains its buffer and original disk bytes
    And returning to editing cancels the pending close rather than claiming worker cancellation

  @id-open-one-archived-task-without-replaying-the-other-retained-outputs
  @level-long
  @mode-conformance
  Scenario: Open one archived task without replaying the other retained outputs
    Given a cold workspace with 128 retained tasks whose logs total 32 MiB
    When a person filters the task catalogue and opens the selected archived task
    Then the exact retained receipt is shown on screen
    And the person can launch and stop a new task using either supported language
    And the archived receipt and new task identity remain available through the daemon

  @id-launch-or-preview-one-repository-test-file-from-the-keyboard
  @level-long
  @mode-conformance
  Scenario: Launch or preview one repository test file from the keyboard
    Given the authored repository test-file action is visible in the launcher
    When a person enters a workspace-relative test path with spaces and a leading dash
    Then the run or preview mode reaches the repository test gate as one literal path operand
    And the daemon retains the launched task's output and exit

  @id-preview-a-native-test-through-the-repository-gate
  @level-long
  @mode-conformance
  Scenario: Preview a native test through the repository gate
    Given the unchanged repository test-file action has the native Go test planning laws
    When a person previews a test named with a leading dash, space and Unicode in English or German
    Then the actual native Repo gate reports the exact file and runner in the task's retained output
    And the daemon records the preview as a successful process

  @id-an-agent-test-is-visible-read-only-after-dashboard-reattachment
  @level-long
  @mode-conformance
  Scenario: An agent test is visible read only after dashboard reattachment
    Given a native MCP client and a dashboard attached to the same checkout
    When the client previews a test file through the repository gate
    Then Tasks shows the agent's observed result without adding a controllable dashboard session
    And the keyboard continues to work during a short connection loss
    And reattaching shows the same observation

  @id-the-selected-fleet-worker-is-prefilled-and-receives-the-exact-test-path
  @level-long
  @mode-conformance
  Scenario: The selected fleet worker is prefilled and receives the exact test path
    Given two workers are visible in Fleet and the worktree declares a worker test command
    When the developer selects one worker and opens the worker test form
    Then the selected origin is prefilled and the localized test file field is focused
    When the developer enters a file with an option-shaped path and starts the test
    Then the exact path arrives as one positional argument and the selected worker remains the target
    When the developer stops that running test from Tasks
    Then the same session and start time yield the cancellation receipt

  @id-concurrent-tests-on-different-workers-are-distinguishable-in-tasks
  @level-long
  @mode-conformance
  Scenario: Concurrent tests on different workers are distinguishable in Tasks
    Given the same file was launched through Fleet on two workers
    When a person returns to Tasks
    Then each running test shows the exact requested worker and file in either language
    When the person filters by the requested worker and presses Stop
    Then the other task remains running even if the file name includes the selected worker
    And reattaching shows the selected task's unchanged start time and terminal receipt

  @id-require-a-fleet-worker-and-cancel-the-exact-supervised-file-test
  @level-long
  @mode-conformance
  Scenario: Require a fleet worker and cancel the exact supervised file test
    Given the authored file test launcher and a fleet observation for a ready worker
    When a person launches its fleet-only mode from the keyboard
    Then the process receives the exact file and the remote-only option
    And the person can inspect the reported origin while the launched task continues
    And a temporary loss of the fleet store leaves the selected saved observation visible and the task running
    When the person returns to the task overview and stops the running task
    Then the daemon retains the exact worker-tagged stop receipt and the same task's exit

  @id-one-hundred-and-twenty-eight-sessions-run-side-by-side-and-the-next-one-is-handled
  @level-exhaustive
  @mode-conformance
  Scenario: One hundred and twenty-eight sessions run side by side and the next one is handled
    Given an idle command started with distinct environments
    When one hundred and twenty-eight of them run detached
    Then the daemon lists 128 running tasks and still answers within two seconds
    When a hundred and twenty-ninth is started
    Then it is refused with a message naming the limit or the oldest finished session is retired, and the daemon keeps answering
    When the daemon is stopped
    Then no idle process of the workspace remains

  @id-searching-fifty-thousand-commands-answers-within-the-latency-budget
  @level-exhaustive
  @mode-conformance
  Scenario: Searching fifty thousand commands answers within the latency budget
    Given a workspace with fifty thousand declared tools
    When the registry is checked and searched by a word and by a rare prefix
    Then the check reports zero problems and every search answers within its budget with the right hits

  @id-a-ten-megabyte-output-burst-reaches-an-attached-client-without-a-disconnect
  @level-exhaustive
  @mode-conformance
  Scenario: A ten megabyte output burst reaches an attached client without a disconnect
    Given a command that prints ten megabytes
    When a developer runs it attached while another client lists the tasks
    Then the attached client receives at least ten megabytes ending with the done line and exits 0
    And the other client is answered during the burst
    And the log of the finished task ends with the done line

  @id-sixteen-views-attach-to-one-workspace-and-see-the-same-output
  @level-exhaustive
  @mode-conformance
  Scenario: Sixteen views attach to one workspace and see the same output
    Given a running ticker
    When sixteen views attach to the workspace
    Then every view shows the ticker output and a seventeenth view is refused or tells why

  @id-typing-in-the-launcher-over-fifty-thousand-commands-repaints-within-the-latency-budget
  @level-exhaustive
  @mode-conformance
  Scenario: Typing in the launcher over fifty thousand commands repaints within the latency budget
    Given the dashboard on a workspace with fifty thousand declared tools
    When the developer opens the launcher and types a word key by key
    Then every key shows its new match count within the budget

  @id-a-view-stays-connected-while-a-task-prints-ten-megabytes
  @level-exhaustive
  @mode-conformance
  Scenario: A view stays connected while a task prints ten megabytes
    Given the dashboard showing a task that prints ten megabytes
    When the burst runs to its end
    Then the view reports connected throughout and shows the done line

  @id-launcher-command-previews-stay-responsive-with-a-retained-build-graph
  @level-exhaustive
  @mode-conformance
  Scenario: Launcher command previews stay responsive with a retained build graph
    Given a retained graph and several hundred declared finite build targets
    When the developer scrolls their previews and opens the last target's form
    Then both show the exact selected command within the keyboard latency budget

  @id-navigation-and-launch-stay-responsive-beside-a-large-retained-fleet
  @level-exhaustive
  @mode-conformance
  Scenario: Navigation and launch stay responsive beside a large retained fleet
    Given a retained observation of several hundred workers with metric history while the source is unavailable
    And 128 retained terminal task records in the same workspace
    When the developer opens the dashboard and then switches to Fleet
    Then the first frame, recovered task list and first useful Fleet frame are observed separately
    When the developer scrolls the retained tasks before opening Fleet and scrolls the fleet before opening the launcher
    Then the visible pages and cockpit controls update within the keyboard latency budget
    And the fleet retains its stale notice and the original worker order
    When the developer starts and stops the adjacent recorded task
    Then the daemon settles the stop for that same task and start time
    And filtering Tasks by that session shows its localized terminal status and exit code

  @id-cold-preference-journals-keep-the-first-frame-cancellable
  @level-exhaustive
  @mode-conformance
  Scenario: Cold preference journals keep the first frame cancellable
    Given the shared and personal preference histories of a cold dashboard
    When the personal journal is temporarily locked by its publisher
    Then both language choices show startup progress and can cancel before connecting
    When the publisher releases the journal
    Then the first task frame uses the committed language

  @id-a-warm-launcher-stays-responsive-after-a-large-inventory-and-can-start-and-stop-a-task
  @level-exhaustive
  @mode-conformance
  Scenario: A warm launcher stays responsive after a large inventory and can start and stop a task
    Given a workspace with fifty thousand tools and nested folders to discover
    When the developer opens the populated launcher three times
    Then the median warm opening answers within the host-scaled budget
    When the developer filters for a tool and starts it
    Then its terminal echoes typed input
    And the developer can cancel discovery and stop the running task

  @id-a-finite-real-command-runs-to-completion-with-exit-code-0
  @level-exhaustive
  @mode-conformance
  Scenario: A finite real command runs to completion with exit code 0
    Given the real workspace with an isolated named dashboard daemon
    When a developer runs the dashboard's own execution test target through the command line
    Then the output shows the tests passing and the verb exits 0

  @id-a-real-development-server-starts-detached-answers-and-stops
  @level-exhaustive
  @mode-conformance
  Scenario: A real development server starts detached, answers and stops
    Given the real workspace with an isolated named dashboard daemon and a free course port
    When a developer runs the architecture course development server detached and waits for readiness
    Then the printed address answers HTTP 200
    When the developer stops the task
    Then the task is exited and the port refuses connections

  @id-a-real-native-build-completes-with-a-retained-task-log
  @level-exhaustive
  @mode-conformance
  Scenario: A real native build completes with a retained task log
    Given the real workspace with an isolated named dashboard daemon
    When a developer builds the native UI package through the dashboard with the build cache bypassed
    Then the build completes and its task exits 0
    And the retained task log records the successful build

  @id-interactive-output-batches-keep-controls-and-bytes-in-wire-order
  @level-quick
  @mode-conformance
  Scenario: Interactive output batches keep controls and bytes in wire order
    Given the interactive receive policy of the daemon schema and the noisy output batches of the journeys fixture
    When each batch of frames is split by the policy
    Then the batch lengths equal the committed lengths

  @id-the-portable-human-workflows-satisfy-their-schema
  @level-quick
  @mode-conformance
  Scenario: The portable human workflows satisfy their schema
    Given the journeys fixture and its schema
    When the fixture is validated and its workflows are read
    Then every workflow is schema valid and names the same labels in English and German

  @id-the-launcher-graph-workload-has-the-same-final-command-as-sqlite
  @level-quick
  @mode-conformance
  Scenario: The launcher graph workload has the same final command as SQLite
    Given the launcher graph preview vector
    When SQLite counts the projects and names the last build command
    Then the command and the project count equal the vector

  @id-the-large-fleet-keyboard-workload-has-the-same-first-and-last-origin-as-sqlite
  @level-quick
  @mode-conformance
  Scenario: The large fleet keyboard workload has the same first and last origin as SQLite
    Given the fleet navigation vector
    When SQLite orders the origins and pages through them
    Then the first and last origin and every page equal the vector

  @id-node-independently-preserves-the-exact-named-worker-and-option-shaped-test-file
  @level-quick
  @mode-conformance
  Scenario: Node independently preserves the exact named worker and option-shaped test file
    Given the worker test vector and the authored worker tool
    When Node parses the arguments and SQLite records the invocations
    Then the worker and the literal test file survive the repository door and the remote operation

  @id-cold-preference-journal-bounds-agree-with-an-independent-sqlite-event-projection
  @level-quick
  @mode-conformance
  Scenario: Cold preference journal bounds agree with an independent SQLite event projection
    Given the cold preference vector
    When SQLite projects the journal of each language
    Then its byte size and its last language equal the committed journal

  @id-maximum-editor-performance-data-has-exact-utf8-bytes-and-an-independent-sqlite-plan
  @level-quick
  @mode-conformance
  Scenario: Maximum editor performance data has exact UTF8 bytes and an independent SQLite plan
    Given the native editor performance vector
    When SQLite plans the maximum document
    Then its byte counts equal the vector

  @id-host-time-scale-follows-the-shared-vectors-a-typescript-model-and-an-independent-sqlite-computation
  @level-quick
  @mode-conformance
  Scenario: Host time scale follows the shared vectors, a TypeScript model and an independent SQLite computation
    Given the host scale vectors
    When a TypeScript model and SQLite compute each scale
    Then both equal the committed scale

  @id-the-portable-dashboard-hot-path-is-schema-valid
  @level-quick
  @mode-conformance
  Scenario: The portable dashboard hot path is schema valid
    Given the search and launch load vectors with their schemas
    When the vectors are validated
    Then both are schema valid

  @id-noisy-task-output-keeps-keyboard-navigation-and-stop-responsive
  @level-long
  @mode-conformance
  Scenario: Noisy task output keeps keyboard navigation and Stop responsive
    Given a task that prints noisy output in an isolated workspace
    When the developer navigates the tasks and presses the Stop shortcut during the noise
    Then navigation and the exact cancellation answer within their budgets in both languages

  @id-fleet-detail-tracks-readiness-failures-and-live-stage-outcomes
  @level-long
  @mode-conformance
  Scenario: Fleet detail tracks readiness failures and live stage outcomes
    Given an isolated store publishing readiness failures and stage outcomes
    When the developer opens the fleet detail
    Then the detail shows the failures and the live stage outcomes

  @id-the-fixture-resize-task-reports-a-plain-pseudo-terminal-resize
  @level-long
  @mode-conformance
  Scenario: The fixture resize task reports a plain pseudo terminal resize
    Given the fixture resize task
    When its pseudo terminal is resized
    Then the task reports the plain resize

  @id-guided-files-create-rename-confirm-retained-removal-and-cancel-folder-commands
  @level-long
  @mode-conformance
  Scenario: Guided files create rename confirm retained removal and cancel folder commands
    Given the native files browser in an isolated workspace
    When the developer creates, renames, removes and cancels folder commands
    Then each command asks its confirmation and the retained files follow

  @id-non-empty-directory-commands-browse-authenticated-retained-descendants-read-only
  @level-long
  @mode-conformance
  Scenario: Non-empty directory commands browse authenticated retained descendants read only
    Given a non-empty retained directory
    When the developer browses its commands
    Then the descendants are listed read only and authenticated

  @id-the-host-time-scale-follows-the-shared-vectors
  @level-quick
  @mode-conformance
  Scenario: The host time scale follows the shared vectors
    Given the host scale vectors
    When the native model computes the scale of each report
    Then each scale equals the vector
