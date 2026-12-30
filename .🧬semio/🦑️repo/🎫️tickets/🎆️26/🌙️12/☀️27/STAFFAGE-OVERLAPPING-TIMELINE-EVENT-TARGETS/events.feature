Feature: Accessible overlapping timeline events
  Scenario: Two events at the same instant remain directly reachable
    Given a clip has two distinct events at 0.150 seconds
    When the timeline is displayed on a touch device
    Then each event has a separate non-overlapping 44 pixel target and its own accessible name
    And tapping either event seeks to 0.150 seconds

  Scenario: Nearby events retain their own times
    Given two events have distinct timestamps whose touch targets would overlap
    When the track is narrow or resized
    Then their targets remain separate without changing their timestamps
    And each event seeks its own exact time

  Scenario: Keyboard and track seeking remain available
    Given the event timeline is focused
    When the reader tabs to each event and activates it
    Then each event retains its identity and focus after seeking
    And the range control and background track continue to seek normally
