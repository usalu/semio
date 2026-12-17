@capability-norm-insert-bindings
@no-oracle-norm-editor-binding-laws
@comparison-ordered-json-v1
Feature: Schema-owned native insert payload bindings
  Native insert rules bind the members their payload schema declares (camelCase wire names), and an empty collection starts from the row derived from the item schema alone.

  @id-every-cohort-binds-schema-declared-payload-members
  @level-quick
  @mode-conformance
  Scenario: Every cohort binds insertion payload members declared by its native leaf schema
    Given the committed census of 239 insert rules across fifteen norm cohorts
    When each literal index, item and selector binding is compared with its native payload schema
    Then every emitted member exists and every required payload member is supplied
    And an independent strict Ajv membership oracle agrees

  @id-rust-field-names-do-not-substitute-camel-case-wire-names
  @level-quick
  @mode-conformance
  Scenario: Rust field names do not substitute for camelCase wire names
    Given the EN1998 tie beam and seismic slope insertion payloads
    Then their item bindings are tieBeam and seismicSlope
    And unknown snake_case payload members are refused by the schema oracle

  @id-empty-collection-starts-from-the-schema-derived-default-row
  @level-quick
  @mode-conformance
  Scenario: An insert into an empty collection starts from the schema-derived default row
    Given a norm document whose collection has no row to copy
    When the default row is derived from the item schema of the collection's insert mutation
    Then the derived row is accepted by each strict item schema
    And a row without required members is refused by the same schema
