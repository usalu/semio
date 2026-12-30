Feature: Exact guest source admission before descriptor emission
  Scenario: A held guest closure exceeds its source boundary
    Given the exact locked held guest pass has an oversized source unit
    When the build admits that pass under its actual Cargo input and source custody
    Then source admission refuses before the descriptor emitter or guest compiler starts
    And every acquired registry, writer, storage and capacity scope is released

  Scenario: An admitted guest still receives ordinary compile-time rechecking
    Given the exact held guest source is admitted before descriptor emission
    When the source or generated ownership changes before compilation
    Then the original compile-time source recheck refuses the changed pass

  Scenario: Cancellation preserves cleanup and independent work
    Given an independently admitted non-emitter job and an in-flight guest source read
    When the source read is cancelled
    Then the exact cancellation reaches the caller and all preflight scopes close
    And the independent job keeps its existing placement and cancellation policy
