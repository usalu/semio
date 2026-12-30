Feature: Explore machines and measurements in the Android dashboard
  Scenario: Search and filter the machine inventory
    Given the fleet has a controllable macOS machine and a discovered Linux machine
    When I search for the Linux machine by ID and operating system
    Then only the Linux machine appears
    When I switch to the Controllable filter without clearing the search
    Then I see a localized no-match message
    When I clear the search
    Then only the controllable machine appears

  Scenario: Inspect measured samples without filling gaps
    Given a metric has a measurement, a gap, and a later measurement
    When I tap or scrub the graph near the first measurement
    Then the chart highlights it and displays its exact time and value
    When I use the Next point control
    Then the chart selects the later measurement and skips the gap
    And Previous point restores the first measurement
    And no line connects the measurements across the gap
