Feature: The match is event sourced and kept on the device
  Preferences and the decisions of the session are persisted locally. The state is the fold of the events; nothing is stored elsewhere.

  Scenario: Undo is the log without its last decision
    Given a session with three decisions
    When the reader undoes the last decision
    Then the state equals the state of a session that never took it

  Scenario: A decision outside a session changes nothing
    Given no session
    When a decision or an undo arrives
    Then the state stays as it was

  Scenario: Another version of the stored document is not migrated
    Given storage holds a document of a different version
    When the site starts
    Then it starts with the defaults and no language

  Scenario: Storage is blocked
    Given storage throws when written
    When the reader changes a preference
    Then the choice applies until the page closes and the site says it is not saved

  Scenario: Another tab changes a preference
    Given two tabs of the site
    When one of them writes a preference
    Then the other adopts it and tells its subscribers
