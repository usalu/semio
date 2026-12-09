@capability-dashboard-replay
@no-oracle-repo-dashboard-replay
@comparison-ordered-json-v1
Feature: A view that attaches sees what the task printed
  The daemon keeps the recent output of every session in memory and a longer tail in rotating log files
  under the dashboard cache. A view that attaches is sent each session's output from a line it can start
  at, preceded by the terminal modes the earlier output had established, then continues live. A view that
  falls behind is never disconnected: it is sent what it can still read, or a fresh replay.
  The decision `repo-dashboard-replay` states why no library is compared: the expected bytes are committed
  vectors written from the xterm control sequence reference, and the subject throws when its replay differs.

  @id-a-replay-starts-at-a-line-and-ends-at-the-present
  @level-fundamental
  @mode-conformance
  Scenario: A replay starts at a line and ends at the present
    Given the replay vectors shared://📼️replay/🔣️.json
    When a session that printed more than the memory ring holds is replayed
    Then the replay begins at a line, carries no preamble and its bytes are the tail of what the task printed up to the present

  @id-a-replay-restores-the-terminal-modes
  @level-fundamental
  @mode-conformance
  Scenario: A replay restores the terminal modes
    Given the replay vectors shared://📼️replay/🔣️.json
    When a task that set a title, hid the cursor and enabled bracketed paste, mouse tracking and colours, and later a scroll region, is replayed long after
    Then the replay begins with the sequences that re-establish those modes and the modes after the replay equal the modes after the whole output

  @id-a-replay-restores-the-input-modes-the-child-is-in
  @level-fundamental
  @mode-conformance
  Scenario: A replay restores the input modes the child is in
    Given the replay vectors shared://📼️replay/🔣️.json
    When a task that enabled cursor keys, bracketed paste, mouse tracking, focus events and the application keypad is replayed before and after it switched some of them off
    Then the replay re-establishes exactly the modes that are still on

  @id-a-full-screen-program-is-rebuilt-from-its-first-frame
  @level-fundamental
  @mode-conformance
  Scenario: A full-screen program is rebuilt from its first frame
    Given the replay vectors shared://📼️replay/🔣️.json
    When a program that took the alternate screen and kept redrawing it is replayed
    Then the replay starts where the program took the screen and the modes before that are the defaults

  @id-a-replay-never-starts-inside-a-line-whatever-was-printed
  @level-quick
  @mode-property
  Scenario: A replay never starts inside a line, however much was printed
    Given the replay vectors shared://📼️replay/🔣️.json
    When sessions that printed different amounts are replayed
    Then every replay begins at a line and equals the tail of the output from there

  @id-output-beyond-the-ring-is-served-from-the-log-files
  @level-quick
  @mode-conformance
  Scenario: Output beyond the memory ring is served from the log files
    Given the replay vectors shared://📼️replay/🔣️.json
    When a session whose output is larger than the memory ring ended and its daemon was restarted
    Then the files still hold the first and the last bytes and the restored log replays its recent tail

  @id-the-oldest-log-segments-are-retired
  @level-long
  @mode-conformance
  Scenario: The oldest log segments are retired
    Given the replay vectors shared://📼️replay/🔣️.json
    When a session prints more than the log keeps
    Then the current file and the one before it are kept, reads of retired output are lost and a replay starts no earlier than what is kept

  @id-a-second-run-starts-from-clean-terminal-modes
  @level-fundamental
  @mode-conformance
  Scenario: A second run continues the log from clean terminal modes
    Given the replay vectors shared://📼️replay/🔣️.json
    When a session that left the alternate screen on is run again, in the same daemon and after a restart
    Then the log continues with the sequences that restore the terminal and a new line and reads as both runs in order

  @id-log-files-of-forgotten-sessions-are-swept
  @level-quick
  @mode-conformance
  Scenario: Log files of forgotten sessions are swept
    Given the replay vectors shared://📼️replay/🔣️.json
    When the logs of a kept and of a dropped session are swept
    Then only the files of the kept session remain

  @id-a-task-replays-its-output-after-it-exited-and-after-a-restart
  @level-long
  @mode-conformance
  Scenario: A task replays its output after it exited and after a restart
    Given the replay vectors shared://📼️replay/🔣️.json and the child program shared://🌀️control-plane/child.mjs
    When a task exits with a code, a second view attaches, the log is read without a daemon and the daemon is restarted
    Then the second view and the restarted daemon replay the output in order and the offline log holds it

  @id-a-restart-runs-the-task-again-into-the-same-log
  @level-long
  @mode-conformance
  Scenario: A restart runs the task again into the same log
    Given the replay vectors shared://📼️replay/🔣️.json and the child program shared://🌀️control-plane/child.mjs
    When the developer restarts an ended task
    Then both runs are in one log under a new process

  @id-a-child-title-and-a-full-screen-program-reach-every-view
  @level-long
  @mode-conformance
  Scenario: A child title and a full-screen program reach every view
    Given the replay vectors shared://📼️replay/🔣️.json and the child program shared://🌀️control-plane/child.mjs
    When a task sets its title and another takes the alternate screen and a view attaches late
    Then the late view has the title and the screen rebuilt from the moment it was taken

  @id-a-view-that-does-not-read-is-never-disconnected
  @level-long
  @mode-conformance
  Scenario: A view that does not read is never disconnected
    Given the replay vectors shared://📼️replay/🔣️.json and the burst program shared://📼️replay/burst.mjs
    When a task prints megabytes beside a view that does not read at all
    Then a second view received everything and the stalled view stays connected and receives the output it can read when it reads again

  @id-many-retained-sessions-are-listed-to-a-fresh-view-in-pages
  @level-long
  @mode-conformance
  Scenario: Many retained sessions are listed to a fresh view in pages
    Given the replay vectors shared://📼️replay/🔣️.json and the burst program shared://📼️replay/burst.mjs
    When more than a hundred retained sessions are listed to a fresh view beside a stalled one
    Then every retained session arrives in pages in the order they started, a replay for the one the view named and a final replay-complete message
