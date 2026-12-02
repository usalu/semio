Feature: Presentation viewport

  Scenario: A deck opens inside a host panel
    Given a host panel narrower than the browser window
    When a deck opens
    Then the deck fits the width of its host
    And the slide controls follow the visible viewport height as the browser bars move
