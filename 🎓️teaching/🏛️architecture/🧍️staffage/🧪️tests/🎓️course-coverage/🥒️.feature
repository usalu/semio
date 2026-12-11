@capability-staffage-cast
@oracle-ajv-staffage-cast
@comparison-ordered-json-v1
Feature: Every course cast resolves to authored catalog content
  The course cast manifest names every staffage figure of the course videos. Every cast resolves to one catalog asset, one authored scale, one pose or clip, a thermal scenario and the analytics it needs, and every cast is used by a course series.

  THE REFERENCE is ajv on the cast schema, plus the language-agnostic vectors of `🧫️fixtures/🎓️course-coverage/🔣️.json` that the Python gate shares: ajv judges the valid vectors, the syntax-level invalid vectors and the course manifest, and states the unresolved assets and the orphans with its own plain reading of the catalog and the course sources.

  @id-valid-vectors
  @level-quick
  @mode-differential
  Scenario: The valid vectors raise no issue and conform to the schema
    Given the valid synthetic manifest and its catalog
    When the coverage rules and ajv judge it
    Then no issue is raised and the schema accepts it

  @id-invalid-vectors
  @level-quick
  @mode-differential
  Scenario: Every invalid vector raises its code
    Given each invalid vector with its patch of the cast, the asset and the catalog row
    When the coverage rules judge the manifest
    Then the declared code is among the issues

  @id-schema-syntax
  @level-quick
  @mode-differential
  Scenario: Invalid cast syntax is rejected by the rules and by ajv
    Given the invalid vectors whose code is a syntax fault of the cast
    When the coverage rules and ajv judge them
    Then both reject every one

  @id-declared-diagnostics
  @level-quick
  @mode-differential
  Scenario: Every declared diagnostic is exercised
    Given the codes of the invalid vectors, of the invalid sources and the two manifest codes
    When they are united and compared with the declared codes and the invalid manifest versions are judged
    Then they are the same codes and every invalid version raises manifest-version

  @id-source-scan
  @level-quick
  @mode-differential
  Scenario: Source names, prefixes, unknown names and orphans are resolved
    Given the valid, the prefix and the invalid source vectors
    When the sources are scanned
    Then the references, prefixes, orphans and broken names equal the vectors

  @id-course-casts
  @level-quick
  @mode-differential
  Scenario: Every course cast resolves to its authored catalog scale and analytical scenario
    Given the course cast manifest and the catalog
    When ajv and the coverage rules judge it
    Then the schema accepts it, no issue is raised and every asset resolves exactly once

  @id-series-scan
  @level-quick
  @mode-differential
  Scenario: Every course series uses every cast and names no unknown cast
    Given the sources of every course series
    When they are scanned for cast names
    Then no unknown name and no unreferenced cast remains
