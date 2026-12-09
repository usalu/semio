@capability-value-clone-source-custody
@oracle-clone-source-custody-sqlite
@comparison-ordered-json-v1
Feature: Exact original authority handback
  A clone source keeps its original authority and every alias until a funded close, quotes one whole handback demand,
  and refuses a closing source. The committed corpus shared://🔐️custody/🔣️.json is valid under the schema
  🔗️source/🧬️schema/🔣️.json. SQLite and Ajv, both third-party engines, independently decide the quote and the
  corpus validity. The physical custody laws of the Rust crate run in its unit tier `🧪️tests/🔬️unit/🔐️custody`.

  @id-take-demand
  @level-fundamental
  @mode-differential
  Scenario: Authority handback selects one whole lease or owner demand and refuses closing custody
    Given the committed take queries shared://🔐️custody/🔣️.json
    When the handback quote is selected for each source state
    Then the whole lease demand, else the whole owner demand, is quoted and a closing or ownerless source quotes nothing

  @id-currency-validation
  @level-fundamental
  @mode-differential
  Scenario: Zero metadata copy admits an exact unsigned budget and rejects unrepresentable negative authority
    Given the committed corpus shared://🔐️custody/🔣️.json and its closed schema
    When the corpus with one metadata copy byte, with a negative copy budget and with a foreign member is validated
    Then only the committed corpus is valid and an integer budget admits exactly the unsigned minimum and above

  @id-close-query-callers
  @level-fundamental
  @mode-conformance
  Scenario: True source and borrow authority callers select one canonical combined close quote
    Given the committed caller table shared://🔐️custody/🔣️.json
    When the defining and facade sources and every listed caller are read
    Then one close quote method is defined once, no caller asks for the plural quote and every listed caller keeps its committed number of quote calls
