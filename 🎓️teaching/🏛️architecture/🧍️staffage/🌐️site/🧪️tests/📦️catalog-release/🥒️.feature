@capability-staffage-catalog-release
@oracle-ajv-staffage-catalog-release
@comparison-ordered-json-v1
Feature: A Staffage release only ships valid catalog assets
  The plugin that loads every authored asset module judges the document against the schema `semio.staffage/v2`: a release build rejects an invalid document naming the authored file and the finding, a build outside a release carries the finding in the module so the archive can explain why the asset is unavailable, and a valid document ships with its versioned revision and no finding.

  THE REFERENCE is ajv: a conforming draft-07 validator that shares no code with the plugin judges the same document against the same schema, and the verdict of the plugin must be the verdict of ajv.

  @id-invalid-release
  @level-quick
  @mode-differential
  Scenario: An invalid authored asset reaches a release build
    Given a catalog document with a zero physical dimension
    When its asset module is loaded for a release
    Then the build rejects it and names the authored file and validation finding

  @id-invalid-development
  @level-quick
  @mode-differential
  Scenario: Authors inspect an invalid asset before a release
    Given the same catalog document
    When its asset module is loaded outside a release
    Then the module carries the finding so the archive can explain why the asset is unavailable

  @id-valid-release
  @level-quick
  @mode-differential
  Scenario: A valid authored asset reaches a release build
    Given a valid catalog document
    When its asset module is loaded for a release
    Then the build retains the versioned document without findings
