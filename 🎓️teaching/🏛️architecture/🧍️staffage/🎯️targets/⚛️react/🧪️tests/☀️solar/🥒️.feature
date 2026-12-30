@capability-staffage-daily-climate @oracle-suncalc-staffage-daily-climate @comparison-ordered-json-v1 @id-staffage-house-solar @level-quick
Feature: Site solar time
  Scenario: NREL solar position reference
    Given 2003-10-17T19:30:30Z at 39.742476 north and 105.1786 west
    Then the sun elevation is approximately 39.88 degrees and azimuth 194.34 degrees
  Scenario: A daylight saving gap
    Given 2026-03-29 02:00 in Europe/Zurich
    Then the local time has no corresponding instant
  Scenario: A daylight saving overlap
    Given 2026-10-25 02:00 in Europe/Zurich
    Then the earlier corresponding instant is selected
  Scenario: A civil date and weather share an address
    Given a site on 29 February 2028 at 02:00 with 80 percent cloud cover
    When its conditions are written to an address and read again
    Then the leap date, hour, ordinal day and weather are unchanged
  Scenario: The year strip changes a leap date
    Given the site is on 29 February 2028 at 07:00
    When the weather ordinal changes to 60
    Then the calendar is 1 March 2028 at 07:00
  Scenario: Weather and solar time drive a rendered model
    Given the Douro house site on a summer day
    When the model is rendered at clear noon, cloudy noon and midnight
    Then its world light and rendered pixels reflect each condition
  Scenario: Twilight has no direct sun below the geometric horizon
    Given a clear sky and solar elevation minus one degree
    Then the sun casts no direct light or hard shadow and ambient twilight remains
  Scenario: A nonexistent civil time does not invent a sun
    Given the spring clock-change gap at a house
    Then the model has no direct sun or hard shadow and reports the invalid local time
  Scenario: Seasonal sun for every house site
    Given each house's location and time zone on two equinox and two solstice dates
    When the model resolves 06:00, 12:00 and 18:00 in local civil time
    Then each instant round trips in its local time zone and the sun angles agree with SunCalc within half a degree
