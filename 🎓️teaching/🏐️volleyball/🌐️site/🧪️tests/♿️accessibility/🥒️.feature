Feature: Every page is usable with a keyboard and a screen reader
  WCAG 2.2 AA: a skip link, landmarks, one heading level one, a name on every control, labelled groups and fields, live regions for the score and the stage caption, keyboard operation of the views and of undo, and a document that never claims a language the reader did not confirm.

  Scenario: The first visit asks for the language in every language
    Given a browser that prefers German and English and no stored choice
    When the site opens
    Then it asks in English and German at once and suggests German without choosing it
    And the gate has one heading with the product name in both languages
    And the document carries no language
    When the reader chooses German
    Then the document is German and the navigation appears

  Scenario Outline: A page is operable and named in both languages
    Given the reader chose <language>
    When the page <page> is open
    Then it has one level one heading, a main landmark, a labelled navigation and a skip link
    And every button, link and field has a name and every group has a label
    And language and theme each have a single control on the settings page
    And ids are unique and each radio group has exactly one tab stop

    Examples:
      | language | page        |
      | English  | #/          |
      | English  | #/simulator |
      | German   | #/rules     |
      | German   | #/settings  |

  Scenario: The simulator is announced and keyboard operable
    Given a session with two decisions
    Then the score and the caption are polite live regions
    And the seven camera views are one radio group that the arrow keys and the digits 1 to 7 move
    And Control+Z undoes the last decision
    And the 2D board is an image with a title, a description and a text list of every player

  Scenario: axe-core finds no violation
    Given axe-core is installed
    When it runs on every page
    Then it reports no violation

  Scenario: A deep link survives the initial language choice
    Given a first visit to a beach rules link
    When the reader chooses a language
    Then the beach rules page opens and focus moves to its main landmark

  Scenario: A landscape phone retains navigation
    Given the simulator is open on a landscape phone
    Then a keyboard and touch accessible link leads home

  Scenario Outline: A technique remains on its own demo
    Given the reader opens the <technique> technique
    Then its named demo and replay controls are available
    And no action sends the reader to a generic simulator rally

    Examples:
      | technique       |
      | Underhand Serve |
      | Float Serve     |
