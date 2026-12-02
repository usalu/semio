Feature: Content catalogs
  The technique, rules and lesson catalogs are handcrafted data in two languages. Their schemas are the contract, and two independent validators agree on every document.

  Scenario Outline: A catalog is valid against its schema
    Given the catalog "<catalog>" and its schema "<schema>"
    When it is validated by ajv in TypeScript and by jsonschema in Python
    Then both validators accept it
    And both report the same number of entries

    Examples:
      | catalog                          | schema                       |
      | catalog/techniques               | schema/technique             |
      | catalog/rules/indoor             | schema/rules                 |
      | catalog/rules/beach              | schema/rules                 |
      | catalog/lessons                  | schema/lesson                |

  Scenario: Every text has both languages
    Given every text of every catalog
    Then English and German are both non-empty

  Scenario: Identifiers are unique
    Given the techniques, the rules of each discipline, the lessons, their steps and the glossary
    Then no identifier repeats within its collection

  Scenario: Techniques map to existing staffage clips
    Given the clip list of the staffage players
    Then every technique names a clip of that list
    And every literature value names a known source

  Scenario: Lesson steps point at a real simulator state
    Given the roles, rotations and phases of the rotation schema
    Then every step and responsibility state names an existing system, rotation, phase and role
    And every role lesson narrates rotations 1 to 6 in order
