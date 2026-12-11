@capability-staffage-catalog-physics
@oracle-mathjs-staffage-catalog-physics
@comparison-ordered-json-v1
Feature: Every catalog asset solves to physical thermal fields
  Every named pose and the first clip of every catalog asset solve to finite fields under the reference environment; every body sits at its species core temperature in its default pose; surfaces stay between physical bounds; inactive and passive things stay near the air.

  THE REFERENCE is mathjs reading the catalog JSON files directly (not through the owned loader): the set of assets, the number of poses solved, the clips, the species of the bodies and the passive regions that are bounded. The subject asserts the physics (finite values, core temperature windows per species, surfaces above -60 degrees Celsius, passive surfaces within the radiative extremes of the environment) inside its handlers and projects what it checked.

  @id-catalog-size
  @level-quick
  @mode-differential
  Scenario: The catalog has at least 48 assets
    Given the catalog folders
    When the assets are listed
    Then there are at least 48 and the lists agree

  @id-poses-and-clips
  @level-quick
  @mode-differential
  Scenario: Every named pose and a clip instant of every asset solve with finite values
    Given every catalog asset
    When every named pose and the first clip at 37 percent of its duration are solved
    Then every value is finite and clip surfaces are warmer than minus 60 degrees Celsius

  @id-core-temperature
  @level-quick
  @mode-differential
  Scenario: A body keeps its species core temperature in the default pose
    Given every catalog asset with a body
    When the default pose is solved
    Then the core temperature is inside the window of its species and skin is colder than the core

  @id-passive-bounds
  @level-quick
  @mode-differential
  Scenario: Passive regions stay between the radiative extremes of the environment
    Given every catalog asset
    When the default pose is solved
    Then every passive surface is within 25 K below the colder of air and sky and 45 K above the air
