@capability-process-deadline-timers
@no-oracle-fixed-wall-and-monotonic-clock-law
@comparison-ordered-json-v1
Feature: Nonrenewable Original process timers
  The birth, body cutoff and terminal cleanup deadlines of a process are fixed clocks of the repository's own: no
  third-party library adjudicates them, so this is a recorded no-oracle case. Time spent waiting for machine
  admission is credited to every one of them through one shared clock.

  @id-process-timers-preserve-fixed-long-deadlines-and-retire-stale-callbacks
  @level-quick
  @mode-conformance
  Scenario: A finite birth or physical body exceeds the native timer chunk limit
    Given one representable Original deadline and its fixed wall and monotonic clocks
    When the runtime timer reaches a chunk boundary or fires early
    Then it schedules at most 2147483647 milliseconds from the actual remaining authority
    And it never renews the birth, body cutoff, or terminal cleanup deadline
