@capability-dashboard-sessions
@comparison-ordered-json-v1
@no-oracle-dashboard-sessions-vectors
Feature: The view stays usable while the daemon is away
  The view connects in the background, keeps what the developer started while it is not connected,
  restores what the daemon replays and tells the developer in their language what went wrong.

  No library schedules the reconnects of this dashboard or words its daemon errors in English and German, so the
  scenarios are conformance against the committed vectors of the sessions fixtures and the subject throws when
  it deviates from them. The scenarios of the view that need the whole terminal dashboard (starts before the
  connection, replays, shutdown) are proved by the white-box terminal unit tests of the terminal crate.

  @id-reconnect-backoff
  @level-fundamental
  @mode-conformance
  Scenario: Reconnecting backs off and starts over after a success
    Given a lost connection and the committed waits shared://📡️sessions/backoff.json
    When the view schedules one attempt after another
    Then each wait is at least the one before and none exceeds eight seconds
    And after a success the wait starts at half a second again

  @id-daemon-errors-in-language
  @level-fundamental
  @mode-conformance
  Scenario: Daemon errors reach the user in their language and never the terminal
    Given the preferences language en and language de and the committed notices shared://📡️sessions/errors.json
    When the daemon answers with an error code
    Then the notice names the error in that language
