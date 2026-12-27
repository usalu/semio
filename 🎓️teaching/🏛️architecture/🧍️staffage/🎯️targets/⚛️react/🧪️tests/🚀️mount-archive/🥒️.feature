Feature: The archive starts without assuming a language
  Scenario: No language is known
    Given an empty store and a browser that names no language
    When the archive is mounted on a root element
    Then a main landmark appears
    And it carries one heading in English and one in German, each marked with its language
    And the catalog begins loading after a language is selected

  Scenario: The archive opens a direct asset link
    Given the browser names an archive language
    When the archive starts on an asset address
    Then it warms that asset without waiting for pointer or keyboard intent

  Scenario: Playground code warms before its pane opens
    Given the archive overview
    When the playground module is warmed on intent
    Then its pane remains unopened
    And navigating directly to the plan opens the playable workspace
