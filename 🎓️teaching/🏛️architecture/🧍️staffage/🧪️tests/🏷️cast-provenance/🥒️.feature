@capability-staffage-cast
@oracle-ajv-staffage-cast
@comparison-ordered-json-v1
Feature: Every cast names its asset, revision, view, scale, state, clock and scenario
  A scene never guesses what a cast shows. The manifest names every dimension of the drawing, the exporter refuses any missing or unavailable combination, and each exported cast carries a
  provenance record that scenes can read. The vectors live in `🧫️fixtures/🏷️cast-provenance/🔣️.json` and are read by the TypeScript and the Python implementation alike.

  THE REFERENCES are ajv (draft-07 validation of the manifest and of the cast index), @noble/hashes (the standard SHA-256) and fast-json-stable-stringify (canonical JSON); the TypeScript subject answers with the dependency-free twin and the exporter.

  @id-missing-combinations
  @level-quick
  @mode-differential
  Scenario: Missing combinations are refused by two implementations
    Given casts without a scale, with a derived scale, without fps, without ease, without an environment, with flow layers but no time the air has developed, with flow layers outside the thermal view, and without a view direction
    When each is validated by ajv and by the dependency-free twin
    Then every one is refused and the twin names the missing dimension

  @id-asset-revision
  @level-quick
  @mode-differential
  Scenario: The asset revision is the hash of the catalog text
    Given the same catalog text with LF and with CRLF line endings
    When its revision is computed
    Then both give the same sha256 and one more byte gives another

  @id-canonical-presets
  @level-quick
  @mode-differential
  Scenario: Environment presets are hashed in canonical JSON
    Given a preset with integral floats, small and large numbers and non-ASCII text
    When it is written canonically
    Then keys are sorted, numbers print as ECMAScript prints them and TypeScript and Python agree byte for byte

  @id-exported-provenance
  @level-quick
  @mode-differential
  Scenario: An exported cast carries its provenance
    Given a clip, a still pose, a thermal clip and a transient radiator
    When the casts are exported
    Then each index names the asset revision, the view, the authored scale, the pose or clip, the clock and the scenario, and passes the index schema

  @id-unavailable-refused
  @level-quick
  @mode-differential
  Scenario: A cast the asset cannot draw is refused before anything is written
    Given a cast at a scale the asset marks unavailable, of an unknown asset, pose, clip or environment preset
    When the casts are exported
    Then the export fails with a message that names the cast and what is available

  @id-index-schema
  @level-quick
  @mode-differential
  Scenario: The cast index schema accepts the valid indexes and refuses each edited one
    Given the valid indexes of the vectors and an index edited by removing or replacing one member
    When ajv judges each against the index definition
    Then the valid ones are accepted and every edited one is refused

  @id-revision-bytes
  @level-quick
  @mode-differential
  Scenario: One byte of the catalog file changes its revision and line endings do not
    Given the text of a catalog file with LF, with CRLF and with one more byte
    When the revisions are computed
    Then LF and CRLF agree and the extra byte gives another revision
