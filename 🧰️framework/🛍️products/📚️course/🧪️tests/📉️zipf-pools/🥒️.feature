@capability-quiz-zipf-pools
@oracle-course-numpy-mt19937
@comparison-ordered-json-v1
Feature: Zipf-distributed question pools favour small magnitudes and keep large ones reachable
  A pooled task may declare a Zipf distribution over its slots (design §3). The slots are ranked by their smallest
  magnitude — a sorting item's absolute value, a matching item's absolute value of its first dimension, a
  classification item's definition position, ties by slot order —, the task draws as many slots as `draw` without
  replacement, each pick proportional to `1 / rank^exponent` among the slots left and located by `next() / 2^32`
  of the remaining weight on one MT19937 stream seeded with the run seed XOR the FNV-1a hash of `task:zipf`, and
  presents one variant of every drawn slot, chosen as in a balanced pool. A distribution must leave slots undrawn:
  `draw` is below the number of slots, and the exponent is positive.

  THE REFERENCE is numpy's own `MT19937` bit generator, seeded through numpy's public legacy seeding and read
  through `random_raw`, with the weighted draw, FNV-1a, the rejection-sampled uniform index and the Fisher–Yates
  shuffle written in Python from the design text and consuming only the library's stream. It also computes the
  exact probability that each slot is among the drawn ones — the sum over every ordered pick of `draw` slots of the
  product of weight over remaining weight, with `fractions.Fraction` — and refuses to answer unless every slot is
  included, in the thousands of dealt sheets, as often as that probability within 0.025. python-jsonschema's Draft 7
  validator reads the normative schema for the shape of the distribution. The subject is `@semio-tech/course`; the
  quiz is shared://📉️zipf-pools/🔣️.json of twelve magnitude slots drawing five with exponent 1.5 and its committed
  selections are shared://📉️zipf-pools/🧾️expected.json and no other file

  @id-fixture-and-distribution
  @level-fundamental
  @mode-error
  Scenario: A distribution must leave slots undrawn
    Given the quiz shared://📉️zipf-pools/🔣️.json and pools whose draw equals their slot count, whose exponent is not positive or whose kind is unknown
    When the quiz is validated
    Then the quiz is accepted, a draw equal to the slot count is reported at the draw and every other broken pool is rejected

  @id-deterministic-deals
  @level-fundamental
  @mode-differential
  Scenario: The draw is deterministic and valid
    Given the quiz shared://📉️zipf-pools/🔣️.json and two hundred seeds
    When the sheets are dealt twice for each seed
    Then the same items are dealt, one variant per distinct slot, and they are the ones the reference deals

  @id-committed-selections
  @level-fundamental
  @mode-differential
  Scenario: The committed selections are the ones the reference deals
    Given the committed selections shared://📉️zipf-pools/🧾️expected.json of the quiz shared://📉️zipf-pools/🔣️.json
    When every committed seed is dealt at every challenge
    Then every challenge deals the committed items

  @id-small-magnitudes-dominate
  @level-quick
  @mode-differential
  Scenario: Small magnitudes dominate and large magnitudes stay reachable
    Given the quiz shared://📉️zipf-pools/🔣️.json and six thousand seeded sheets
    When the sheets are dealt
    Then the lowest third of the items makes up the clear majority of the dealt items
    And the top decile makes up less than ten percent of them and still occurs

  @id-exact-inclusion
  @level-quick
  @mode-differential
  Scenario: The slot inclusion matches the exact Zipf weights
    Given the exact inclusion probabilities of sequential weighted picks without replacement and six thousand seeded sheets of the quiz shared://📉️zipf-pools/🔣️.json
    When the sheets are dealt
    Then every slot is included as often as its probability within sampling error
