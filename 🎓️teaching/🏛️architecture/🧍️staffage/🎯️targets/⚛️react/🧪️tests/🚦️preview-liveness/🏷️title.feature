Feature: Asset card titles remain legible in narrow grids
  Scenario: A long asset title in a narrow card
    Given an asset named "Air-source heat pump outdoor unit, 12 kW"
    When the card is displayed in a narrow grid
    Then its title occupies one line with an ellipsis and leaves a visible corner
    And its link and tooltip expose the complete title
