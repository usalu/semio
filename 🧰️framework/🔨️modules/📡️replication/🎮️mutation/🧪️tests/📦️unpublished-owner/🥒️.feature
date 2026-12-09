@capability-replication-unpublished-owner-application
@oracle-unpublished-owner-sqlite
@comparison-ordered-json-v1
Feature: Central Unpublished Projection Ownership
  The central applier changes the fields of an unpublished projection in place, publishes nothing when a later field
  refuses, and evaluates a cold application on exactly one scratch clone. SQLite transactions are the independent
  reference: fields are rows, a refusal rolls the transaction back and a scratch projection is a table copy.

  @id-owner-apply
  @level-fundamental
  @mode-differential
  Scenario: Applying to an unpublished owner preserves projection storage and a later field refusal cannot publish an earlier field
    Given the committed prepared field cases shared://📦️prepared-fields/🔣️.json
    When the central applier changes the unpublished owner with each committed diff
    Then the owner holds exactly the committed fields without cloning the complete projection, a refused diff leaves it unchanged, and every prepared field retires once through its typed owner

  @id-cold-apply
  @level-fundamental
  @mode-differential
  Scenario: Cold evaluation owns and retires its scratch projection
    Given the committed prepared field cases shared://📦️prepared-fields/🔣️.json
    When a cold application applies each committed diff to an original projection
    Then the original always keeps its fields, one scratch clone is made, and a refused scratch retires through its projection owner
