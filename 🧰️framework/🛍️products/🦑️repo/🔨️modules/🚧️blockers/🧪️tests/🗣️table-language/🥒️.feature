@capability-repo.blockers.table-language
@oracle-jsonschema-repo-blockers
@comparison-ordered-json-v1
Feature: The blocker table speaks exactly one language
  The human table of ranked blockers names its columns in the language the command resolved (`--language`,
  `SEMIO_LANGUAGE`, the locale, the operating system list), never in several at once, and says that no blocker
  matches in that language only. A language the schema's `Table` has no text in is refused instead of replaced
  by another one, so there is no default language. The texts are declared once in `🧬️schema/🔣️.json`, and the
  model in `🔮️oracles/🐍️.py` renders the table independently.

  @id-table-has-one-header-in-one-language
  @level-fundamental
  @mode-differential
  Scenario: The header, the rows and the empty answer equal the oracle in every language, and an unknown language is refused
    Given the table script of shared://📥️scenarios.json over the ranking scenario
    When the implementation renders every query in every language
    Then every table has one header line in its language, the rows equal the oracle, and a language without text is refused
