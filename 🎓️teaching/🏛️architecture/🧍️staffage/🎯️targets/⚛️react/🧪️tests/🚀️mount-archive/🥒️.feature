Feature: The archive starts without assuming a language
  Scenario: No language is known
    Given an empty store and a browser that names no language
    When the archive is mounted on a root element
    Then a main landmark appears
    And it carries one heading in English and one in German, each marked with its language
