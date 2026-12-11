@capability-staffage-schema
@oracle-ajv-staffage-schema
@comparison-ordered-json-v1
Feature: The schema twin names the closed vocabularies of the contract
  The TypeScript twin of `🧬️schema/🔣️.json` exports the catalog categories in contract order, the languages with English first and German second and without a default, and the version of the contract.

  THE REFERENCE is ajv reading the JSON Schema: the category enum, the required members of Text and the version constant of the asset document must equal the constants of the twin.

  @id-categories-order
  @level-quick
  @mode-differential
  Scenario: The catalog categories are named in contract order
    Given the categories of the twin
    When ajv reads the CategoryId enum of the schema
    Then both name humans, animals, vegetation, furniture, appliances, objects, vehicles, machinery, components and houses in that order

  @id-languages-order
  @level-quick
  @mode-differential
  Scenario: English first and German second without a default
    Given the languages of the twin
    When ajv reads the required members of Text
    Then both are en and de in that order

  @id-contract-version
  @level-quick
  @mode-differential
  Scenario: The contract is versioned
    Given the schema version of the twin
    When ajv reads the version constant of the asset document
    Then both are semio.staffage/v2
