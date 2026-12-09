@capability-script-process-progress
@no-oracle-script-process-own-law
@comparison-ordered-json-v1
Feature: Process progress is presented bounded, localized and without replacing the structured event
  The Script process writer formats long-activity, provider, source, queue, cache, build-tool, dependency and selection
  progress in the selected language and coalesces presentation on monotonic clocks while every Original checkpoint,
  cancellation and primary failure stays intact. The presentation policy is this repository's own, so the case is a recorded no-oracle case: the real writer is
  checked against the committed rows shared://📈️progress/🔣️.json and their schema.

  @id-process-progress-uses-neutral-long-activity-words-and-preserves
  @level-quick
  @mode-conformance
  Scenario: Process progress uses neutral long-activity words and preserves the actual structured publisher
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-provider-presentation-follows-neutral-monotonic-clock-rows-and-independent
  @level-quick
  @mode-conformance
  Scenario: Provider presentation follows neutral monotonic clock rows and independent SQLite scheduling
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-provider-actual-original-publisher-preserves-every-checkpoint-and-flushes
  @level-quick
  @mode-conformance
  Scenario: Provider actual Original publisher preserves every checkpoint and flushes before failure settlement
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-provider-counters-use-bounded-localized-actual-writer-messages
  @level-quick
  @mode-conformance
  Scenario: Provider counters use bounded localized actual writer messages
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-source-admission-work-has-localized-bounded-counters-and-keeps
  @level-quick
  @mode-conformance
  Scenario: Source admission work has localized bounded counters and keeps actual progress authority
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-parser-source-work-has-localized-bounded-operation-counters-at
  @level-quick
  @mode-conformance
  Scenario: Parser source work has localized bounded operation counters at the actual writer
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-queue-wait-names-the-holder-s-state-phase-counters
  @level-quick
  @mode-conformance
  Scenario: Queue wait names the holder's state, phase, counters and time left in the selected language, checked against a SQLite oracle
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-queue-wait-names-the-head-request-and-position-in
  @level-quick
  @mode-conformance
  Scenario: Queue wait names the head request and position in the selected language at the actual writer
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-cache-scan-presentation-follows-neutral-monotonic-rows-and-independent
  @level-quick
  @mode-conformance
  Scenario: Cache scan presentation follows neutral monotonic rows and independent SQLite scheduling
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-cache-scan-formatter-uses-bounded-localized-typed-paths-and
  @level-quick
  @mode-conformance
  Scenario: Cache scan formatter uses bounded localized typed paths and independent SQLite messages
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-cache-scan-actual-original-retains-all-checkpoints-and-primary
  @level-quick
  @mode-conformance
  Scenario: Cache scan actual Original retains all checkpoints and primary failure if final presentation fails
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-cache-deletion-presentation-keeps-unit-elapsed-resets-inside-one
  @level-quick
  @mode-conformance
  Scenario: Cache deletion presentation keeps unit elapsed resets inside one paced original stream
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-cache-deletion-formatter-names-actual-work-without-inventing-aggregate
  @level-quick
  @mode-conformance
  Scenario: Cache deletion formatter names actual work without inventing aggregate seconds
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-cache-deletion-actual-original-preserves-every-checkpoint-across-unit
  @level-quick
  @mode-conformance
  Scenario: Cache deletion actual Original preserves every checkpoint across unit resets and exact primary error
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-build-tool-presentation-follows-neutral-unit-clocks-and-independent
  @level-quick
  @mode-conformance
  Scenario: Build tool presentation follows neutral unit clocks and independent SQLite scheduling
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-build-tool-formatter-uses-closed-localized-activities-and-independent
  @level-quick
  @mode-conformance
  Scenario: Build tool formatter uses closed localized activities and independent SQLite messages
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-build-tool-actual-original-preserves-every-checkpoint-cancellation-and
  @level-quick
  @mode-conformance
  Scenario: Build tool actual Original preserves every checkpoint, cancellation and primary error
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-dependency-work-presentation-follows-bounded-interleaved-frames-and-independent
  @level-quick
  @mode-conformance
  Scenario: Dependency work presentation follows bounded interleaved frames and independent SQLite scheduling
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-dependency-work-actual-original-preserves-checkpoints-cancellation-and-exact
  @level-quick
  @mode-conformance
  Scenario: Dependency work actual Original preserves checkpoints cancellation and exact failure settlement
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-selection-stage-presentation-follows-closed-neutral-clocks-and-independent
  @level-quick
  @mode-conformance
  Scenario: Selection stage presentation follows closed neutral clocks and independent SQLite slots
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-selection-stage-actual-original-retains-every-checkpoint-and-primary
  @level-quick
  @mode-conformance
  Scenario: Selection stage actual Original retains every checkpoint and primary failure on presentation settlement
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-selection-stage-pending-presentation-cannot-postpone-actual-original-cancellation
  @level-quick
  @mode-conformance
  Scenario: Selection stage pending presentation cannot postpone actual Original cancellation
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-the-machine-rows-go-to-pipes-and-machine-readers
  @level-quick
  @mode-conformance
  Scenario: The machine rows go to pipes and machine readers and are left out for a person at a terminal while every sentence stays, decided by the declared variable and checked against SQLite
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-phase-frames-get-a-throttled-sentence-in-both-languages
  @level-quick
  @mode-conformance
  Scenario: Phase frames get a throttled sentence in both languages and nothing else changes, checked against SQLite
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-a-progress-line-without-a-chosen-language-is-written
  @level-quick
  @mode-conformance
  Scenario: A progress line without a chosen language is written in every offered language, one line each
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations

  @id-sdk-work-progress-renders-only-bounded-counts-in-both
  @level-quick
  @mode-conformance
  Scenario: SDK work progress renders only bounded counts in both languages
    Given the committed rows shared://📈️progress/🔣️.json
    When the real writer or formatter and the SQLite reference process them
    Then both agree with the committed expectations
