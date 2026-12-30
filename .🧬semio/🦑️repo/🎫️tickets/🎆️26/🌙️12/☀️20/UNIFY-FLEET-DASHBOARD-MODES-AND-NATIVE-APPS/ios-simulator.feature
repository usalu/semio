Feature: Local iOS dashboard
  Scenario: Inspect the running fleet in an iPhone simulator
    Given the native app is installed in a dedicated iOS simulator
    And the local dashboard returns live inventory
    When the debug app starts with a one-time simulator connection
    Then it consumes the private token and shows the topology
    And the displayed machine and outlet totals match the local dashboard
    And subsequent refreshes keep the topology visible
  Scenario: Restrict the local transport to simulated debug builds
    When a production client receives a non-HTTPS URL
    Then it refuses the connection even for loopback
    And the simulator connection path is absent from the release build
