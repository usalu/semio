@capability-staffage-daily-climate
@oracle-scipy-staffage-daily-climate
@comparison-ordered-json-v1
Feature: The weather of a year from monthly normals
  Daily values run smoothly through the year, keep every monthly mean and have no jump at new year; the sun follows the NOAA equations.

  THE REFERENCE is scipy (periodic cubic spline and PCHIP through the cumulative monthly values, 🐍️.py), suncalc for day length and noon sun altitude and d3-geo for great-circle distances.

  @id-daily-curve
  @level-quick
  @mode-differential
  Scenario: Daily temperature and rain against scipy
    Given the normals of the stations of the fixture
    When the days of the year are evaluated
    Then the minimum, maximum and rain of the sample days equal the spline values of scipy

  @id-monthly-means
  @level-quick
  @mode-differential
  Scenario: Every month keeps its mean and the year has no jump
    Given the normals of the stations of the fixture
    When the daily values are averaged per month
    Then the normals come back and the step from December 31st to January 1st is no larger than the largest step of the year

  @id-sun
  @level-quick
  @mode-differential
  Scenario: Day length and noon sun altitude against suncalc
    Given latitudes on both hemispheres and days of all seasons
    When day length and noon altitude are evaluated
    Then they agree with suncalc within the tolerances of the fixture

  @id-places
  @level-quick
  @mode-differential
  Scenario: Normals at any place
    Given the reference stations
    When the normals of a station point, of a higher point and the distances are evaluated
    Then a station returns its own normals, height lowers every temperature by 6.5 K per kilometre and the distances agree with d3-geo

  @id-shelter-and-snow
  @level-quick
  @mode-differential
  Scenario: Shelters, snow and the environment of a day
    Given a cold station and the three shelters
    When the days and the noon environment are evaluated
    Then a greenhouse never falls below 5 degrees, a room stays between 18 and 23 degrees without rain, wind or snow, lying snow appears only in a frosty season, watering and shelters fill the soil, and the beam normal to the sun gives back the horizontal irradiance

  @id-selected-day-rain
  @level-quick
  @mode-differential
  Scenario: Observed precipitation replaces one selected day
    Given a cold station, a half-normal annual rainfall and a 100 millimetre observation on day 15
    When the daily climate is evaluated for that day
    Then the observation replaces that day's rain and soil input, changes its snow balance, and leaves other days at their normals

  @id-selected-day-weather
  @level-quick
  @mode-differential
  Scenario: Cloud, wind and snow observations affect one day
    Given a cold station with explicit zero cloud, wind and snow on day 15
    When the daily climate and environment are evaluated
    Then those zero observations apply on day 15 and every other day retains its modeled value
    And the annual background without a selected day remains unchanged

  @id-station-catalog
  @level-quick
  @mode-differential
  Scenario: Every catalog station conforms and its year keeps its normals
    Given the climate catalog and its schema
    When ajv and python-jsonschema judge it and a variant with an unknown field and the year of every station is evaluated
    Then both accept the catalog and refuse the variant, every month has its minimum below its maximum, every station cites a listed reference and the yearly rain and mean temperatures equal those numpy computes from the normals
