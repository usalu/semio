@capability-staffage-penman-monteith
@oracle-pyet-penman-monteith
@comparison-ordered-json-v1
Feature: Penman-Monteith evapotranspiration
  The combination equation with aerodynamic resistance 208/u2 and surface resistance 70 s/m is the FAO-56 reference crop.

  THE REFERENCE is pyet `pm_fao56` (Allen et al. 1998, FAO-56 equation 6), computed live by python from the daily inputs of the case; the subject is the owned `penmanMonteith`. The owned side and the live library each state the verdict of the tolerance that the claim names; the owned side judges against the value stored in the fixture, the library against its own live result.

  @id-pyet-agreement
  @level-quick
  @mode-differential
  Scenario: The owned equation matches pyet pm_fao56 for every daily case
    Given the daily cases of the fixture, the FAO-56 example 18 among them
    When the evapotranspiration is computed from the net radiation, the saturation deficit and the resistances 208/u2 and 70 s/m
    Then it is within four percent of pyet pm_fao56 for every case

  @id-published-example
  @level-quick
  @mode-differential
  Scenario: FAO-56 example 18 reproduces the published value
    Given Uccle on 6 July with a mean temperature of 16.9 degrees Celsius, wind of 2.078 m/s at 2 m, net radiation of 13.28 MJ/m2/day and a vapour pressure deficit of 0.588 kPa
    When the latent heat flux is computed and converted to mm/day
    Then the evapotranspiration is 3.88 mm/day within 3 percent and agrees with pyet

  @id-surface-resistance
  @level-quick
  @mode-differential
  Scenario: Evapotranspiration falls with the surface resistance
    Given the first daily case with surface resistances of 0, 70, 200 and one million s/m
    When the evapotranspiration is computed for each
    Then it falls with the resistance and tends to the energy-limited bound below 0.05 mm/day for a closed surface, while pyet agrees at the 70 s/m reference
