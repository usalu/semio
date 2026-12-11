@capability-staffage-revision
@oracle-noble-hashes-staffage-revision
@comparison-ordered-json-v1
Feature: The content revision runs in a browser and agrees with every SHA-256
  The cast exporter, the Python loader and the library browser name one revision for one file. The revision is the SHA-256 of the text with CRLF turned into LF, written `sha256:<hex>`, and the
  canonical JSON of a value has sorted keys, no whitespace and kept non-ASCII text. The owned implementation is dependency-free so that a browser computes the same text as Node.

  THE REFERENCE is @noble/hashes, an independent FIPS 180-4 implementation, and fast-json-stable-stringify for the canonical JSON; the vectors live in `🧫️fixtures/🏷️revision/🔣️.json`.

  @id-published-vectors
  @level-quick
  @mode-differential
  Scenario: The digest matches the published vectors
    Given the published SHA-256 vectors
    When the owned digest of each text is computed
    Then it equals the published hex digest

  @id-block-borders
  @level-quick
  @mode-differential
  Scenario: The digest matches the reference for every length around the block and padding borders
    Given byte strings of 0, 1, 54, 55, 56, 57, 63, 64, 65, 119, 120, 127, 128, 129, 1000 and 65537 bytes
    When the owned digest and the reference digest are computed
    Then they are equal for every length

  @id-catalog-file
  @level-quick
  @mode-differential
  Scenario: The digest agrees on a whole catalog file
    Given the bytes of the environment presets of the catalog
    When the owned digest and the reference digest are computed
    Then they are equal

  @id-line-endings
  @level-quick
  @mode-differential
  Scenario: The revision is the same for LF and CRLF checkouts
    Given texts with LF and the same texts with CRLF
    When their revisions are computed
    Then both give the sha256 of the LF text

  @id-canonical-json
  @level-quick
  @mode-differential
  Scenario: Canonical JSON has sorted keys and keeps non-ASCII text
    Given the canonical vectors
    When each value is written canonically
    Then the text is the one stated by the vector
