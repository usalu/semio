@capability-norm-check-ownership
@no-oracle-norm-repository-source-laws
@comparison-ordered-json-v1
Feature: Every check is owned by an entity so the 3D scene and the checks window agree
  The owner of a check is the entity the 3D scene draws it on. The Python adapter `🐍️.py` is an independent implementation of the rule; the Rust unit tests of the compliance crate assert the same vectors on `Owners::file`.

  @id-ownership-subject-is-owning-row
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: A subject that is an owning row keeps its owner
    Given the owning rows m1 and m2
    When the check `en.shear.m2` has the subject m1
    Then its owner is m1

  @id-ownership-embedded-id-wins
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: The embedded id wins by length, then by position
    Given the owning rows m1 and m2
    When the check id is `en.m1.m2` and its subject is empty
    Then its owner is m1
    And the check `en.6.2.shear.m2` with an empty or project subject is owned by m2

  @id-ownership-referenced-row-first-user
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: A referenced row is owned by its first user
    Given a member naming the section s1 in `sectionId`
    When a check has the subject s1
    Then its owner is that member
    And a section that nobody names keeps its subject

  @id-ownership-document-level-declared
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: Document-level checks are declared
    Given the id prefix `g.` is document-level
    When a check `g.annex` has the subject `p`
    Then its subject is cleared
    And a check `en.other` with the subject `p` keeps it

  @id-ownership-rows-own-every-collection
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: Rows make every collection an owner
    Given every collection of the document owns its rows and no prefix is document-level
    When a check `en.shear.s2` has no subject
    Then its owner is s2
