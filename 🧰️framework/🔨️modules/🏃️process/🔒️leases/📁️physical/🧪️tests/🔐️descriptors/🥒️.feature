@capability-physical-descriptor-custody
@oracle-python-sqlite3
@comparison-ordered-json-v1
Feature: Exact File Descriptor Custody
  A physical compiler lock owns the exact descriptor it opened. A descriptor that fails validation is closed once
  before the refusal escapes, and a descriptor that is retained stays open until its owner closes it. SQLite (through Python's sqlite3) restates the counts.

  @id-descriptor-failures-close-once-before-ownership
  @level-quick
  @mode-conformance
  Scenario: Physical descriptor validation fails before retained ownership
    Given one successfully opened descriptor
    When fstat, named identity, or retained ownership transfer fails
    Then that exact descriptor closes once before the refusal escapes
    And no descriptor is represented as retained
