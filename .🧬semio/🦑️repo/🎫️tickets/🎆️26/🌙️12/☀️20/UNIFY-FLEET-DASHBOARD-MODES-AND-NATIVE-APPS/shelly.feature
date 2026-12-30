Feature: Observe the fleet's Shelly power outlets

  Scenario: Project power readings published by multiple fleet observers
    Given the shared-worktree worker-status power fixture
    When the dashboard reads the fleet power store
    Then each outlet matches the authoritative worker-status reader's projection
    And each outlet has a stable device-and-channel ID
    And readings older than 60 seconds remain visible and are marked stale

  Scenario: The inventory is reachable but its observers have not reported
    Given the shared-worktree worker-status fixture inventory without observer snapshots
    When the dashboard reads the fleet power store
    Then it shows the configured outlets with unknown readings
    And the declared worker binding remains visible
