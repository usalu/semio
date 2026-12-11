@capability-staffage-schema
@oracle-ajv-staffage-schema
@comparison-ordered-json-v1
Feature: The JSON Schema is the normative contract
  `🧬️schema/🔣️.json` (draft-07, `$id` semio.staffage/v2) defines one `$defs` entry per type of the TypeScript twin, with the same name, the same enums and
  `additionalProperties: false`. A category document is `{ $schema, version, category, assets }`; the manifest is `{ $schema, version, categories,
  collections, entries }`; every Text requires `en` and `de`; a Shape is exactly one of the seven geometries (five planar ones, the member and the loft) plus the common fields; the sections of a loft are one definition for shapes and volumes.

  THE REFERENCE is ajv, an independent JSON Schema validator: the reference walker must pass, every broken variant of the fixture must fail, every asset of the catalog and every
  asset fixture must pass, and the enums of the schema must equal the constants of the TypeScript twin. The subject states what the contract claims, the oracle lets ajv decide.

  @id-schema-identity
  @level-quick
  @mode-differential
  Scenario: The schema is a draft-07 schema with the id of the twin
    Given the schema and the version constant of the TypeScript twin
    When ajv validates the schema against its meta schema
    Then it is valid, declares draft-07 and has the id of the twin

  @id-documents-conform
  @level-quick
  @mode-differential
  Scenario: The reference walker, an asset document, a manifest and the print profiles conform
    Given the sample figure, the asset document of the sample figure, the manifest of the validation fixture and the print profiles
    When ajv validates each against its definition and against the root of the schema
    Then every verdict is valid

  @id-broken-variants
  @level-quick
  @mode-differential
  Scenario: Broken variants are rejected
    Given the reference walker with a defect such as a missing German text or a capsule with ellipse fields, an extruded solid with and without its sweep axis, and lofts with one section, planar points or a solid hint
    When ajv validates each
    Then the defective variants are invalid and the sound ones are valid

  @id-catalog-conforms
  @level-quick
  @mode-differential
  Scenario: Every asset of the catalog and every asset fixture conforms
    Given every asset file of the catalog and every fixture that holds an asset
    When ajv validates each against the asset document or asset definition
    Then there is no failure and at least one hundred and fifty-two documents were checked

  @id-definitions-and-enums
  @level-quick
  @mode-differential
  Scenario: The definitions are closed and the enums equal the constants of the twin
    Given the definitions named by the fixture and the enum constants of the TypeScript module
    When the definitions and their enum lists are read through ajv
    Then every definition exists, every object with properties forbids additional properties and the enums are identical

  @id-shape-geometries
  @level-quick
  @mode-differential
  Scenario: A shape is built from exactly the eight geometries and a loft states its sections once
    Given the Shape definition and the loft branches of the volume, thermal and structural solids
    When the branches are read through ajv
    Then the kinds are capsule, ellipse, rect, poly, path, member, loft and body, each requires the common members and every loft shares the LoftSection definition
