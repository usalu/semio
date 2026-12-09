@capability-host-capacity-liveness
@no-oracle-host-capacity-own-admission-law
@comparison-ordered-json-v1
Feature: Current Host Capacity Grant Inheritance
  Stale grants and dead waiters are owned by the gate suite `🚪️gate` (status excludes a stale grant and leaves its file, a dead process's grant is reclaimed, a stale waiter cannot exhaust the queue, a Windows sharing violation is ignored).

  @id-share-only-a-current-live-grant
  @level-quick
  @mode-conformance
  Scenario: Share Only a Current Live Grant
    Given a closed grant and the eleven authored liveness observations
    When inherited and ordinary admission inspect the same identity, PID, boot and heartbeat facts
    Then only current matching grants within the inclusive published bounds are inherited
    And a stale inherited grant enters ordinary admission without fast-path deletion
    And malformed path identifiers are refused before filesystem reads
