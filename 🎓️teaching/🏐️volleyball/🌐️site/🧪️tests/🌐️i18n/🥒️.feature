Feature: The site speaks English and German and assumes neither
  Every string of the site's own chrome exists in both languages with the same placeholders. Catalog texts arrive as English and German pairs. Nothing is shown before the reader has confirmed a language, and English always comes first.

  Scenario: Every key exists in both languages
    Given the English and the German bundle
    When their keys are compared
    Then they are the same keys and no text is empty
    And every placeholder of the English text is in the German text and vice versa

  Scenario: The source only uses existing keys
    Given the source of every page
    When the keys it asks for are collected, including the families built from a value
    Then each of them exists in the bundles

  Scenario Outline: The browser's language is a suggestion, never a choice
    Given the browser prefers <browser> and the reader stored <stored>
    When the site resolves its language
    Then the language is <language> from <source>

    Examples:
      | browser | stored | language | source  |
      | de-CH   | none   | de       | browser |
      | fr      | none   | none     | none    |
      | de-CH   | en     | en       | stored  |

  Scenario: Lengths follow the unit and the language
    Given a net height of 2.43 metres
    When it is written in metres in English, in metres in German and in feet in English
    Then it reads 2.43 m, 2,43 m and 7.97 ft
