Feature: Begin the direct model's selected volume while its viewer loads
  Scenario: A direct model header arrives before the viewer
    Given the requested model scale is 1:100 and its direct header is valid
    When the direct row becomes ready
    Then the 1:100 volume starts loading without waiting for the viewer
    And no other volume or catalog manifest is requested
    And the viewer shares that request

  Scenario: The reader leaves before the volume arrives
    Given the selected volume is loading for a direct model
    When the route reader cancels
    Then its volume read is cancelled unless another reader still needs it
    And a later viewer can retry the volume

  Scenario: The requested scale is unavailable
    Given the direct header has no authored volume at the requested scale
    When the direct row becomes ready
    Then no alternative scale is requested
