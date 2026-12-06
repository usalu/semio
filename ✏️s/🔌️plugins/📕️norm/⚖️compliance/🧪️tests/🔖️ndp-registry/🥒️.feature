@capability-norm-ndp-registry
@no-oracle-norm-repository-source-laws
@comparison-ordered-json-v1
Feature: Unverified nationally determined parameters block a compliant verdict
  The registry `📜️annex-and-tables/🔖️ndp/🔣️.json` is the language-agnostic source of every NDP and table cell used by a
  check. The Rust kernel and the independent Python adapter `🐍️.py` read the same bytes and apply the same verdict rule.

  @id-ndp-registry-sorted-and-provenanced
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: The registry is sorted, unique and fully provenanced
    Given the committed NDP registry
    Then every id is unique and the ids are sorted
    And every entry names a code, a clause locator, a source document and a status of verified or unverified
    And every verified entry records a print edition

  @id-ndp-registry-ids-and-tables-resolve
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: Every id a lookup cites is registered and the generated tables equal the registry
    Given the committed NDP registry and the Rust sources that read it
    When every id literal of a lookup and every generated table row is collected
    Then each id is registered and each generated table row equals its registry entry

  @id-ndp-registry-verdict
  @level-quick
  @mode-conformance
  @seed-1
  Scenario Outline: A check citing <ndps> with computed <computed> against limit <limit> ends as <status>
    Given the committed NDP registry
    When a utilisation check of <computed> against limit <limit> cites <ndps>
    Then the check status is "<status>" and the report complies is <complies>

    Examples:
      | id | computed | limit | ndps | status | complies |
      | pass-no-ndp | 0.5 | 1.0 | none | Pass | true |
      | unverified-low | 0.5 | 1.0 | first | UnverifiedBasis | false |
      | unverified-near | 0.97 | 1.0 | first | UnverifiedBasis | false |
      | fail-over-limit | 2.0 | 1.0 | first | Fail | false |
      | fail-zero-limit | 3.0 | 0.0 | none | Fail | false |
      | fail-negative-limit | 3.0 | -2.0 | none | Fail | false |

  @id-ndp-registry-minimum
  @level-quick
  @mode-conformance
  @seed-1
  Scenario Outline: A minimum check of <computed> against minimum <minimum> reports utilisation <utilization>
    When a minimum check of <computed> against minimum <minimum> is evaluated
    Then the check status is "<status>" and the utilisation is <utilization>

    Examples:
      | id | computed | minimum | status | utilization |
      | fail-below | 0.5 | 1.0 | Fail | 2.0 |
      | pass-above | 2.0 | 1.0 | Pass | 0.5 |
      | pass-equal | 1.0 | 1.0 | Pass | 1.0 |

  @id-ndp-registry-refusal
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: A read of an NDP without a value for the annex is a localized refusal
    Given the committed NDP registry and an NDP with a DE value but no EN value
    When the NDP is read for the annex EN
    Then the read yields no number
    And the notice is "NDP <id> has no value for annex EN" in English and "NDP <id> hat keinen Wert für den Anhang EN" in German
    And a check resting on the read ends as UnverifiedBasis, a pass and a failure alike, never as a default value

  @id-ndp-registry-annex-blind-equal
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: Annex-blind reads are proven equal by registry rows
    Given every id read without an annex choice (`ndp_common`, `ndp_cell_common`, `normative_limit`)
    When the EN and DE values are compared
    Then both are numbers and equal

  @id-ndp-registry-annex-status-split
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: A row verified for one annex only is unverified as a row and blocks only the other annex
    Given the committed NDP registry and the row `ndp.en1997.r3.a` verified for EN only
    When a check cites it under each annex
    Then the EN check passes, the NA-DE check ends as UnverifiedBasis and every row with an annexStatus is verified exactly when both annexes are

  @id-ndp-registry-annex-differences-in-sync
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: The reviewed annex-differences fixture equals the registry
    Given the committed NDP registry and the fixture `🧫️fixtures/🔖️ndp-annex-differences/🔣️.json`
    When the numeric entries whose EN recommended and NA-DE values differ are listed
    Then the fixture holds exactly those ids
