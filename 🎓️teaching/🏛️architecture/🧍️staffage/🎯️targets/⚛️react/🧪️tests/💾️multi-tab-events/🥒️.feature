Feature: Durable local archive events across tabs
  Scenario: Interleaved materialized snapshot writes do not lose independent edits
    Given two archive tabs share browser storage
    When each tab saves a different favorite while snapshot writes interleave
    Then both favorites survive in each tab and after reopening
  Scenario: Storage temporarily refuses an event
    Given one tab has an unsaved local edit and another tab saves an independent edit
    When storage becomes available and the first tab retries
    Then both edits become durable and survive reopening
  Scenario: Compaction does not lose late volatile edits
    Given one tab has a volatile local edit
    And another tab commits more than the retained event limit
    When the first tab reconnects and retries
    Then its edit and the newer edits survive reopening
    And the retained event count does not exceed the limit
  Scenario: Compaction transaction is interrupted
    Given a committed checkpoint and event tail
    When a checkpoint and truncation transaction aborts
    Then the previous checkpoint and tail remain intact
