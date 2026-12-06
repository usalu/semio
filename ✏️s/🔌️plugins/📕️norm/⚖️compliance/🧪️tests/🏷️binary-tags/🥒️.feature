@capability-norm-binary-tags
@no-oracle-norm-repository-source-laws
@comparison-ordered-json-v1
Feature: Binary mutation tags are unique and agree with the protocol
  Every mutation leaf schema carries a `binaryTag` that selects the mutation kind on the binary wire. The mutations protocol file of the artifact is the only source of the wire tags; duplicate or disagreeing tags would make the codec decode wrong mutations. The Python adapter `🐍️.py` reads the schemas and protocol files as text and needs no build.

  @id-binary-tags-unique-and-agree
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: Every leaf tag is unique, equals its protocol record and the protocol repeats neither tag nor kind
    Given the mutation leaf schemas and the mutations protocol file of every artifact
    When the binary tags of the leaves and the records of the protocol are collected
    Then no tag is used by two kinds and every leaf tag equals the tag of its protocol record
    And every leaf has a record and the protocol repeats no tag and no kind
