Feature: Every page and every simulator session has an address that can be shared
  The site is static. Its pages are hash routes; the state a link must reproduce is in the query of the simulator route: the discipline, the role, the start rotation, who serves, the view, the layout and the decisions taken so far.

  Scenario Outline: A page parses back to itself
    Given the address <hash>
    When the site reads it
    Then it shows the <page> page

    Examples:
      | hash                    | page       |
      | #/                      | home       |
      | #/simulator             | simulator  |
      | #/systems/beach         | systems    |
      | #/techniques/serve-jump | technique  |
      | #/rules/indoor          | rules      |
      | #/lessons/role-oh1      | lessons    |
      | #/glossary/side-out     | glossary   |
      | #/settings              | settings   |
      | #/nowhere               | home       |

  Scenario: A session survives a round trip through the address
    Given a session with discipline, role, rotation, serving, view, layout and five decisions
    When the address of the session is written and read again
    Then the same session comes back, decision by decision

  Scenario: A damaged address never breaks the page
    Given an address with an unknown role, an unknown view and unreadable decisions
    When the site reads it
    Then the unknown values fall back to their defaults and the readable decisions are kept
    And a beach role never starts an indoor session and an indoor role never starts a beach session

  Scenario: A malformed path does not break the site
    Given a path containing an invalid percent escape
    When the site reads it
    Then it shows a safe page without an error

  Scenario: A shared session retains its automatic layout
    Given a session using automatic layout
    When its link is opened with a different saved layout
    Then the session uses automatic layout

  Scenario: A share link is available without clipboard access
    Given clipboard access is unavailable or denied
    When the reader shares a session
    Then the complete session link is shown in a selectable field
    And the reader is told to copy it manually

  Scenario: An incoming session address replaces the current session
    Given a simulator session is open
    When the address changes to another complete session
    Then the simulator replays the incoming session
    And its address is not overwritten by the previous session

  Scenario: Rule links open only representable authored scenes
    Given indoor and beach rules with serving and receiving scenes
    When their simulator links are opened
    Then the discipline, role, rotation and serving side match the authored scene
    And rules depicting unsupported faults or events have no simulator link
    And lesson links retain their serving side
