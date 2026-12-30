Feature: Inspect the native fleet topology
  Scenario: Follow a power branch to its machine
    Given a strip has a fresh declared channel, a stale inferred channel, and an unassigned channel
    When I open the power wiring view
    Then each channel stays under its physical device
    And declared and inferred connections use distinct lines and labels
    And the stale channel does not contribute to measured load
    When I select the inferred channel
    Then I see its assignment, observer, and observation time
    And I can open the connected machine when it is present in the fleet
    And I can find machines without a linked outlet in the same view

  Scenario: Distinguish mesh observations from membership
    Given a local coordinator has a successful probe, a failed probe, and a member with no probe
    When I switch to mesh
    Then branches identify passed, failed, and unprobed members individually
    And selecting a branch reveals its source and last result
    And an unprobed member never displays a successful result or a timestamp

  Scenario: Read the graph using assistive technology
    Given the app language is German and VoiceOver is enabled
    When I navigate the graph
    Then topology controls, branch status, and machine actions have German labels
    And the connection state is conveyed in text as well as color

  Scenario: Explore and reposition force graph vertices
    Given the power wiring includes a device with a linked machine
    When I drag the channel vertex to a different position
    Then its incoming wire follows the vertex
    When I reset the positions
    Then the channel vertex returns to its first position
    When I select the channel vertex
    Then the same channel inspector used by the power wiring list opens
    When I switch to mesh and select an unprobed member vertex
    Then the probe inspector shows it as unprobed with no observation time
