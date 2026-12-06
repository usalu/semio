@capability-norm-handle-paths
@no-oracle-norm-repository-source-laws
@comparison-ordered-json-v1
Feature: Every handle writes a path that has an edit rule
  Every handle write path literal in a scene resolves to an edit rule of its artifact, directly, member-relative or as the entity container of one. The Python adapter `🐍️.py` reads the Rust sources as text.

  @id-handle-paths-have-edit-rules
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: Every handle write path of every scene is covered by an edit rule of the same artifact
    Given the committed norm artifacts
    When every handle write path literal of a scene is normalised
    Then each path is covered by an edit rule of the same artifact
