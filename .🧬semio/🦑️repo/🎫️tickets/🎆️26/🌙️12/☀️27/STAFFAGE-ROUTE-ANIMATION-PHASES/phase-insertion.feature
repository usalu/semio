Feature: Make the newly inserted motion phase clear

  Scenario: Open a phase before an existing braking phase
    Given a cyclist has an authored route with a braking phase starting at 50 percent
    When I add a second clip phase
    Then the animation clip selector for the new phase at 25 percent receives focus
    And the status identifies its path position
    When I choose a clip for the focused phase
    Then the braking phase remains associated with 50 percent after reload
