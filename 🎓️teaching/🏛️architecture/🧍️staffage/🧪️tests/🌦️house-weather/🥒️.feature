@capability-staffage-house-weather
@oracle-ajv-staffage-house-weather
@comparison-ordered-json-v1
Feature: House scenes use the outdoor weather at their site

  @id-house-weather
  @level-quick
  @mode-differential
  Scenario: Snow and wind follow the site with optional overrides
    Given a winter day with site snow, a windy day, a dry summer day, and two levels of modeled daily rain
    When each day's weather is resolved for the house scene
    Then snow changes the ground and visitor, strong wind moves the visitor indoors, explicit zero overrides the site defaults, and actual daily rain controls damp surfaces and shelter

  @id-house-daily-rain
  @level-quick
  @mode-differential
  Scenario: Daily rainfall overrides the climate reference for the house scene
    Given a wet normal day and a dry normal day
    When a reader replaces the daily rainfall with zero on the wet day and twelve millimetres on the dry day
    Then the wet day shows dry surfaces and the dry day shows wet surfaces with sheltered staffage
    And the browser address preserves explicit zero separately from the yearly multiplier
    And CLI exports reflect the selected daily rainfall in the site finish

  @id-house-weather-export
  @level-quick
  @mode-differential
  Scenario: Seasonal CLI exports derive outdoor snow from the selected site
    Given the Hillside Badminton House on a January day three degrees below its climate normal
    When the site is exported with normal snow accumulation, zero snow, indoor shelter, and zero snow with zero rain
    Then the drawings show snow, damp ground, outdoor snow apart from the indoor shelter, and clear ground respectively
    And the house thermal environment remains outdoors while a generic room remains sheltered

  @id-house-weather-calendar
  @level-quick
  @mode-differential
  Scenario: Seasonal CLI exports reflect the local civil hour of all eight sites
    Given the European house sites on the summer and winter solstices with dry calm weather
    When the sites are exported at civil hours spanning dawn, midday, evening and midnight
    Then the UTC timestamps follow each site's seasonal offset
    And the drawing staffage and thermal solar load follow the daylight returned by SunCalc

  @id-house-garden-calendar
  @level-quick
  @mode-differential
  Scenario: Two dates in March show different oak foliage in the house scene
    Given the Hillside Badminton House garden in Lavaux
    When its site is modeled on 1 March and 21 March with the same outdoor activity and ground finish
    Then oak crowns develop, the plan canopy grows, and the two visual states have distinct scene cache keys
    And the foreground landscape uses the same date-specific leaf color

  @id-house-calendar-metadata
  @level-quick
  @mode-differential
  Scenario: Browser export metadata carries the same civil timestamp as the CLI
    Given the Douro Slope Cantilever House at noon on the summer solstice
    When the house model is prepared for browser export and the same hour is exported by the CLI
    Then both artifacts use the site date and hour in the name

  @id-house-climate-reference
  @level-quick
  @mode-differential
  Scenario: Every site's weather uses its committed climate reference and ground elevation
    Given the eight design coordinates and their reanalysis normals
    When the normals are resolved for the modeled design sites
    Then each dataset matches the site, adjusts temperatures to its elevation, and drives the seasonal export
    And a house with no selected conditions uses its site normals

