@capability-dashboard-journal
@oracle-dashboard-python-json-sqlite-journal
@comparison-ordered-json-v1
Feature: Sessions outlive the daemon as events
  The daemon appends every session change to a journal and replays it at the next start. The journal is
  bounded and survives a torn last line. The reference is the Python standard library: `json` reads the
  journal line by line and an in-memory `sqlite3` database answers the projection, the retention order
  and the interruption of live sessions as SQL, independently of the Rust journal.

  @id-the-journal-projects-sessions-survives-a-torn-line-and-compacts
  @level-fundamental
  @mode-differential
  Scenario: The journal projects sessions, survives a torn line and compacts
    Given the journal vectors shared://📜️journal/🔣️.json
    When a journal of many changes of one session, a removed session and a torn last line is opened
    Then only the last state of the remaining session is restored
    And the journal is compacted to its projection

  @id-the-journal-retains-a-bounded-number-of-sessions
  @level-fundamental
  @mode-differential
  Scenario: The journal retains a bounded number of sessions
    Given the journal vectors shared://📜️journal/🔣️.json
    When more ended sessions than the journal retains are opened
    Then the retained number of sessions is restored
    And the sessions that ended first are the ones that left

  @id-sessions-alive-without-a-daemon-come-back-interrupted
  @level-fundamental
  @mode-differential
  Scenario: Sessions that were alive when no daemon ran come back interrupted
    Given the journal vectors shared://📜️journal/🔣️.json
    When a journal with running, stopping, waiting and ended sessions is read without a daemon and when a daemon starts from it
    Then every running, stopping or waiting session is interrupted, without process and exit code
    And the ended session stays as it ended
