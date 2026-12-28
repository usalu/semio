Feature: Animated planar playground export
  Scenario: A route and clip phases are sampled into a fixed frame
    Given a figure moving on the shared timeline
    When a selected timeline interval is exported as a PNG sequence
    Then the frames have a stable canvas and preserve their absolute sample times
    And a video recorder receives those frames in order
    And cancellation interrupts the export
