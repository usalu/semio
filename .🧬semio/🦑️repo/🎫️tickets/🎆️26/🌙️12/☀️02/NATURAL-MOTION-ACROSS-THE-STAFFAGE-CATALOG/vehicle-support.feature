Feature: Vehicles transfer support without losing tyre contact

  Scenario: City bus kneels at its stop
    When the stopped bus compresses its front suspension by 70 mm
    Then its chassis pitches nose-down before the doors open
    And each tyre stays within 2 mm of the road

  Scenario Outline: Two-wheelers rock onto the centre stand
    Given the <vehicle> brakes to a stop on both tyres
    When both stand pads touch at <time> seconds
    Then the rear wheel leaves the pavement and the front wheel rolls as the frame rocks back
    And the planted stand moves less than 2 mm and the parked rear tyre clears 20 mm
    Examples:
      | vehicle | time |
      | city-bicycle | 3.48 |
      | motor-scooter | 4.59 |
