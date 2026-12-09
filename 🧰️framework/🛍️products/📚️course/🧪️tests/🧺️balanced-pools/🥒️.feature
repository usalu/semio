@capability-quiz-balanced-pools
@oracle-course-numpy-mt19937
@comparison-ordered-json-v1
Feature: Balanced question pools deal equivalent questions in rotation before any repeats
  A pooled task names semantic `slots`, each a list of equivalent variants of one question, and `pool.seconds`
  budgets the whole question (design §3, `🧬️schema/🔣️.json`, `$defs/QuestionPool`: 1 to 3600 seconds). A sheet shows
  one variant of every slot. For a pooled quiz the high 16 bits of a run's seed come from the FNV-1a hash of
  `learner:quiz` (of the `origin` learner where a run is delivered as someone else) and the low 16 bits count all
  starts of the quiz, including voided runs; each slot shuffles its variants with MT19937 seeded by the high bits
  XOR the hash of `task:slot-index` and shows the variant at the attempt modulo the slot length, so no variant
  repeats until the deck is exhausted and the fifth attempt of a four-variant slot repeats the first. A timed
  challenge allows exactly `pool.seconds` for the pooled question.

  THE REFERENCE is numpy's own `MT19937` bit generator, seeded through numpy's public legacy seeding and read
  through `random_raw`, with FNV-1a, the rejection-sampled uniform index and the Fisher–Yates shuffle written in
  Python from the design text and consuming only the library's stream. The committed selections
  (shared://🧺️balanced-pools/🧾️expected.json) must be the very ones the reference deals, and python-jsonschema's
  Draft 7 validator reads the normative schema for the bounds of `pool.seconds`
  (shared://🧺️balanced-pools/🩺️validation.json); that every item sits in exactly one known slot is a rule of the
  design no schema states, restated beside it. The subject is `@semio-tech/course`; the quiz is
  shared://🧺️balanced-pools/🔣️.json 

  @id-pooled-timing
  @level-fundamental
  @mode-differential
  Scenario: Pooled timing boundaries report stable diagnostics
    Given the pooled timing vectors shared://🧺️balanced-pools/🩺️validation.json at zero, one, 300, 3600 and 3601 seconds
    When the validator inspects the pooled task of the quiz shared://🧺️balanced-pools/🔣️.json at each duration
    Then zero seconds reports below-minimum at /tasks/0/pool/seconds
    And 3601 seconds reports value-invalid at /tasks/0/pool/seconds
    And the remaining durations are accepted
    And the schema independently identifies the minimum and maximum violations

  @id-rotation
  @level-fundamental
  @mode-differential
  Scenario: Equivalent questions rotate before repeating
    Given the quiz shared://🧺️balanced-pools/🔣️.json with fixed semantic slots and four variants per slot
    When the same learner starts eight attempts at every challenge
    Then each sheet contains one item from every slot
    And no item appears in two of the first four attempts and the fifth attempt repeats the first
    And every timed question allows 300 seconds

  @id-committed-selections
  @level-fundamental
  @mode-differential
  Scenario: The committed selections are the ones the reference deals
    Given the committed selections shared://🧺️balanced-pools/🧾️expected.json of the quiz shared://🧺️balanced-pools/🔣️.json
    When every committed seed is dealt at every challenge
    Then every challenge deals the committed items

  @id-replacement-runs
  @level-fundamental
  @mode-differential
  Scenario: Replacement runs and reloads preserve rotation
    Given a registered learner and the balanced quiz shared://🧺️balanced-pools/🔣️.json
    When four runs start at alternating challenges and the earlier runs are voided
    Then the low seed bits advance from zero through three
    And no item repeats
    And replaying the persisted events restores the same seeds and runs

  @id-delivered-draw
  @level-fundamental
  @mode-differential
  Scenario: A run delivered as someone else keeps the draw of the learner who started it
    Given a run started by a learner and delivered to another holder of the quiz shared://🧺️balanced-pools/🔣️.json
    When the run starts
    Then the high bits of its seed come from the hash of the origin learner and the quiz

  @id-slot-membership
  @level-fundamental
  @mode-error
  Scenario: Slot membership is validated
    Given the quiz shared://🧺️balanced-pools/🔣️.json and pools that repeat an item, name an unknown item or leave one out
    When the quiz is validated
    Then the quiz is accepted and each broken pool is rejected
