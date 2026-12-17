@capability-repo.blockers.dedupe
@oracle-jsonschema-repo-blockers
@comparison-ordered-json-v1
Feature: Reporting the same blocker twice confirms it instead of duplicating it
  A blocker is identified by its fingerprint, the sha256 of its category, its normalized area and
  its normalized summary, where normalization lowercases, keeps alphanumeric tokens of three
  characters or more, drops stop words, sorts and deduplicates. A report whose fingerprint matches
  an unresolved blocker appends a `blocker.confirm` to that blocker instead of a second report, so
  reporting is idempotent across the fleet. A report that only reads similarly (token Jaccard of at
  least one half) creates a new blocker and names the similar ones. A resolved blocker no longer
  absorbs reports. The independent Python model in `🔮️oracles/🐍️.py` restates the fingerprint with
  `hashlib` and the fold without the Rust sources.

  @id-fingerprints-are-normalized-sha256
  @level-fundamental
  @mode-differential
  Scenario: The fingerprint and the token similarity of the vectors agree
    Given the scenarios shared://📥️scenarios.json
    When the implementation normalizes and fingerprints every vector and compares every summary pair
    Then the tokens, the fingerprints and the Jaccard indices equal the oracle

  @id-report-confirms-or-creates
  @level-fundamental
  @mode-differential
  Scenario: A matching report confirms, a similar report creates, a resolved blocker is not matched
    Given the dedupe script of shared://📥️scenarios.json applied by three origins
    When every step runs through the implementation
    Then every outcome, similar list, refusal and listing equals the oracle
