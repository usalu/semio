Feature: Observe the mounted fleet without granting dashboard access
  Scenario: Reconcile workers with local and explicitly connected machines
    Given a local machine with a fleet identity and a configured peer
    When the store also reports both machines and another worker
    Then each machine appears once and only authenticated peers and the local machine allow controls
    And the other worker appears even when its telemetry is unavailable
  Scenario: Trace a power connection
    Given a measured outlet bound to one machine and an unbound strip channel
    Then the topology links only the bound outlet to that machine
    And the unbound outlet remains visible
    And stale or missing power never counts as a live measurement
  Scenario: Replay an earlier fleet
    When I request a time before an outlet changed state
    Then the topology shows only records known at that time
    And no current outlet readings appear in the earlier snapshot
  Scenario: Inspect fleet mesh
    Given the local mesh agent recorded a probe result for another worker
    When I switch to the mesh view
    Then the observed link displays its last result and time
    And membership alone never implies a successful probe
