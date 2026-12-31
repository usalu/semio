Feature: Season and place

  Scenario: The address carries the conditions
    Given the conditions fixture
    Then every address reads as its conditions and writes back canonically, and they satisfy the climate schema

  Scenario: An address that names a place or a day wins
    Given a running tab with a remembered place and day
    When the reader opens, goes back to or goes forward to an address that names its own place or day
    Then that place and day are shown, and only an address without them takes the remembered ones

  Scenario: Lakes are the colour of the sea
    Then the lakes are cut out of land and verdicts in the small and the large map, in every theme

  Scenario: The panel above a comparison or a playground is one row
    Given conditions are set
    Then place, date with the year slider and the climate stand in one row that opens to the full controls by keyboard, in English and German
    And the planting window is named only where it is drawn

  Scenario: The map is equirectangular
    Then a pointer on the map names the place d3-geo's equirectangular projection names

  Scenario: The conditions are kept as an event
    When the reader changes the place
    Then one preferences-changed event is persisted after they rest and it satisfies the event schema

  Scenario: A seasoned plant travels to workers as its authored asset
    Given a plant in a stage
    Then the drawing worker receives the authored asset with the season and state, and model keys and file names name the stage

  Scenario: The panel works by keyboard in both languages
    Then the map moves with arrow keys, the year with arrow and page keys, the station list sets the place and "as drawn" returns to the authored plant

  Scenario: Keyboard and screen reader
    Then map, large map, year strip, stage segments and weather rows are named in English and German, follow the reading order and no control traps the focus

  @id-year-strip-selected-day-rain
  @level-quick
  Scenario: Rainfall-sensitive stage agrees with the selected-day figure
    Given an agave at Rome on day 206 with a 500 millimetre rainfall observation
    When the year strip and the plant state are evaluated
    Then both show the summer-turgid stage
