@capability-guest-poll-input-fast-path-law
@oracle-python-json
@comparison-ordered-json-v1
Feature: A canonical Wake or command-page Poll costs one work unit per wire byte
  The generic native decoder pays about two million guest instructions per JSON token, so a Poll that only wakes the guest or carries one
  command page used to cost 100 to 400 million instructions (6 to 10 seconds interpreted) and starved the document load of its wall budget.
  The canonical shapes below are decoded inline instead; every other shape keeps the generic decoder. The fixtures
  `shared://🥒️wake-and-command-page-poll/🧫️wake-poll.json` and `shared://🥒️wake-and-command-page-poll/🧫️command-page-poll.json` list each
  wire with `canonical` (the exact bytes the inline decoder admits). Python's `re` and `json` modules judge them with no code shared with
  the decoders: the canonical grammar is one anchored expression per shape with the numeric ranges of the typed fields, and the decoded
  values are read with `json.loads`. The serde actor wire, the retirement of a decoded input and the refusals of a short source stay pinned by
  the unit tests of the wire crate beside the decoders.

  @id-canonical-wake-poll-is-decoded-inline
  @level-quick
  @mode-differential
  Scenario: A canonical Wake Poll is decoded inline
    Given the wake-poll fixture rows `shared://🥒️wake-and-command-page-poll/🧫️wake-poll.json`
    When each row is decoded by the inline decoder and judged by Python's regular expression and json module
    Then every canonical row yields the same limits and exactly one Wake event
    And the inline decoder spends exactly its wire length plus two work units

  @id-canonical-command-page-poll-is-decoded-inline
  @level-quick
  @mode-differential
  Scenario: A canonical command-page Poll is decoded inline
    Given the command-page-poll fixture rows `shared://🥒️wake-and-command-page-poll/🧫️command-page-poll.json`
    When each row is decoded by the inline decoder and judged by Python's regular expression and json module
    Then every canonical row yields the same cursor, page bytes and limits
    And the inline decoder spends exactly its wire length plus two work units

  @id-non-canonical-wire-keeps-the-generic-decoder
  @level-quick
  @mode-error
  Scenario: A non-canonical wire is never decided by the inline decoder
    Given every row of both fixtures whose canonical flag is false
    When each row is offered to the inline decoder and judged by Python's regular expression
    Then the inline decoder declines it without leaving a partial input
