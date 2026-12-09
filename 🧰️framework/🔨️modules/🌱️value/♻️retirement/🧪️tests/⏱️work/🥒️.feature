@capability-value-retirement-fixture-work
@oracle-retirement-sqlite
@comparison-ordered-json-v1
Feature: Finite fixture-scaled native retirement work
  Native retirement fixtures spend a finite, row-scaled number of turns and refuse a run that repeats an unchanged
  selected quote with an empty receipt. The limits are neutral data in shared://⏱️work/🔣️.json, valid under the
  schema ♻️retirement/🧬️schema/⏱️work/🔣️.json. SQLite, a third-party SQL engine, evaluates the same arithmetic
  independently of the Rust close-work policy and of the retained clone grant admission.

  @id-turn-limits
  @level-fundamental
  @mode-differential
  Scenario: Paid work and genuine unchanged receipts have independent finite limits
    Given the committed work limits shared://⏱️work/🔣️.json
    When a close helper observes the committed number of turns of which the committed number are unchanged
    Then every case is accepted exactly when its turns stay below the checked fixture-scaled total and fewer than sixteen consecutive turns are unchanged

  @id-row-limits
  @level-fundamental
  @mode-differential
  Scenario: A finite receiving observation uses its actual row count
    Given the committed row counts shared://⏱️work/🔣️.json
    When a work policy is created for each row count and observed until it refuses
    Then the finite maximum of every row count equals the fixed turns plus the turns per row, and a row count beyond the maximum rows is refused

  @id-selected-close
  @level-fundamental
  @mode-differential
  Scenario: One selected close event funds every physical currency together
    Given the committed selected close events shared://⏱️work/🔣️.json
    When a grant carrying exactly the copy, capacity, release and depth of the event is presented with the grant of one axis reduced to zero
    Then the exact grant admits the event and every reduced grant is refused unless the event needs nothing of that axis
