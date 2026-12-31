@capability-staffage-house-embed
@oracle-suncalc-staffage-house-embed
@comparison-ordered-json-v1
Feature: A standalone house uses its authored site and civil weather

  @id-house-embed
  @level-quick
  @mode-differential
  Scenario: Rain and civil hour affect the standalone house scene
    Given a house at its authored site on a summer day
    When the standalone element prepares dry and rainy noon scenes and a dry midnight scene
    Then the rain changes the finish and daylight controls outdoor visitors

  @id-house-embed-local-date
  @level-quick
  @mode-differential
  Scenario: An undated site embed uses the current local civil date
    Given a Lisbon house at 23:30 UTC on a summer day
    When a standalone site omits its date and ordinal
    Then its civil date agrees with Luxon in the site time zone, with noon unless an hour is supplied
    And explicitly supplied dates and ordinals remain unchanged

  @id-house-repeated-hour
  @level-quick
  @mode-differential
  Scenario: Repeated autumn civil hours select either instant
    Given the Lisbon and Zurich houses during the repeated autumn clock hour
    When the earlier and later occurrences are selected in the address, standalone element and command line
    Then both UTC instants agree with Luxon and produce distinct solar positions and file tags
    And the default selects the earlier instant, spring clock gaps remain invalid, and the climatology day is unchanged
