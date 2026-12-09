@capability-os-list-delta-stable-identity
@oracle-os-list-delta-jsonpatch
@comparison-ordered-json-v1
Feature: Stable identities in positional diff replay
  A positional list delta replaces whole rows by identity and patches nested lists by base and after coordinates.
  The central applier is atomic: a refusal leaves the base rows untouched, and the inverse of an accepted
  diff restores the exact base rows. The subject is the `semio-os-list-delta` crate; the reference is
  python-jsonpatch, the RFC 6902 implementation, which receives the same replacements as `test` and `replace`
  operations that pin the immutable identity, applies them atomically to a copy, and restores the base with the
  patch `make_patch` derives from the result back to the base. Nested removals are given in base coordinates and
  insertions in after coordinates, so the reference applies removals from the highest index down and then
  insertions from the lowest index up.

  @id-whole-row-replay-preserves-identities
  @level-fundamental
  @mode-differential
  Scenario: Applying whole-row patches preserves event identities atomically
    Given the base rows and ordered patches of every stable-identity vector shared://🪪️stable-identity/🔣️.json
    When the central applier materializes the positional diff
    Then acceptance and the resulting rows equal the language-neutral vector
    And every accepted diff inverse restores the exact base rows
    And a refusal leaves the base rows unchanged

  @id-nested-patches-compose-and-invert
  @level-fundamental
  @mode-differential
  Scenario: Inverse replay composes repeated nested row patches
    Given two nested rows in one identified parent row of every vector shared://🪆️nested-inverse/🔣️.json
    When the ordered nested patches of the vector are applied to that parent
    Then the forward projection equals the reference and the vector
    And the inverse of the full diff restores the exact original nested rows
    And composing the patches gives the same forward and inverse projections
