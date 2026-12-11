@capability-staffage-thermal-scenarios
@oracle-pythermalcomfort-staffage-thermal-scenarios
@comparison-ordered-json-v1
Feature: Thermal scenario sensitivity
  The same asset under different environments, activities, exposures and clothing responds in the physically expected direction and magnitude. Subject: every claim is the conjunction of the original assertions with their minimum magnitude over the owned solver. Oracle: the direction of the same claim from pythermalcomfort `two_nodes_gagge` for the body and from the ISO 7730 and ASHRAE closed forms for the surfaces.

  @id-cold-versus-mild
  @level-quick
  @mode-differential
  Scenario: Cold versus mild air
    Given a walking commuter standing in air of 2 degrees Celsius, in an office at 22 degrees Celsius and on a hot sunny day
    When both thermal fields are solved
    Then the skin under the coat and the coat surface are colder in the cold air, by more than 1 K and 10 K, the mean skin is colder, hot air warms the skin and raises wettedness, blood flow and latent loss

  @id-rest-versus-walking
  @level-quick
  @mode-differential
  Scenario: Rest versus walking
    Given the commuter at 1.2 met and at 3 met in a mild room of 18 degrees Celsius
    When both thermal fields are solved
    Then metabolic heat is more than 2.3 times higher, the core is warmer, the skin blood flow and the coat surface are higher and the total heat release is more than 1.5 times higher

  @id-shivering
  @level-quick
  @mode-differential
  Scenario: Shivering in the cold
    Given the commuter at rest in air of minus 10 degrees Celsius with a wind of 4 m/s
    When the thermal field is solved
    Then metabolic heat exceeds the activity value by 5 percent and the core is below its set point

  @id-sun-versus-shade
  @level-quick
  @mode-differential
  Scenario: Sun versus shade
    Given a hot sunny day and the commuter fully sunlit or fully shaded
    When both thermal fields are solved
    Then the sunlit coat absorbs more than 50 W/m2 more and is more than 2 K warmer and the skin is not cooler

  @id-wind-versus-calm
  @level-quick
  @mode-differential
  Scenario: Wind versus calm
    Given the commuter in cold air with a wind of 8 m/s and of 0.2 m/s
    When both thermal fields are solved
    Then the coat surface is more than 2 K colder in the wind, its convection coefficient more than doubles and skin and hand skin are colder

  @id-clothing-insulation
  @level-quick
  @mode-differential
  Scenario: More clothing insulation
    Given the commuter in the cold with the coat insulation as authored and doubled
    When both thermal fields are solved
    Then the doubled insulation warms the skin, cools the coat surface and lowers the sensible loss, bare skin is cooler than skin under the coat and the coat surface is 5 K below the skin

  @id-physiological-range
  @level-quick
  @mode-differential
  Scenario: Physiological range at rest
    Given the commuter in a room of 20 degrees Celsius
    When the thermal field is solved
    Then the mean skin is between 30 and 35.5 degrees Celsius and the core between 36.4 and 37.3 degrees Celsius

  @id-furred-animal
  @level-quick
  @mode-differential
  Scenario: Furred animal
    Given the Labrador standing alert in cold and in hot air
    When both thermal fields are solved
    Then the coat surface is more than 5 K colder than the skin under the fur, the core is warmer when hot and the respiratory latent loss is higher when panting

  @id-engine-off-versus-on
  @level-quick
  @mode-differential
  Scenario: Engine off versus on
    Given a parked car at engine load 0 and 1
    When both thermal fields are solved
    Then the exhaust system surface is more than 80 K hotter at load 1 and stays below 600 degrees Celsius, the engine bay and the bonnet are hotter and the tyres stay passive

  @id-sunlit-panels
  @level-quick
  @mode-differential
  Scenario: Sunlit dark panels
    Given the parked car on a hot sunny day fully sunlit or fully shaded
    When both thermal fields are solved
    Then the sunlit roof is more than 5 K hotter than the shaded one and hotter than the air

  @id-vegetation
  @level-quick
  @mode-differential
  Scenario: Vegetation
    Given the English oak on a hot sunny day and on a summer night
    When the thermal fields are solved
    Then the sunlit crown transpires more than the shaded one, bark stays dry, and by night the leaves are colder than the air and lose more than 20 W/m2 by radiation

  @id-conditioned-element
  @level-quick
  @mode-differential
  Scenario: Conditioned building element
    Given the sliding door closed with 0 degrees Celsius outside
    When the thermal field is solved
    Then the glass surface lies between the exterior and the interior temperature and conducts more than 20 W/m2

  @id-passengers
  @level-quick
  @mode-differential
  Scenario: Passengers
    Given the neutral Gagge fixture with a toddler as second living body
    When both thermal fields are solved
    Then the toddler has its own core between 36.5 and 38 degrees Celsius, the adult is unchanged and the latent release grows

  @id-water-bearing-surfaces
  @level-quick
  @mode-differential
  Scenario: Water bearing surfaces
    Given every hydronic or coupled asset of the catalog at the operating levels 0, 0.25, 0.5 and 1 in every pose
    When the thermal fields are solved
    Then at least one asset bears water and every surface temperature is finite
